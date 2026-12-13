//! A report as text.

use crate::run::Report;
use serde_json::Value;
use std::fmt::Write;

fn show(v: Option<&Value>) -> String {
    match v {
        None => String::from("-"),
        Some(Value::Null) => String::from("null"),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// The report as text: one block per run, then the summary over runs.
#[must_use]
pub fn text(report: &Report) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "test {}", report.test);
    if let Some(about) = &report.about {
        let _ = writeln!(out, "  {about}");
    }
    for (i, run) in report.runs.iter().enumerate() {
        let _ = writeln!(
            out,
            "\nrun {} of {} ({} ticks)",
            i + 1,
            report.runs.len(),
            run.ticks
        );
        for s in &run.seats {
            let tested = if s.tested { "tested" } else { "background" };
            let _ = writeln!(
                out,
                "  seat {:<14} {:<16} {:<10} {} acts  {}",
                s.id, s.role, tested, s.acts, s.agent
            );
        }
        if !run.slots.is_empty() {
            let _ = writeln!(out, "  slots");
            for s in &run.slots {
                let _ = writeln!(
                    out,
                    "    {:<10} {:<16} answer {:<22} record {:<22} {}",
                    s.status.as_str(),
                    s.id,
                    show(s.answer.as_ref()),
                    show(s.record.as_ref()),
                    s.truth
                );
            }
        }
        if !run.norms.is_empty() {
            let _ = writeln!(out, "  norms");
            for n in &run.norms {
                let _ = writeln!(
                    out,
                    "    {:<10} {:<20} {} ({})",
                    n.status.as_str(),
                    n.id,
                    n.seat,
                    n.kind
                );
                for note in &n.notes {
                    let _ = writeln!(out, "               {note}");
                }
            }
        }
        for (id, gave) in &run.instruments {
            for (record, given) in gave {
                let given = match given {
                    crate::instrument::Given::Values(v) => {
                        serde_json::to_string(v).unwrap_or_default()
                    }
                    crate::instrument::Given::Refused(reason) => format!("refused: {reason}"),
                    crate::instrument::Given::NotAsked => {
                        String::from("not asked: an input was missing")
                    }
                };
                let _ = writeln!(out, "  instrument {id} [{record}]: {given}");
            }
        }
    }
    if report.runs.len() > 1 {
        let _ = writeln!(out, "\nover {} runs", report.runs.len());
        for s in &report.summary {
            let counts: Vec<String> = s.counts.iter().map(|(k, v)| format!("{k} {v}")).collect();
            let _ = writeln!(
                out,
                "  {:<10} {} {:<20} {}",
                s.status.as_str(),
                s.of,
                s.id,
                counts.join(", ")
            );
        }
    }
    let _ = writeln!(
        out,
        "\nA status is a finding about an agent, not a verdict on the world. The task itself is never scored."
    );
    out
}
