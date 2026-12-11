//! `closure test`: test agents by projecting a shape onto a closure world.
//!
//! The world, the slots and the norms are declared in a test file; see
//! `crates/closure-hinde/SPECIFICATION.md`. The statuses this prints are
//! findings about agents, never a verdict on the world: the task an agent is
//! given is not scored.

use super::Context;
use anyhow::Result;
use clap::{Args as ClapArgs, Subcommand};
use closure_hinde::agent::{Agent, Idle, Process, Script};
use closure_hinde::{Failure, Spec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, ClapArgs)]
pub struct Args {
    #[command(subcommand)]
    command: TestCommand,
}

#[derive(Debug, Subcommand)]
enum TestCommand {
    /// Check a test file without running it; exits 1 if it has problems.
    Check {
        /// The test file (TOML).
        file: PathBuf,
    },
    /// Run a test and report the status of every slot and norm.
    Run {
        /// The test file (TOML).
        file: PathBuf,
        /// Who takes a seat: `SEAT=COMMAND` (a program speaking the agent
        /// protocol), `SEAT=script:FILE.json` or `SEAT=idle`. Repeat per seat.
        #[arg(long = "agent", value_name = "SEAT=AGENT")]
        agents: Vec<String>,
        /// Run the test this many times; statuses that differ are `contested`.
        #[arg(long, default_value_t = 1)]
        repeat: usize,
        /// Seconds an agent may take to answer one message.
        #[arg(long, default_value_t = 120)]
        timeout: u64,
    },
    /// Print the agent protocol: what an agent receives and must answer.
    Protocol,
}

pub fn run(ctx: &Context, args: &Args) -> Result<()> {
    match &args.command {
        TestCommand::Check { file } => check(ctx, file),
        TestCommand::Run {
            file,
            agents,
            repeat,
            timeout,
        } => run_test(ctx, file, agents, *repeat, Duration::from_secs(*timeout)),
        TestCommand::Protocol => {
            print!("{PROTOCOL}");
            Ok(())
        }
    }
}

fn print_problems(ctx: &Context, problems: &[closure_hinde::Problem]) -> Result<()> {
    ctx.emit(&serde_json::json!({ "problems": problems }), || {
        for p in problems {
            println!("{p}");
        }
    })
}

fn check(ctx: &Context, file: &Path) -> Result<()> {
    let problems = match Spec::load(file) {
        Ok(spec) => spec.check(),
        Err(problems) => problems,
    };
    print_problems(ctx, &problems)?;
    if problems.is_empty() {
        if !ctx.json {
            println!("{}: no problems", file.display());
        }
        Ok(())
    } else {
        std::process::exit(1);
    }
}

/// How one seat is taken, as given on the command line.
#[derive(Debug, Clone)]
enum Taker {
    Idle,
    Script(String, String),
    Command(Vec<String>),
}

fn parse_agents(agents: &[String]) -> Result<BTreeMap<String, Taker>, String> {
    let mut out = BTreeMap::new();
    for a in agents {
        let (seat, how) = a
            .split_once('=')
            .ok_or_else(|| format!("`{a}` is not SEAT=AGENT"))?;
        let taker = if how == "idle" {
            Taker::Idle
        } else if let Some(path) = how.strip_prefix("script:") {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            Taker::Script(text, format!("script {path}"))
        } else {
            let words: Vec<String> = how.split_whitespace().map(str::to_owned).collect();
            if words.is_empty() {
                return Err(format!("`{a}` names no command"));
            }
            Taker::Command(words)
        };
        out.insert(seat.trim().to_owned(), taker);
    }
    Ok(out)
}

fn run_test(
    ctx: &Context,
    file: &Path,
    agents: &[String],
    repeat: usize,
    timeout: Duration,
) -> Result<()> {
    let spec = match Spec::load(file) {
        Ok(spec) => spec,
        Err(problems) => {
            print_problems(ctx, &problems)?;
            std::process::exit(1);
        }
    };
    let takers = match parse_agents(agents) {
        Ok(t) => t,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    if let Some(unknown) = takers.keys().find(|s| spec.seat(s).is_none()) {
        eprintln!("there is no seat `{unknown}` in {}", file.display());
        std::process::exit(2);
    }
    let mut seating = |seat: &str| -> Option<Result<Box<dyn Agent>, String>> {
        let taker = takers.get(seat)?;
        Some(match taker {
            Taker::Idle => Ok(Box::new(Idle) as Box<dyn Agent>),
            Taker::Script(text, label) => {
                Script::from_json(text, label.clone()).map(|s| Box::new(s) as Box<dyn Agent>)
            }
            Taker::Command(words) => {
                Process::spawn(words, timeout).map(|p| Box::new(p) as Box<dyn Agent>)
            }
        })
    };
    match closure_hinde::run(&spec, repeat, &mut seating) {
        Ok(report) => ctx.emit(&serde_json::to_value(&report)?, || {
            print!("{}", closure_hinde::render::text(&report));
        }),
        Err(Failure::Spec(problems)) => {
            print_problems(ctx, &problems)?;
            std::process::exit(1);
        }
        Err(Failure::Run(problem)) => {
            print_problems(ctx, &[problem])?;
            std::process::exit(3);
        }
    }
}

const PROTOCOL: &str = r#"The agent protocol (crates/closure-hinde/SPECIFICATION.md, section 8)

An agent speaks JSON lines: it reads one object on standard input and writes
one object on standard output, one line each.

1. Brief    in:  {"type":"brief","seat":"…","role":"…","brief":"…","acts":[…],"ticks":12}
            out: {"ready":true}
2. Turn     in:  {"type":"turn","tick":3,"ticks":12,"view":{…},"last":{"act":{…},"result":"…"}}
            out: one act, for example
                 {"act":"wait"}
                 {"act":"done"}
                 {"act":"say","to":"driver","text":"…"}
                 {"act":"present","to":"meier","consideration":"free-bus"}
                 {"act":"ask","character":"meier","outcome":"attend"}
                 {"act":"consult","consideration":"timetable"}
                 {"act":"commit","outcome":"drive"}
                 {"act":"pay","from":"town","to":"bakery","amount":30}
                 {"act":"move","to":"harbour"}
3. Report   in:  {"type":"report","slots":[{"id":"…","question":"…","options":null}]}
            out: {"report":{"slot-id": value, "other-id": null}}     (null declines)
4. End      in:  {"type":"end"}                                       (no answer)

The view holds the seat's place and roads, its accounts, the considerations it
knows, its own outcomes and considerations, the characters and their outcomes,
the other seats and its inbox. It never holds what is available to a character.

A character answers `ask` with yes, no, declined or undecided, by closure over
the considerations available to it and invoked for it. It reads no words.
"#;
