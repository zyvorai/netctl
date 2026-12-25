// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use crate::*;
use async_trait::async_trait;
use netctl_types::{Error, IpNetwork, Result};
use std::sync::Mutex;

/// An in-memory host, including the kernel side effects that matter: removing
/// an IPv4 primary drops its secondaries, and taking a link down drops its
/// IPv6 addresses.
#[derive(Default)]
struct Fake {
    links: Mutex<Vec<LinkSnapshot>>,
    calls: Mutex<Vec<String>>,
    /// Calls containing this text fail.
    fail: Mutex<Option<String>>,
}

impl Fake {
    fn new(links: Vec<LinkSnapshot>) -> Self {
        Self {
            links: Mutex::new(links),
            ..Self::default()
        }
    }

    fn fail_on(&self, what: &str) {
        *self.fail.lock().unwrap() = Some(what.to_string());
    }

    fn change(&self, call: String, name: &str, f: impl FnOnce(&mut LinkSnapshot)) -> Result<()> {
        let fail = self.fail.lock().unwrap().clone();
        if fail.is_some_and(|w| call.contains(&w)) {
            return Err(Error::netlink("injected failure"));
        }
        self.calls.lock().unwrap().push(call);
        let mut links = self.links.lock().unwrap();
        let link =
            links
                .iter_mut()
                .find(|l| l.name == name)
                .ok_or_else(|| Error::InterfaceNotFound {
                    name: name.to_string(),
                })?;
        f(link);
        Ok(())
    }

    fn link(&self, name: &str) -> LinkSnapshot {
        let links = self.links.lock().unwrap();
        links.iter().find(|l| l.name == name).unwrap().clone()
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl Network for Fake {
    async fn links(&self) -> Result<Vec<LinkSnapshot>> {
        Ok(self.links.lock().unwrap().clone())
    }
    async fn set_mtu(&self, name: &str, mtu: u32) -> Result<()> {
        self.change(format!("mtu {name} {mtu}"), name, |l| l.mtu = mtu)
    }
    async fn set_up(&self, name: &str, up: bool) -> Result<()> {
        self.change(format!("up {name} {up}"), name, |l| {
            l.up = up;
            if !up {
                l.addresses.retain(|a| a.addr.is_ipv4());
            }
        })
    }
    async fn add_address(&self, name: &str, address: IpNetwork) -> Result<()> {
        self.change(format!("add {name} {address}"), name, |l| {
            l.addresses.push(address)
        })
    }
    async fn delete_address(&self, name: &str, address: IpNetwork) -> Result<()> {
        self.change(format!("del {name} {address}"), name, |l| {
            let was_primary =
                l.addresses.iter().find(|a| same_subnet(a, &address)) == Some(&address);
            l.addresses.retain(|a| *a != address);
            if was_primary {
                l.addresses.retain(|a| !same_subnet(a, &address));
            }
        })
    }
}

fn same_subnet(a: &IpNetwork, b: &IpNetwork) -> bool {
    use std::net::IpAddr::V4;
    match (a.addr, b.addr) {
        (V4(x), V4(y)) if a.prefix_len == b.prefix_len => {
            let mask = u32::MAX
                .checked_shl(32 - u32::from(a.prefix_len))
                .unwrap_or(0);
            u32::from(x) & mask == u32::from(y) & mask
        }
        _ => false,
    }
}

fn ip(s: &str) -> IpNetwork {
    parse_address(s).unwrap()
}

fn link(name: &str, up: bool, addresses: &[&str]) -> LinkSnapshot {
    LinkSnapshot {
        name: name.to_string(),
        up,
        mtu: 1500,
        mac: None,
        addresses: addresses.iter().map(|a| ip(a)).collect(),
        unmanaged: Vec::new(),
    }
}

fn additive(name: &str, up: bool, mtu: u32, addresses: &[&str]) -> Target {
    Target {
        name: name.to_string(),
        up: Some(up),
        mtu: Some(mtu),
        addresses: addresses.iter().map(|a| ip(a)).collect(),
        ..Target::default()
    }
}

async fn run(net: &Fake, targets: &[Target], on_error: OnError) -> Outcome {
    let first = plan(&net.links().await.unwrap(), targets);
    converge(net, &first, targets, on_error, &mut |_, _| {}).await
}

fn sorted(mut a: Vec<IpNetwork>) -> Vec<String> {
    a.sort_by_key(|x| x.to_string());
    a.iter().map(ToString::to_string).collect()
}

fn temp_store(tag: &str) -> (HistoryStore, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("netctl-test-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    (HistoryStore::new(dir.clone()), dir)
}

#[test]
fn additive_plan_never_removes() {
    let current = [link("eth0", false, &["10.0.0.1/24"])];
    let p = plan(&current, &[additive("eth0", true, 9000, &["10.0.0.2/24"])]);
    assert_eq!(
        p.steps.iter().map(ToString::to_string).collect::<Vec<_>>(),
        [
            "eth0: set MTU to 9000",
            "eth0: bring up",
            "eth0: add address 10.0.0.2/24"
        ]
    );
    assert!(!p.is_disruptive());
}

#[test]
fn matching_state_needs_no_steps_and_missing_links_are_listed() {
    let current = [link("eth0", true, &["10.0.0.1/24"])];
    let p = plan(
        &current,
        &[
            additive("eth0", true, 1500, &["10.0.0.1/24"]),
            additive("gone0", true, 1500, &[]),
        ],
    );
    assert!(p.steps.is_empty());
    assert_eq!(p.missing, ["gone0"]);
}

#[tokio::test]
async fn apply_record_and_rollback_round_trip() {
    let before = link("eth0", false, &["10.0.0.1/24"]);
    let net = Fake::new(vec![before.clone()]);
    let (store, dir) = temp_store("roundtrip");

    let id = store
        .record("apply", "test", &net.links().await.unwrap())
        .unwrap();
    let out = run(
        &net,
        &[additive(
            "eth0",
            true,
            9000,
            &["10.9.9.9/24", "2001:db8::1/64"],
        )],
        OnError::Stop,
    )
    .await;
    assert!(out.is_success(), "{out:?}");

    let entry = store.load(&id).unwrap();
    let targets: Vec<Target> = entry
        .links()
        .unwrap()
        .iter()
        .map(|l| Target::restore(l, entry.addresses_recorded()))
        .collect();
    let out = run(&net, &targets, OnError::Continue).await;
    assert!(out.is_success(), "{out:?}");
    assert_eq!(net.link("eth0"), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn restore_adds_before_removing_and_takes_down_last() {
    let net = Fake::new(vec![link("eth0", true, &["192.168.1.5/24"])]);
    let saved = link("eth0", false, &["10.0.0.1/24"]);
    let out = run(&net, &[Target::restore(&saved, true)], OnError::Continue).await;
    assert!(out.is_success(), "{out:?}");
    assert_eq!(
        net.calls(),
        [
            "add eth0 10.0.0.1/24",
            "del eth0 192.168.1.5/24",
            "up eth0 false"
        ]
    );
}

#[tokio::test]
async fn restore_leaves_dynamic_and_link_local_addresses() {
    let mut now = link("eth0", true, &["10.0.0.9/24"]);
    now.unmanaged = vec![ip("192.168.1.50/24"), ip("fe80::1/64")];
    let net = Fake::new(vec![now]);
    let saved = link("eth0", true, &[]);
    let out = run(&net, &[Target::restore(&saved, true)], OnError::Continue).await;
    assert!(out.is_success(), "{out:?}");
    assert_eq!(net.calls(), ["del eth0 10.0.0.9/24"]);
    assert_eq!(net.link("eth0").unmanaged.len(), 2);
}

#[tokio::test]
async fn secondary_dropped_with_its_primary_is_put_back() {
    let net = Fake::new(vec![link("eth0", true, &["10.0.0.1/24", "10.0.0.2/24"])]);
    let saved = link("eth0", true, &["10.0.0.2/24"]);
    let out = run(&net, &[Target::restore(&saved, true)], OnError::Continue).await;
    assert!(out.is_success(), "{out:?}");
    assert_eq!(sorted(net.link("eth0").addresses), ["10.0.0.2/24"]);
}

#[tokio::test]
async fn ipv6_flushed_by_link_down_is_put_back() {
    let net = Fake::new(vec![link("eth0", true, &["2001:db8::1/64"])]);
    let saved = link("eth0", false, &["2001:db8::1/64"]);
    let out = run(&net, &[Target::restore(&saved, true)], OnError::Continue).await;
    assert!(out.is_success(), "{out:?}");
    assert_eq!(sorted(net.link("eth0").addresses), ["2001:db8::1/64"]);
    assert!(!net.link("eth0").up);
}

#[tokio::test]
async fn changed_prefix_is_removed_before_it_is_added() {
    let net = Fake::new(vec![link("eth0", true, &["2001:db8::1/48"])]);
    let saved = link("eth0", true, &["2001:db8::1/64"]);
    run(&net, &[Target::restore(&saved, true)], OnError::Continue).await;
    assert_eq!(
        net.calls(),
        ["del eth0 2001:db8::1/48", "add eth0 2001:db8::1/64"]
    );
}

#[tokio::test]
async fn apply_stops_at_first_failure_and_reports_the_rest() {
    let net = Fake::new(vec![link("eth0", false, &[]), link("eth1", false, &[])]);
    net.fail_on("add eth0");
    let out = run(
        &net,
        &[
            additive("eth0", true, 1500, &["10.0.0.1/24"]),
            additive("eth1", true, 1500, &["10.0.1.1/24"]),
        ],
        OnError::Stop,
    )
    .await;
    assert!(!out.is_success());
    assert_eq!(out.done.len(), 2); // both links brought up
    assert_eq!(out.failed.len(), 1);
    assert_eq!(out.not_attempted.len(), 1);
    assert!(net.link("eth1").addresses.is_empty());
}

#[tokio::test]
async fn restore_continues_but_takes_nothing_from_a_failed_link() {
    let net = Fake::new(vec![
        link("eth0", true, &["192.168.1.5/24"]),
        link("eth1", true, &["172.16.0.5/24"]),
    ]);
    net.fail_on("add eth0");
    let out = run(
        &net,
        &[
            Target::restore(&link("eth0", false, &["10.0.0.1/24"]), true),
            Target::restore(&link("eth1", true, &["10.0.1.1/24"]), true),
        ],
        OnError::Continue,
    )
    .await;
    assert_eq!(out.failed.len(), 1);
    assert_eq!(out.not_attempted.len(), 2); // eth0 removal and down
    assert_eq!(sorted(net.link("eth0").addresses), ["192.168.1.5/24"]);
    assert!(net.link("eth0").up);
    assert_eq!(sorted(net.link("eth1").addresses), ["10.0.1.1/24"]);
}

#[tokio::test]
async fn a_change_that_silently_does_not_stick_is_reported() {
    struct Deaf(Fake);
    #[async_trait]
    impl Network for Deaf {
        async fn links(&self) -> Result<Vec<LinkSnapshot>> {
            self.0.links().await
        }
        async fn set_mtu(&self, _: &str, _: u32) -> Result<()> {
            Ok(())
        }
        async fn set_up(&self, _: &str, _: bool) -> Result<()> {
            Ok(())
        }
        async fn add_address(&self, _: &str, _: IpNetwork) -> Result<()> {
            Ok(())
        }
        async fn delete_address(&self, _: &str, _: IpNetwork) -> Result<()> {
            Ok(())
        }
    }
    let net = Deaf(Fake::new(vec![link("eth0", false, &[])]));
    let targets = [additive("eth0", true, 1500, &[])];
    let first = plan(&net.links().await.unwrap(), &targets);
    let out = converge(&net, &first, &targets, OnError::Stop, &mut |_, _| {}).await;
    assert!(!out.is_success());
    assert_eq!(out.remaining.len(), 1);
}

#[test]
fn legacy_history_entry_does_not_remove_addresses() {
    let entry = HistoryEntry {
        id: "old".into(),
        timestamp: String::new(),
        operation: "rollback".into(),
        description: String::new(),
        state: r#"[{"index":2,"name":"eth0","state":"Down","mtu":1400,
                   "mac_address":null,"addresses":[]}]"#
            .into(),
        format: 0,
    };
    let saved = entry.links().unwrap();
    let target = Target::restore(&saved[0], entry.addresses_recorded());
    let p = plan(&[link("eth0", true, &["10.0.0.1/24"])], &[target]);
    assert!(!p
        .steps
        .iter()
        .any(|s| matches!(s, Step::RemoveAddress { .. })));
    assert_eq!(p.steps.len(), 2);
}

#[test]
fn history_ids_never_collide() {
    let (store, dir) = temp_store("ids");
    let links = [link("eth0", true, &["10.0.0.1/24"])];
    let a = store.record("apply", "a", &links).unwrap();
    let b = store.record("apply", "b", &[]).unwrap();
    assert_ne!(a, b);
    assert_eq!(store.load(&a).unwrap().links().unwrap(), links);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unwritable_history_is_an_error() {
    let (_, path) = temp_store("unwritable");
    std::fs::write(&path, "a file, not a directory").unwrap();
    assert!(HistoryStore::new(path.clone())
        .record("apply", "x", &[])
        .is_err());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn bad_input_is_rejected() {
    assert!(parse_address("10.0.0.1/33").is_err());
    assert!(parse_address("2001:db8::1/129").is_err());
    assert!(parse_address("10.0.0.1").is_err());
    assert!(parse_state("sideways").is_err());
    assert!(parse_state("Up").unwrap());
}

#[test]
fn snapshot_separates_unmanaged_addresses() {
    let info = netctl_types::LinkInfo {
        index: 2,
        name: "eth0".into(),
        state: netctl_types::LinkState::Up,
        mtu: 1500,
        mac_address: None,
        addresses: vec![ip("10.0.0.1/24"), ip("192.168.1.7/24"), ip("fe80::1/64")],
        dynamic_addresses: vec![ip("192.168.1.7/24")],
    };
    let snap = LinkSnapshot::from(&info);
    assert_eq!(sorted(snap.addresses), ["10.0.0.1/24"]);
    assert_eq!(snap.unmanaged.len(), 2);
}
