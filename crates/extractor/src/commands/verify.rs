use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use vts_extract::verify::{record_verification, VerificationReport};

/// Report a verification result against a generated skill package.
///
/// Without `yes` this only prints the outcome. Recording the report and
/// stamping the badge waits for an explicit human approval.
pub fn run(skill: &str, report_path: &str, yes: bool) -> Result<()> {
    let raw = fs::read_to_string(report_path)
        .with_context(|| format!("no verification report at {report_path}"))?;
    let report: VerificationReport =
        serde_json::from_str(&raw).context("verification report is not valid for schema v1")?;
    if !yes {
        let preview = vts_extract::verify::preview_verification(Path::new(skill), &report)?;
        let cited: usize = preview.steps.iter().map(|s| s.repairs.len()).sum();
        println!(
            "verification preview: {} ({} step outcomes, {cited} repair signals cited) — nothing \
             was written in {skill}",
            if preview.verified {
                "VERIFIED"
            } else {
                "NOT VERIFIED"
            },
            preview.steps.len()
        );
        println!(
            "\nNothing was written. Show this outcome to the user, then re-run with `--yes` to \
             record it and stamp the badge."
        );
        return Ok(());
    }
    let recorded = record_verification(Path::new(skill), &report)?;
    let cited: usize = recorded.steps.iter().map(|s| s.repairs.len()).sum();
    println!(
        "verification recorded: {} ({} step outcomes, {cited} repair signals cited) — badge \
         stamped in {skill}/SKILL.md",
        if recorded.verified {
            "VERIFIED"
        } else {
            "NOT VERIFIED"
        },
        recorded.steps.len()
    );
    Ok(())
}
