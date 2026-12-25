// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use crate::{plan, LinkSnapshot, Plan, Step, Target};
use async_trait::async_trait;
use netctl_types::{IpNetwork, Result};

/// The host operations netctl performs when it changes the network.
#[async_trait]
pub trait Network: Send + Sync {
    async fn links(&self) -> Result<Vec<LinkSnapshot>>;
    async fn set_mtu(&self, link: &str, mtu: u32) -> Result<()>;
    async fn set_up(&self, link: &str, up: bool) -> Result<()>;
    async fn add_address(&self, link: &str, address: IpNetwork) -> Result<()>;
    async fn delete_address(&self, link: &str, address: IpNetwork) -> Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnError {
    /// Stop at the first failure (apply).
    Stop,
    /// Carry on with what can still be done (restore). After a failure on a
    /// link, nothing more is taken away from that link.
    Continue,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub done: Vec<Step>,
    pub failed: Vec<(Step, String)>,
    pub not_attempted: Vec<Step>,
    /// Differences from the wanted state found by reading the links back.
    pub remaining: Vec<Step>,
    /// Set when the links could not be read back.
    pub unverified: Option<String>,
}

impl Outcome {
    pub fn is_success(&self) -> bool {
        self.failed.is_empty()
            && self.not_attempted.is_empty()
            && self.remaining.is_empty()
            && self.unverified.is_none()
    }
}

async fn perform(net: &dyn Network, step: &Step) -> Result<()> {
    match step {
        Step::SetMtu { link, mtu } => net.set_mtu(link, *mtu).await,
        Step::SetUp { link } => net.set_up(link, true).await,
        Step::SetDown { link } => net.set_up(link, false).await,
        Step::AddAddress { link, address } => net.add_address(link, *address).await,
        Step::RemoveAddress { link, address } => net.delete_address(link, *address).await,
    }
}

async fn execute(
    net: &dyn Network,
    steps: &[Step],
    on_error: OnError,
    out: &mut Outcome,
    report: &mut (dyn FnMut(&Step, Option<&str>) + Send),
) {
    for step in steps {
        let link_failed = out.failed.iter().any(|(s, _)| s.link() == step.link());
        let stopped = on_error == OnError::Stop && !out.failed.is_empty();
        if stopped || (link_failed && step.is_disruptive()) {
            out.not_attempted.push(step.clone());
            continue;
        }
        match perform(net, step).await {
            Ok(()) => {
                report(step, None);
                out.done.push(step.clone());
            }
            Err(e) => {
                let error = e.to_string();
                report(step, Some(&error));
                out.failed.push((step.clone(), error));
            }
        }
    }
}

/// Run `first` (the plan for `targets`), then read the links back. The kernel
/// drops things as a side effect (secondary IPv4 addresses with their primary,
/// IPv6 addresses when a link goes down), so anything found missing is put
/// back once. Whatever still differs is returned in `remaining`.
pub async fn converge(
    net: &dyn Network,
    first: &Plan,
    targets: &[Target],
    on_error: OnError,
    report: &mut (dyn FnMut(&Step, Option<&str>) + Send),
) -> Outcome {
    let mut out = Outcome::default();
    execute(net, &first.steps, on_error, &mut out, report).await;

    for repair in [true, false] {
        let current = match net.links().await {
            Ok(links) => links,
            Err(e) => {
                out.unverified = Some(e.to_string());
                return out;
            }
        };
        let again = plan(&current, targets);
        out.remaining = again.steps;
        out.remaining
            .retain(|s| !out.failed.iter().any(|(f, _)| f == s) && !out.not_attempted.contains(s));
        if !repair || !out.failed.is_empty() || out.remaining.is_empty() {
            break;
        }
        let steps = std::mem::take(&mut out.remaining);
        execute(net, &steps, on_error, &mut out, report).await;
    }
    out
}
