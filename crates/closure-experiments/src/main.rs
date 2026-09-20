//! CLI entry point: run a named scenario or persona set and write JSON.
//!
//! ```text
//! closure-experiments hydrofoil --out results/hydrofoil.json
//! closure-experiments hydrofoil-personas --out results/hydrofoil_personas.json
//! ```
//!
//! Meant for continuous, repeated use as scenarios are revised: re-run after
//! editing edge weights in a scenario/persona module, diff the JSON against
//! a prior run to see what moved.

use clap::Parser;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "closure-experiments", version)]
struct Cli {
    /// Which set to run.
    #[arg(value_enum)]
    set: RunSet,

    /// Where to write the JSON report. Defaults to
    /// `results/<set>.json` under the current directory.
    #[arg(long)]
    out: Option<PathBuf>,

    /// Pretty-print the JSON (default: compact).
    #[arg(long)]
    pretty: bool,
}

#[derive(Clone, clap::ValueEnum)]
enum RunSet {
    /// Cost of reaching each contact position (σ, per scenario).
    Hydrofoil,
    /// Cost of being a person who qualifies to occupy each position (χ, per
    /// persona).
    HydrofoilPersonas,
}

#[derive(Serialize)]
struct ScenarioOutput {
    set: String,
    scenarios: Vec<closure_experiments::ScenarioReport>,
}

#[derive(Serialize)]
struct PersonaOutput {
    set: String,
    personas: Vec<closure_experiments::PersonaReport>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let (set_name, json) = match cli.set {
        RunSet::Hydrofoil => {
            let output = ScenarioOutput {
                set: "hydrofoil".to_string(),
                scenarios: closure_experiments::hydrofoil::all(),
            };
            for s in &output.scenarios {
                println!(
                    "  {:<15} order={:<3} floor={:<6.2} hardest={:<6.2} mean={:.2}",
                    s.name,
                    s.order,
                    s.floor.unwrap_or(f64::NAN),
                    s.hardest_position.unwrap_or(f64::NAN),
                    s.mean_separation_cost,
                );
            }
            let json = render(&output, cli.pretty)?;
            ("hydrofoil", json)
        }
        RunSet::HydrofoilPersonas => {
            let output = PersonaOutput {
                set: "hydrofoil-personas".to_string(),
                personas: closure_experiments::hydrofoil_personas::all(),
            };
            for p in &output.personas {
                println!(
                    "  {:<22} traits={:<3} chi={:<6.2} floor={:<6.2} weakest={}",
                    p.name,
                    p.trait_count,
                    p.chi,
                    p.floor.unwrap_or(f64::NAN),
                    p.weakest_trait
                        .as_ref()
                        .map(|t| t.name.as_str())
                        .unwrap_or("-"),
                );
            }
            let json = render(&output, cli.pretty)?;
            ("hydrofoil_personas", json)
        }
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

    Ok(())
}

fn render<T: Serialize>(value: &T, pretty: bool) -> anyhow::Result<String> {
    Ok(if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    })
}
