// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use crate::{parse_state, LinkSnapshot};
use netctl_types::{Error, LinkInfo, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

/// Entries with this format record addresses. Format 0 entries, written by
/// netctl 1.1.1 and earlier, hold a list of `LinkInfo` with no addresses.
const FORMAT: u32 = 2;

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp: String,
    pub operation: String,
    pub description: String,
    pub state: String, // JSON-serialized network state
    #[serde(default)]
    pub format: u32,
}

impl HistoryEntry {
    pub fn addresses_recorded(&self) -> bool {
        self.format >= FORMAT
    }

    pub fn links(&self) -> Result<Vec<LinkSnapshot>> {
        let bad = |e: serde_json::Error| {
            Error::Generic(format!("history entry '{}' is unreadable: {e}", self.id))
        };
        match self.format {
            0 => {
                let links: Vec<LinkInfo> = serde_json::from_str(&self.state).map_err(bad)?;
                Ok(links.iter().map(Into::into).collect())
            }
            FORMAT => serde_json::from_str(&self.state).map_err(bad),
            other => Err(Error::Generic(format!(
                "history entry '{}' has format {other}, written by a newer netctl",
                self.id
            ))),
        }
    }
}

/// Parse the state words used in backup and profile files.
impl LinkSnapshot {
    pub fn from_saved(
        name: &str,
        state: &str,
        mtu: u32,
        mac: Option<&str>,
        addresses: &[String],
        unmanaged: &[String],
    ) -> Result<Self> {
        let parse = |list: &[String]| {
            list.iter()
                .map(|a| crate::parse_address(a))
                .collect::<Result<Vec<_>>>()
        };
        Ok(Self {
            name: name.to_string(),
            up: parse_state(state)?,
            mtu,
            mac: mac.map(str::to_string),
            addresses: parse(addresses)?,
            unmanaged: parse(unmanaged)?,
        })
    }
}

pub struct HistoryStore {
    dir: PathBuf,
}

impl HistoryStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Write `links` as a new entry and return its id. The data is on disk
    /// when this returns, and an existing entry is never overwritten.
    pub fn record(
        &self,
        operation: &str,
        description: &str,
        links: &[LinkSnapshot],
    ) -> Result<String> {
        fs::create_dir_all(&self.dir)?;
        let now = chrono::Utc::now();
        let base = now.format("%Y%m%d_%H%M%S").to_string();
        let state = serde_json::to_string_pretty(links)
            .map_err(|e| Error::Generic(format!("cannot serialize state: {e}")))?;

        for n in 1..1000 {
            let id = if n == 1 {
                base.clone()
            } else {
                format!("{base}_{n}")
            };
            let path = self.dir.join(format!("{id}.json"));
            let mut file = match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            };
            let entry = HistoryEntry {
                id: id.clone(),
                timestamp: now.to_rfc3339(),
                operation: operation.to_string(),
                description: description.to_string(),
                state,
                format: FORMAT,
            };
            let json = serde_json::to_string_pretty(&entry)
                .map_err(|e| Error::Generic(format!("cannot serialize entry: {e}")))?;
            if let Err(e) = file
                .write_all(json.as_bytes())
                .and_then(|()| file.sync_all())
            {
                let _ = fs::remove_file(&path);
                return Err(e.into());
            }
            return Ok(id);
        }
        Err(Error::Generic("no free history id".to_string()))
    }

    /// `id` must already be checked to be a plain file name.
    pub fn load(&self, id: &str) -> Result<HistoryEntry> {
        let path = self.dir.join(format!("{id}.json"));
        if !path.exists() {
            return Err(Error::Generic(format!("History entry '{id}' not found")));
        }
        serde_json::from_str(&fs::read_to_string(path)?)
            .map_err(|e| Error::Generic(format!("history entry '{id}' is unreadable: {e}")))
    }
}
