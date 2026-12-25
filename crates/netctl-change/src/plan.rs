// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use crate::LinkSnapshot;
use netctl_types::IpNetwork;
use std::fmt;

/// The wanted state of one link.
#[derive(Debug, Clone, Default)]
pub struct Target {
    pub name: String,
    pub up: Option<bool>,
    pub mtu: Option<u32>,
    pub addresses: Vec<IpNetwork>,
    /// Also remove static addresses that are not in `addresses`.
    pub exact: bool,
    /// Addresses that `exact` must leave alone.
    pub keep: Vec<IpNetwork>,
    /// MAC address at save time. Only reported: netctl cannot set it.
    pub mac: Option<String>,
}

impl Target {
    /// The state a snapshot describes. `addresses_recorded` is false for files
    /// written by netctl 1.1.1 and earlier, which never read addresses; their
    /// empty lists must not be read as "this link had none".
    pub fn restore(saved: &LinkSnapshot, addresses_recorded: bool) -> Self {
        Self {
            name: saved.name.clone(),
            up: Some(saved.up),
            mtu: (saved.mtu > 0).then_some(saved.mtu),
            addresses: saved.addresses.clone(),
            exact: addresses_recorded,
            keep: saved.unmanaged.clone(),
            mac: saved.mac.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    SetMtu { link: String, mtu: u32 },
    SetUp { link: String },
    AddAddress { link: String, address: IpNetwork },
    RemoveAddress { link: String, address: IpNetwork },
    SetDown { link: String },
}

impl Step {
    pub fn link(&self) -> &str {
        match self {
            Step::SetMtu { link, .. }
            | Step::SetUp { link }
            | Step::AddAddress { link, .. }
            | Step::RemoveAddress { link, .. }
            | Step::SetDown { link } => link,
        }
    }

    /// Whether the step takes something away and can cut connectivity.
    pub fn is_disruptive(&self) -> bool {
        matches!(self, Step::RemoveAddress { .. } | Step::SetDown { .. })
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Step::SetMtu { link, mtu } => write!(f, "{link}: set MTU to {mtu}"),
            Step::SetUp { link } => write!(f, "{link}: bring up"),
            Step::AddAddress { link, address } => write!(f, "{link}: add address {address}"),
            Step::RemoveAddress { link, address } => {
                write!(f, "{link}: remove address {address}")
            }
            Step::SetDown { link } => write!(f, "{link}: bring down"),
        }
    }
}

#[derive(Debug, Default)]
pub struct Plan {
    /// In execution order.
    pub steps: Vec<Step>,
    /// Targets naming an interface that does not exist.
    pub missing: Vec<String>,
    /// Things the plan cannot do.
    pub notes: Vec<String>,
}

impl Plan {
    pub fn is_disruptive(&self) -> bool {
        self.steps.iter().any(Step::is_disruptive)
    }
}

/// Work out the steps that take `current` to `targets`. Across all links the
/// order is MTU, up, add, remove, down: everything additive comes before
/// anything that can cut connectivity.
pub fn plan(current: &[LinkSnapshot], targets: &[Target]) -> Plan {
    let mut out = Plan::default();
    let (mut mtu, mut up, mut replace, mut add, mut remove, mut down) = (
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );

    for target in targets {
        let Some(link) = current.iter().find(|l| l.name == target.name) else {
            out.missing.push(target.name.clone());
            continue;
        };
        let name = || link.name.clone();

        if let Some(wanted) = target.mtu.filter(|m| *m != link.mtu) {
            mtu.push(Step::SetMtu {
                link: name(),
                mtu: wanted,
            });
        }
        match target.up {
            Some(true) if !link.up => up.push(Step::SetUp { link: name() }),
            Some(false) if link.up => down.push(Step::SetDown { link: name() }),
            _ => {}
        }

        let extra: Vec<IpNetwork> = if target.exact {
            link.addresses
                .iter()
                .copied()
                .filter(|a| !target.addresses.contains(a) && !target.keep.contains(a))
                .collect()
        } else {
            Vec::new()
        };

        let mut seen = Vec::new();
        for &address in &target.addresses {
            if link.addresses.contains(&address) || seen.contains(&address) {
                continue;
            }
            seen.push(address);
            if link.unmanaged.contains(&address) {
                out.notes.push(format!(
                    "{}: {address} is present as a dynamic or link-local address; left as it is",
                    link.name
                ));
                continue;
            }
            add.push(Step::AddAddress {
                link: name(),
                address,
            });
        }

        for address in extra {
            // The same IP with another prefix has to go before the new one
            // can be added (the kernel refuses a second IPv6 entry).
            let step = Step::RemoveAddress {
                link: name(),
                address,
            };
            if target.addresses.iter().any(|a| a.addr == address.addr) {
                replace.push(step);
            } else {
                remove.push(step);
            }
        }

        if let (Some(saved), Some(now)) = (&target.mac, &link.mac) {
            if !saved.eq_ignore_ascii_case(now) {
                out.notes.push(format!(
                    "{}: MAC address was {saved}, is {now}; netctl cannot set MAC addresses",
                    link.name
                ));
            }
        }
    }

    out.steps = [mtu, up, replace, add, remove, down].concat();
    out
}
