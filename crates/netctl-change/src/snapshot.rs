// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use netctl_types::{Error, IpNetwork, LinkInfo, LinkState, Result};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// The restorable state of one link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkSnapshot {
    pub name: String,
    pub up: bool,
    pub mtu: u32,
    pub mac: Option<String>,
    /// Static addresses: the ones netctl saves, adds and removes.
    pub addresses: Vec<IpNetwork>,
    /// Link-local and dynamic addresses, which the kernel or a DHCP/RA client
    /// owns. netctl never removes them and does not restore them.
    pub unmanaged: Vec<IpNetwork>,
}

fn is_link_local(addr: &IpAddr) -> bool {
    match addr {
        IpAddr::V4(a) => a.is_link_local(),
        IpAddr::V6(a) => a.segments()[0] & 0xffc0 == 0xfe80,
    }
}

impl From<&LinkInfo> for LinkSnapshot {
    fn from(link: &LinkInfo) -> Self {
        let (unmanaged, addresses) = link
            .addresses
            .iter()
            .copied()
            .partition(|a| is_link_local(&a.addr) || link.dynamic_addresses.contains(a));
        Self {
            name: link.name.clone(),
            up: link.state == LinkState::Up,
            mtu: link.mtu,
            mac: link.mac_address.map(|m| m.to_string()),
            addresses,
            unmanaged,
        }
    }
}

/// Parse `address/prefix`, rejecting prefixes the address family cannot have.
pub fn parse_address(input: &str) -> Result<IpNetwork> {
    let network: IpNetwork = input.parse()?;
    let max = if network.addr.is_ipv4() { 32 } else { 128 };
    if network.prefix_len > max {
        return Err(Error::InvalidCidr {
            input: input.to_string(),
        });
    }
    Ok(network)
}

/// Parse `up` or `down`, in any case. Returns true for up.
pub fn parse_state(input: &str) -> Result<bool> {
    match input.to_ascii_lowercase().as_str() {
        "up" => Ok(true),
        "down" => Ok(false),
        _ => Err(Error::Generic(format!(
            "invalid state '{input}': use 'up' or 'down'"
        ))),
    }
}
