//! CLI entry point: run a named scenario set and write JSON.
//!
//! ```text
//! closure-experiments hydrofoil --out results/hydrofoil.json
//! ```
//!
//! Meant for continuous, repeated use as scenarios are revised: re-run after
//! editing edge weights in a scenario module, diff the JSON against a prior
//! run to see what moved.

use clap::Parser;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "closure-experiments", version)]
struct Cli {
    /// Which scenario set to run.
    #[arg(value_enum)]
    set: ScenarioSet,

    /// Where to write the JSON report. Defaults to
    /// `results/<set>.json` under the current directory.
    #[arg(long)]
    out: Option<PathBuf>,

    /// Pretty-print the JSON (default: compact).
    #[arg(long)]
    pretty: bool,
}

#[derive(Clone, clap::ValueEnum)]
enum ScenarioSet {
    Hydrofoil,
}

#[derive(Serialize)]
struct RunOutput {
    set: String,
    scenarios: Vec<closure_experiments::ScenarioReport>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let (set_name, scenarios) = match cli.set {
        ScenarioSet::Hydrofoil => ("hydrofoil", closure_experiments::hydrofoil::all()),
    };

    let output = RunOutput {
        set: set_name.to_string(),
        scenarios,
    };

    let json = if cli.pretty {
        serde_json::to_string_pretty(&output)?
    } else {
        serde_json::to_string(&output)?
    };

    let out_path = cli
        .out
        .unwrap_or_else(|| PathBuf::from(format!("results/{set_name}.json")));

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(&out_path, json)?;

    println!("wrote {}", out_path.display());
    for scenario in &output.scenarios {
        println!(
            "  {:<15} order={:<3} floor={:<6.2} hardest={:<6.2} mean={:.2}",
            scenario.name,
            scenario.order,
            scenario.floor.unwrap_or(f64::NAN),
            scenario.hardest_position.unwrap_or(f64::NAN),
            scenario.mean_separation_cost,
        );
    }

    Ok(())
}
