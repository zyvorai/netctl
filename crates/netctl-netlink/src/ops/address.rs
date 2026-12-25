// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use crate::NetlinkHandle;
use async_trait::async_trait;
use netctl_types::{Error, IpNetwork, Result};
use netlink_packet_route::address::{
    AddressAttribute, AddressFlag, AddressHeaderFlag, AddressMessage,
};
use std::net::IpAddr;
use tracing::{info, instrument};

/// One address as the kernel reports it.
#[derive(Debug, Clone, Copy)]
pub struct AddressEntry {
    pub index: u32,
    pub network: IpNetwork,
    /// False for addresses with a lifetime (DHCP, SLAAC, temporary).
    pub permanent: bool,
}

#[async_trait]
pub trait AddressOps {
    async fn list_addresses(&self) -> Result<Vec<AddressEntry>>;
    async fn add_address(&self, index: u32, network: IpNetwork) -> Result<()>;
    async fn delete_address(&self, index: u32, network: IpNetwork) -> Result<()>;
}

/// The interface's own address. On point-to-point links `IFA_ADDRESS` is the
/// peer, so `IFA_LOCAL` wins when both are present.
fn own_address(message: &AddressMessage) -> Option<IpAddr> {
    let mut address = None;
    for attr in &message.attributes {
        match attr {
            AddressAttribute::Local(a) => return Some(*a),
            AddressAttribute::Address(a) => address = Some(*a),
            _ => {}
        }
    }
    address
}

fn is_permanent(message: &AddressMessage) -> bool {
    message.header.flags.contains(&AddressHeaderFlag::Permanent)
        || message
            .attributes
            .iter()
            .any(|a| matches!(a, AddressAttribute::Flags(f) if f.contains(&AddressFlag::Permanent)))
}

async fn dump(handle: &NetlinkHandle) -> Result<Vec<AddressMessage>> {
    use futures::TryStreamExt;
    handle
        .handle()
        .address()
        .get()
        .execute()
        .try_collect()
        .await
        .map_err(|e| Error::netlink(format!("listing addresses: {}", e)))
}

#[async_trait]
impl AddressOps for NetlinkHandle {
    #[instrument(skip(self))]
    async fn list_addresses(&self) -> Result<Vec<AddressEntry>> {
        Ok(dump(self)
            .await?
            .iter()
            .filter_map(|m| {
                own_address(m).map(|addr| AddressEntry {
                    index: m.header.index,
                    network: IpNetwork {
                        addr,
                        prefix_len: m.header.prefix_len,
                    },
                    permanent: is_permanent(m),
                })
            })
            .collect())
    }

    #[instrument(skip(self))]
    async fn add_address(&self, index: u32, network: IpNetwork) -> Result<()> {
        info!(%network, "adding address");
        self.handle()
            .address()
            .add(index, network.addr, network.prefix_len)
            .execute()
            .await
            .map_err(|e| Error::netlink(format!("{}", e)))
    }

    #[instrument(skip(self))]
    async fn delete_address(&self, index: u32, network: IpNetwork) -> Result<()> {
        info!(%network, "deleting address");
        let message = dump(self)
            .await?
            .into_iter()
            .find(|m| {
                m.header.index == index
                    && m.header.prefix_len == network.prefix_len
                    && own_address(m) == Some(network.addr)
            })
            .ok_or_else(|| Error::netlink(format!("address {} is not present", network)))?;
        self.handle()
            .address()
            .del(message)
            .execute()
            .await
            .map_err(|e| Error::netlink(format!("{}", e)))
    }
}
