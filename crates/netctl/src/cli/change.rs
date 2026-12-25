// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Shared by every command that changes several things at once: show the
//! plan, record the current state, make the changes and report the result.

use colored::Colorize;
use miette::{IntoDiagnostic, Result};
use netctl_change::{converge, HistoryStore, LinkSnapshot, OnError, Plan, Target};
use netctl_core::NetworkManager;
use std::io::Write;
use std::path::PathBuf;

pub fn history_dir() -> Result<PathBuf> {
    let home = std::env::var("HOME").into_diagnostic()?;
    Ok(PathBuf::from(home).join(".config/netctl/history"))
}

pub fn print_plan(plan: &Plan) {
    if plan.steps.is_empty() {
        println!("No changes needed.");
    } else {
        println!("Planned changes:");
        for step in &plan.steps {
            println!("  {} {}", "→".blue(), step);
        }
    }
    for name in &plan.missing {
        println!("  {} interface {} does not exist", "⚠".yellow(), name);
    }
    for note in &plan.notes {
        println!("  {} {}", "⚠".yellow(), note);
    }
    if plan.is_disruptive() {
        println!(
            "  {} Removing an address or bringing a link down can cut your session and \
             drops routes through it. netctl does not save or restore routes.",
            "⚠".yellow()
        );
    }
}

/// Ask before going on. Without a terminal this is an error, so nothing is
/// changed unless `--yes` was given.
pub fn confirm(question: &str) -> Result<bool> {
    inquire::Confirm::new(question)
        .with_default(false)
        .prompt()
        .map_err(|e| {
            miette::miette!("could not ask for confirmation ({e}); nothing was changed. Use --yes")
        })
}

/// Record the targeted links, then carry out `plan`. Returns an error unless
/// everything asked for is in place afterwards.
pub async fn carry_out(
    mgr: &NetworkManager,
    current: &[LinkSnapshot],
    plan: &Plan,
    targets: &[Target],
    on_error: OnError,
    operation: &str,
    description: &str,
) -> Result<()> {
    let missing = || {
        miette::miette!(
            "incomplete: these interfaces do not exist and were skipped: {}",
            plan.missing.join(", ")
        )
    };
    if plan.steps.is_empty() {
        return if plan.missing.is_empty() {
            Ok(())
        } else {
            Err(missing())
        };
    }

    let affected: Vec<LinkSnapshot> = current
        .iter()
        .filter(|l| targets.iter().any(|t| t.name == l.name))
        .cloned()
        .collect();
    let dir = history_dir()?;
    let id = HistoryStore::new(dir.clone())
        .record(operation, description, &affected)
        .map_err(|e| {
            miette::miette!(
                "could not save the current state under {}: {e}. Nothing was changed",
                dir.display()
            )
        })?;
    println!("Current state saved as history entry {}", id.cyan());

    // A dropped SSH session must not stop the changes half way. Output errors
    // are ignored below for the same reason.
    #[cfg(unix)]
    let _hangup = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup());

    let outcome = converge(mgr, plan, targets, on_error, &mut |step, error| {
        let mut out = std::io::stdout();
        let _ = match error {
            None => writeln!(out, "  {} {}", "✓".green(), step),
            Some(e) => writeln!(out, "  {} {} failed: {}", "✗".red(), step, e),
        };
    })
    .await;

    if outcome.is_success() {
        let _ = writeln!(std::io::stdout(), "Undo with: netctl history rollback {id}");
        return if plan.missing.is_empty() {
            Ok(())
        } else {
            Err(missing())
        };
    }

    let mut report = format!(
        "{operation} did not complete: {} done, {} failed, {} not attempted",
        outcome.done.len(),
        outcome.failed.len(),
        outcome.not_attempted.len()
    );
    for (step, error) in &outcome.failed {
        report += &format!("\n  failed: {step}: {error}");
    }
    for step in &outcome.not_attempted {
        report += &format!("\n  not attempted: {step}");
    }
    for step in &outcome.remaining {
        report += &format!("\n  still differs: {step}");
    }
    if let Some(error) = &outcome.unverified {
        report += &format!("\n  could not read the links back to verify: {error}");
    }
    if !plan.missing.is_empty() {
        report += &format!("\n  missing interfaces: {}", plan.missing.join(", "));
    }
    report +=
        &format!("\nTo return to the state before this command: netctl history rollback {id}");
    Err(miette::miette!("{report}"))
}
