// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use super::change::{carry_out, print_plan};
use clap::Args;
use colored::Colorize;
use miette::{IntoDiagnostic, Result};
use netctl_change::{parse_address, parse_state, plan, Network, OnError, Target};
use netctl_core::NetworkManager;
use serde::de::IgnoredAny;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Args)]
pub struct ApplyArgs {
    /// Path to configuration file (YAML or TOML)
    file: PathBuf,

    /// Dry run - show what would be applied without making changes
    #[arg(long, short = 'n')]
    dry_run: bool,
}

#[derive(Debug, Deserialize)]
struct NetworkConfig {
    interfaces: Vec<InterfaceConfig>,
    #[serde(flatten)]
    other: BTreeMap<String, IgnoredAny>,
}

#[derive(Debug, Deserialize)]
struct InterfaceConfig {
    name: String,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    mtu: Option<u32>,
    #[serde(default)]
    addresses: Vec<String>,
    #[serde(flatten)]
    other: BTreeMap<String, IgnoredAny>,
}

/// Check the whole file before anything is changed.
fn targets(config: &NetworkConfig) -> Result<Vec<Target>> {
    let mut targets: Vec<Target> = Vec::new();
    for iface in &config.interfaces {
        let bad = |e| miette::miette!("{}: {e}. Nothing was changed", iface.name);
        if targets.iter().any(|t| t.name == iface.name) {
            return Err(miette::miette!(
                "{} is listed twice. Nothing was changed",
                iface.name
            ));
        }
        targets.push(Target {
            name: iface.name.clone(),
            up: iface
                .state
                .as_deref()
                .map(parse_state)
                .transpose()
                .map_err(bad)?,
            mtu: iface.mtu,
            addresses: iface
                .addresses
                .iter()
                .map(|a| parse_address(a))
                .collect::<netctl_types::Result<_>>()
                .map_err(bad)?,
            ..Target::default()
        });
    }
    Ok(targets)
}

fn warn_ignored(config: &NetworkConfig) {
    // `metadata` and `mac_address` are written by `netctl export`.
    let top = config.other.keys().filter(|k| *k != "metadata");
    let nested = config
        .interfaces
        .iter()
        .flat_map(|i| i.other.keys().filter(|k| *k != "mac_address"));
    for key in top.chain(nested) {
        println!("{} ignored unsupported setting '{}'", "⚠".yellow(), key);
    }
}

impl ApplyArgs {
    pub async fn execute(self) -> Result<()> {
        // Read and parse configuration file
        let config = self.read_config()?;

        println!("{}", "Network Configuration Apply".bold().cyan());
        println!("{}", "=".repeat(60));
        println!("File: {}", self.file.display());

        if self.dry_run {
            println!("{}", "DRY RUN - No changes will be made".yellow().bold());
        }
        println!();

        warn_ignored(&config);
        let targets = targets(&config)?;

        let mgr = NetworkManager::new().await?;
        let current = mgr.links().await?;
        let plan = plan(&current, &targets);
        print_plan(&plan);

        if !plan.missing.is_empty() {
            return Err(miette::miette!(
                "no such interface: {}. Nothing was changed",
                plan.missing.join(", ")
            ));
        }
        if self.dry_run {
            println!("\n{}", "Dry run complete - no changes were made".yellow());
            return Ok(());
        }

        carry_out(
            &mgr,
            &current,
            &plan,
            &targets,
            OnError::Stop,
            "apply",
            &format!("Before apply of {}", self.file.display()),
        )
        .await?;
        println!("\n{}", "Configuration applied successfully!".green().bold());

        Ok(())
    }

    fn read_config(&self) -> Result<NetworkConfig> {
        let content = fs::read_to_string(&self.file).into_diagnostic()?;

        let config = if self.file.extension().and_then(|s| s.to_str()) == Some("toml") {
            toml::from_str(&content).into_diagnostic()?
        } else {
            // Default to YAML
            serde_yaml::from_str(&content).into_diagnostic()?
        };

        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> Result<Vec<Target>> {
        targets(&serde_yaml::from_str(yaml).unwrap())
    }

    #[test]
    fn example_configs_are_accepted() {
        let yaml = include_str!("../../../../config/network-config.example.yaml");
        let toml = include_str!("../../../../config/network-config.example.toml");
        assert_eq!(parse(yaml).unwrap().len(), 3);
        assert_eq!(targets(&toml::from_str(toml).unwrap()).unwrap().len(), 3);
    }

    #[test]
    fn invalid_values_reject_the_whole_file() {
        for bad in [
            "interfaces: [{name: eth0, state: sideways}]",
            "interfaces: [{name: eth0, addresses: [10.0.0.1]}]",
            "interfaces: [{name: eth0, addresses: [10.0.0.1/40]}]",
            "interfaces: [{name: eth0}, {name: eth0}]",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
