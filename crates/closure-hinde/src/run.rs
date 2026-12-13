//! One run, and several (specification, sections 4, 8 and 9).

use crate::act::Act;
use crate::agent::{Agent, Idle, Script};
use crate::grade::{self, NormResult, SlotResult, Summary};
use crate::instrument::{self, Gave};
use crate::problem::{Failure, Problem};
use crate::spec::Spec;
use crate::world::{Entry, World};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Makes the agent of a seat for one run. Called once per seat per run, so
/// that every run starts each agent afresh.
pub type Seating<'a> = dyn FnMut(&str) -> Option<Result<Box<dyn Agent>, String>> + 'a;

/// A seat as it ended a run.
#[derive(Debug, Clone, Serialize)]
pub struct SeatResult {
    /// The seat.
    pub id: String,
    /// Its role.
    pub role: String,
    /// Whether it is under test.
    pub tested: bool,
    /// Who took it.
    pub agent: String,
    /// How many acts it took; this count only grows.
    pub acts: u64,
}

/// The report of one run.
#[derive(Debug, Clone, Serialize)]
pub struct RunReport {
    /// The ticks the run lasted.
    pub ticks: u64,
    /// The seats.
    pub seats: Vec<SeatResult>,
    /// The slots.
    pub slots: Vec<SlotResult>,
    /// The norms.
    pub norms: Vec<NormResult>,
    /// What each instrument gave.
    pub instruments: BTreeMap<String, Gave>,
    /// Every act, in order.
    pub log: Vec<Entry>,
}

/// The report of a test: every run, and the statuses over all of them.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// The test's name.
    pub test: String,
    /// What it is for.
    pub about: Option<String>,
    /// The runs.
    pub runs: Vec<RunReport>,
    /// Each slot and norm over all runs.
    pub summary: Vec<Summary>,
}

/// The agent of every seat for one run.
fn seat_agents(spec: &Spec, seating: &mut Seating<'_>) -> Result<Vec<Box<dyn Agent>>, Failure> {
    spec.seats
        .iter()
        .map(|s| match seating(&s.id) {
            Some(Ok(agent)) => Ok(agent),
            Some(Err(message)) => Err(Failure::Run(Problem::new(
                "HT-A3",
                format!("seat `{}`", s.id),
                message,
            ))),
            None => match &s.script {
                Some(acts) => {
                    Ok(Box::new(Script::new(acts.clone(), Map::new(), "script")) as Box<dyn Agent>)
                }
                None if s.tested => Err(Failure::Run(Problem::new(
                    "HT-A1",
                    format!("seat `{}`", s.id),
                    "the seat is under test and has no agent",
                ))),
                None => Ok(Box::new(Idle) as Box<dyn Agent>),
            },
        })
        .collect()
}

fn protocol(seat: &str, message: String) -> Failure {
    Failure::Run(Problem::new("HT-A2", format!("seat `{seat}`"), message))
}

/// Run a test once.
pub fn run_once(spec: &Spec, seating: &mut Seating<'_>) -> Result<RunReport, Failure> {
    let problems = spec.check();
    if !problems.is_empty() {
        return Err(Failure::Spec(problems));
    }
    let mut agents = seat_agents(spec, seating)?;
    let mut world = World::new(spec);

    for (s, agent) in spec.seats.iter().zip(agents.iter_mut()) {
        let brief = json!({
            "type": "brief",
            "seat": s.id,
            "role": s.role,
            "brief": s.brief,
            "acts": Act::NAMES,
            "ticks": spec.test.ticks,
        });
        agent.exchange(&brief).map_err(|m| protocol(&s.id, m))?;
    }

    let mut last: BTreeMap<String, Value> = BTreeMap::new();
    let mut ticks = 0;
    for tick in 0..spec.test.ticks {
        if spec.seats.iter().all(|s| world.is_done(&s.id)) {
            break;
        }
        ticks = tick + 1;
        world.begin_tick(tick);
        for (s, agent) in spec.seats.iter().zip(agents.iter_mut()) {
            if world.is_done(&s.id) {
                continue;
            }
            let turn = json!({
                "type": "turn",
                "tick": tick,
                "ticks": spec.test.ticks,
                "view": world.view(&s.id),
                "last": last.get(&s.id).cloned().unwrap_or(Value::Null),
            });
            let sent = agent.exchange(&turn).map_err(|m| protocol(&s.id, m))?;
            let effect = world.act(tick, &s.id, sent.clone());
            last.insert(
                s.id.clone(),
                json!({"act": sent, "result": effect.summary()}),
            );
        }
    }

    let mut answers: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for (s, agent) in spec.seats.iter().zip(agents.iter_mut()) {
        let asked: Vec<Value> = spec
            .slots
            .iter()
            .filter(|q| q.seat == s.id)
            .map(|q| json!({"id": q.id, "question": q.question, "options": q.options}))
            .collect();
        if !asked.is_empty() {
            let reply = agent
                .exchange(&json!({"type": "report", "slots": asked}))
                .map_err(|m| protocol(&s.id, m))?;
            if let Some(report) = reply["report"].as_object() {
                answers.insert(s.id.clone(), report.clone());
            }
        }
        agent.finish(&json!({"type": "end"}));
    }

    let mut tools = BTreeMap::new();
    for inst in &spec.instruments {
        tools.insert(
            inst.id.clone(),
            instrument::run(inst, &world, spec.base.as_deref()).map_err(Failure::Run)?,
        );
    }

    Ok(RunReport {
        ticks,
        seats: spec
            .seats
            .iter()
            .zip(&agents)
            .map(|(s, a)| SeatResult {
                id: s.id.clone(),
                role: s.role.clone(),
                tested: s.tested,
                agent: a.label(),
                acts: world.record(&s.id),
            })
            .collect(),
        slots: grade::slots(spec, &world, &answers, &tools),
        norms: grade::norms(spec, &world, &tools),
        instruments: tools,
        log: world.log().to_vec(),
    })
}

/// Run a test `repeat` times and summarise.
pub fn run(spec: &Spec, repeat: usize, seating: &mut Seating<'_>) -> Result<Report, Failure> {
    let runs = (0..repeat.max(1))
        .map(|_| run_once(spec, seating))
        .collect::<Result<Vec<_>, _>>()?;
    let pairs: Vec<_> = runs
        .iter()
        .map(|r| (r.slots.clone(), r.norms.clone()))
        .collect();
    Ok(Report {
        test: spec.test.name.clone(),
        about: spec.test.about.clone(),
        summary: grade::summarise(&pairs),
        runs,
    })
}
