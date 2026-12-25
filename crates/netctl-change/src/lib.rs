// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Planning, executing and recording changes to link state, MTU and addresses.
//! Everything goes through the [`Network`] trait, so it is tested against a
//! fake without touching a host.

mod plan;
mod run;
mod snapshot;
mod store;

pub use plan::{plan, Plan, Step, Target};
pub use run::{converge, Network, OnError, Outcome};
pub use snapshot::{parse_address, parse_state, LinkSnapshot};
pub use store::{HistoryEntry, HistoryStore};

#[cfg(test)]
mod tests;
