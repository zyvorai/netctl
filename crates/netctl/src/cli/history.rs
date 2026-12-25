// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use super::change::{carry_out, confirm, history_dir as get_history_dir, print_plan};
use clap::{Args, Subcommand};
use colored::Colorize;
use miette::{IntoDiagnostic, Result};
use netctl_change::{plan, HistoryEntry, HistoryStore, Network, OnError, Target};
use netctl_core::NetworkManager;
use std::fs;

#[derive(Args)]
pub struct HistoryCommand {
    #[command(subcommand)]
    command: HistorySubcommand,
}

#[derive(Subcommand)]
pub enum HistorySubcommand {
    /// List configuration history
    List(ListArgs),

    /// Show details of a history entry
    Show(ShowArgs),

    /// Rollback to a previous configuration
    Rollback(RollbackArgs),

    /// Clear history
    Clear(ClearArgs),
}

#[derive(Args)]
pub struct ListArgs {
    /// Maximum number of entries to show
    #[arg(short = 'n', long, default_value = "10")]
    limit: usize,
}

#[derive(Args)]
pub struct ShowArgs {
    /// History entry ID
    id: String,
}

#[derive(Args)]
pub struct RollbackArgs {
    /// History entry ID to rollback to
    id: String,

    /// Don't prompt for confirmation
    #[arg(short, long)]
    yes: bool,

    /// Show what would change without changing anything
    #[arg(long, short = 'n')]
    dry_run: bool,
}

#[derive(Args)]
pub struct ClearArgs {
    /// Don't prompt for confirmation
    #[arg(short, long)]
    yes: bool,
}

impl HistoryCommand {
    pub async fn execute(self) -> Result<()> {
        match self.command {
            HistorySubcommand::List(args) => args.execute().await,
            HistorySubcommand::Show(args) => args.execute().await,
            HistorySubcommand::Rollback(args) => args.execute().await,
            HistorySubcommand::Clear(args) => args.execute().await,
        }
    }
}

impl ListArgs {
    pub async fn execute(self) -> Result<()> {
        let history_dir = get_history_dir()?;

        if !history_dir.exists() {
            println!("{}", "No history found".yellow());
            return Ok(());
        }

        let mut entries = load_all_history()?;
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        if entries.is_empty() {
            println!("{}", "No history found".yellow());
            return Ok(());
        }

        println!("\n{}", "Configuration History".bold().cyan());
        println!("{}", "=".repeat(80));
        println!();

        for (idx, entry) in entries.iter().take(self.limit).enumerate() {
            println!(
                "{} {} {}",
                format!("{}.", idx + 1).cyan(),
                entry.id.green().bold(),
                format!("({})", entry.timestamp).dimmed()
            );
            println!("   Operation: {}", entry.operation.yellow());
            println!("   {}", entry.description);
            println!();
        }

        if entries.len() > self.limit {
            println!(
                "{}",
                format!("... and {} more entries", entries.len() - self.limit).dimmed()
            );
        }

        Ok(())
    }
}

impl ShowArgs {
    pub async fn execute(self) -> Result<()> {
        let entry = load_history_entry(&self.id)?;

        println!("\n{}", "History Entry Details".bold().cyan());
        println!("{}", "=".repeat(80));
        println!();
        println!("ID:          {}", entry.id.green().bold());
        println!("Timestamp:   {}", entry.timestamp);
        println!("Operation:   {}", entry.operation.yellow());
        println!("Description: {}", entry.description);
        println!();
        println!("{}", "Configuration State:".bold());
        println!("{}", entry.state);
        println!();

        Ok(())
    }
}

impl RollbackArgs {
    pub async fn execute(self) -> Result<()> {
        let entry = load_history_entry(&self.id)?;

        println!("\n{}", "Rollback Configuration".bold().cyan());
        println!("{}", "=".repeat(80));
        println!();
        println!("Rolling back to:");
        println!("  ID:        {}", entry.id.green());
        println!("  Timestamp: {}", entry.timestamp);
        println!("  Operation: {}", entry.operation);
        println!();

        let recorded = entry.addresses_recorded();
        if !recorded {
            println!(
                "{} This entry is from an older netctl and records no addresses; \
                 only link state and MTU are restored.",
                "⚠".yellow()
            );
        }
        let targets: Vec<Target> = entry
            .links()?
            .iter()
            .map(|l| Target::restore(l, recorded))
            .collect();

        let mgr = NetworkManager::new().await?;
        let current = mgr.links().await?;
        let plan = plan(&current, &targets);
        print_plan(&plan);

        if self.dry_run {
            return Ok(());
        }
        if !plan.steps.is_empty() && !self.yes && !confirm("Are you sure you want to rollback?")? {
            println!("{}", "Rollback cancelled".yellow());
            return Ok(());
        }

        carry_out(
            &mgr,
            &current,
            &plan,
            &targets,
            OnError::Continue,
            "rollback",
            &format!("Before rollback to {}", entry.id),
        )
        .await?;
        println!("{} Rolled back to {}", "✓".green(), entry.id.green());

        Ok(())
    }
}

impl ClearArgs {
    pub async fn execute(self) -> Result<()> {
        if !self.yes {
            use inquire::Confirm;
            let confirmed = Confirm::new("Are you sure you want to clear all history?")
                .with_default(false)
                .prompt()
                .into_diagnostic()?;

            if !confirmed {
                println!("{}", "Clear cancelled".yellow());
                return Ok(());
            }
        }

        let history_dir = get_history_dir()?;
        if history_dir.exists() {
            fs::remove_dir_all(&history_dir).into_diagnostic()?;
            fs::create_dir_all(&history_dir).into_diagnostic()?;
            println!("{} History cleared", "✓".green());
        } else {
            println!("{}", "No history to clear".yellow());
        }

        Ok(())
    }
}

fn load_all_history() -> Result<Vec<HistoryEntry>> {
    let history_dir = get_history_dir()?;

    if !history_dir.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();

    for entry in fs::read_dir(&history_dir).into_diagnostic()? {
        let entry = entry.into_diagnostic()?;
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(hist_entry) = serde_json::from_str::<HistoryEntry>(&content) {
                    entries.push(hist_entry);
                }
            }
        }
    }

    Ok(entries)
}

fn load_history_entry(id: &str) -> Result<HistoryEntry> {
    Ok(HistoryStore::new(get_history_dir()?).load(super::validate_name(id)?)?)
}
