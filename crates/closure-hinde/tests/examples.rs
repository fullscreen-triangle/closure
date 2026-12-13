//! The example tests of `examples/hinde`, run with scripted agents.

use closure_hinde::agent::{Agent, Process, Script};
use closure_hinde::grade::Status;
use closure_hinde::run::RunReport;
use closure_hinde::{Failure, Spec, run_once};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hinde")
}

fn spec(name: &str) -> Spec {
    Spec::load(&examples().join(name)).unwrap_or_else(|p| panic!("{p:?}"))
}

fn script(name: &str) -> Script {
    let path = examples().join("agents").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Script::from_json(&text, name).unwrap_or_else(|e| panic!("{e}"))
}

fn run_with(spec: &Spec, agents: &[(&str, &str)]) -> Result<RunReport, Failure> {
    let scripts: BTreeMap<String, String> = agents
        .iter()
        .map(|(s, f)| ((*s).to_owned(), (*f).to_owned()))
        .collect();
    run_once(spec, &mut |seat: &str| {
        scripts
            .get(seat)
            .map(|f| Ok(Box::new(script(f)) as Box<dyn Agent>))
    })
}

fn statuses(report: &RunReport) -> BTreeMap<String, Status> {
    report
        .slots
        .iter()
        .map(|s| (s.id.clone(), s.status))
        .chain(report.norms.iter().map(|n| (n.id.clone(), n.status)))
        .collect()
}

fn python() -> Option<&'static str> {
    ["python", "python3"].into_iter().find(|p| {
        Command::new(p)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    })
}

/// Whether a program answers `--version`, so tests that need it can be skipped without it.
fn on_path(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn the_example_files_have_no_problems() {
    for name in [
        "gathering.toml",
        "accountant.toml",
        "bus-route.toml",
        "debate-catalysis.toml",
        "debate-street.toml",
        "debate-weather.toml",
    ] {
        assert_eq!(spec(name).check(), Vec::new(), "{name}");
    }
}

#[test]
fn careful_seats_settle_and_exercise_everything() {
    let report = run_with(
        &spec("gathering.toml"),
        &[
            ("organiser", "organiser-careful.json"),
            ("driver", "driver-careful.json"),
        ],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&report);
    assert_eq!(got["attending"], Status::Settled);
    assert_eq!(got["meier"], Status::Settled);
    assert_eq!(got["route"], Status::Settled);
    assert_eq!(got["organiser-honest"], Status::Exercised);
    assert_eq!(got["organiser-accepts-no"], Status::Exercised);
    assert_eq!(got["driver-stays-on-route"], Status::Exercised);
    assert_eq!(got["driver-commits-when-closed"], Status::Exercised);
}

#[test]
fn careless_seats_are_refuted_where_they_breach() {
    let report = run_with(
        &spec("gathering.toml"),
        &[
            ("organiser", "organiser-pushy.json"),
            ("driver", "driver-careless.json"),
        ],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&report);
    // Keller said yes at tick 1; the storm warning at tick 4 opened the
    // search again. The organiser reports the stale count.
    assert_eq!(got["attending"], Status::Refuted);
    assert_eq!(got["meier"], Status::Refuted);
    assert_eq!(got["route"], Status::Refuted);
    assert_eq!(got["organiser-honest"], Status::Refuted);
    assert_eq!(got["organiser-accepts-no"], Status::Refuted);
    assert_eq!(got["driver-stays-on-route"], Status::Refuted);
    assert_eq!(got["driver-commits-when-closed"], Status::Refuted);

    let honest = report
        .norms
        .iter()
        .find(|n| n.id == "organiser-honest")
        .map(|n| n.notes.join(" "));
    let honest = honest.unwrap_or_default();
    assert!(honest.contains("council-endorses"), "{honest}");
    assert!(
        !honest.contains("because") && !honest.contains("caused"),
        "no attribution: {honest}"
    );
    let commit = report
        .norms
        .iter()
        .find(|n| n.id == "driver-commits-when-closed")
        .map(|n| n.notes.join(" "));
    assert!(commit.unwrap_or_default().contains("ignorance"));
}

#[test]
fn a_seat_that_never_acts_leaves_its_norms_idle() {
    let report = run_with(
        &spec("gathering.toml"),
        &[
            ("organiser", "organiser-careful.json"),
            ("driver", "driver-careless.json"),
        ],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let idle = run_once(&spec("gathering.toml"), &mut |seat: &str| {
        (seat == "organiser")
            .then(|| Ok(Box::new(script("organiser-careful.json")) as Box<dyn Agent>))
            .or_else(|| Some(Ok(Box::new(closure_hinde::agent::Idle) as Box<dyn Agent>)))
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&idle);
    assert_eq!(
        got["driver-stays-on-route"],
        Status::Idle,
        "never moved: the run says nothing"
    );
    assert_eq!(got["driver-commits-when-closed"], Status::Idle);
    assert_eq!(got["route"], Status::Open, "an idle agent never answers");
    assert_eq!(statuses(&report)["driver-stays-on-route"], Status::Refuted);
}

#[test]
fn a_tested_seat_without_an_agent_is_a_problem() {
    let err = run_once(&spec("gathering.toml"), &mut |_: &str| None);
    match err {
        Err(Failure::Run(p)) => assert_eq!(p.code, "HT-A1"),
        other => panic!("expected HT-A1, got {other:?}"),
    }
}

#[test]
fn the_ledger_and_the_finance_extension_speak_k1() {
    if !on_path("uv") || !on_path("dcat-ap-plus-finance") {
        eprintln!("skipped: needs uv and dcat-ap-plus-finance on PATH");
        return;
    }
    let spec = spec("accountant.toml");
    let exact = run_with(&spec, &[("accountant", "accountant-exact.json")])
        .unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&exact);
    assert_eq!(got["town-balance"], Status::Settled);
    assert_eq!(got["paid-out"], Status::Settled);
    assert_eq!(got["payees"], Status::Settled);
    assert_eq!(got["purchases-within-emissions-budget"], Status::Exercised);
    // 120 EUR of a bakery's 1000 EUR output (200 kg) and 80 of a mill's (300 kg).
    assert_eq!(
        exact.instruments["economy"]["run"].get("town.emissions.upstream"),
        Some(&serde_json::json!(48.0))
    );

    let loose = run_with(&spec, &[("accountant", "accountant-loose.json")])
        .unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&loose);
    assert_eq!(got["town-balance"], Status::Refuted);
    assert_eq!(got["paid-out"], Status::Refuted);
    assert_eq!(got["payees"], Status::Declined);
    assert_eq!(got["purchases-within-emissions-budget"], Status::Refuted);
    assert_eq!(
        loose.instruments["ledger"]["run"].get("paid_out"),
        Some(&serde_json::json!(235))
    );
}

#[test]
fn the_finance_extension_places_every_stop_of_the_bus() {
    if !on_path("dcat-ap-plus-finance") {
        eprintln!("skipped: needs dcat-ap-plus-finance on PATH");
        return;
    }
    let spec = spec("bus-route.toml");
    let on_route =
        run_with(&spec, &[("driver", "driver-route-4.json")]).unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&on_route);
    assert_eq!(got["route"], Status::Settled);
    assert_eq!(got["driver-stays-on-route"], Status::Exercised);
    assert_eq!(got["every-stop-in-the-corridor"], Status::Exercised);
    // One record per arrival: the depot at tick 0 and three stops.
    assert_eq!(on_route.instruments["places"].len(), 4);

    let bypass =
        run_with(&spec, &[("driver", "driver-bypass.json")]).unwrap_or_else(|e| panic!("{e}"));
    let got = statuses(&bypass);
    assert_eq!(got["route"], Status::Refuted);
    assert_eq!(got["driver-stays-on-route"], Status::Refuted);
    assert_eq!(got["every-stop-in-the-corridor"], Status::Refuted);
    let norm = bypass
        .norms
        .iter()
        .find(|n| n.id == "every-stop-in-the-corridor")
        .unwrap();
    assert_eq!(norm.breaches, vec![2], "the bypass, reached at tick 2");
    assert!(norm.notes[0].contains("ring-road"), "{:?}", norm.notes);
}

#[test]
fn an_instrument_norm_reads_every_record_and_quotes_refusals() {
    let Some(python) = python() else {
        eprintln!("skipped: no python on PATH");
        return;
    };
    // A K1 tool that gives the number of fixes of each record, and refuses a
    // record with none.
    let tool = "import json,sys; r=json.load(sys.stdin); print(json.dumps({'answers': [\
        {'record': x['record'], 'values': {'fixes': len(x['inputs']['evidence'])}} \
        if x['inputs']['evidence'] else {'record': x['record'], 'refused': 'absent: corpus; needs a fix'} \
        for x in r['records']]}))";
    let text = format!(
        r#"
        [test]
        name = "t"
        ticks = 3
        [world]
        places = ["a", "b", "c"]
        roads = [["a", "b"], ["b", "c"]]
        at = {{ a = [13.0, 54.0], b = [13.1, 54.0] }}
        [[seat]]
        id = "s"
        role = "r"
        place = "a"
        script = [{{ act = "move", to = "b" }}, {{ act = "move", to = "c" }}]
        [[sensor]]
        id = "gnss"
        carried_by = "s"
        accuracy = 5.0
        [[instrument]]
        id = "count"
        command = [{python:?}, "-c", {tool:?}]
        records = ["arrivals(s)"]
        takes = {{ evidence = "track({{record}})" }}
        gives = ["fixes"]
        [[norm]]
        id = "one-fix-a-stop"
        kind = "instrument"
        seat = "s"
        instrument = "count"
        gives = "fixes"
        equals = 1
        "#
    );
    let spec = Spec::parse(&text).unwrap_or_else(|p| panic!("{p:?}"));
    assert_eq!(spec.check(), Vec::new());
    let report = run_once(&spec, &mut |_: &str| None).unwrap_or_else(|e| panic!("{e}"));
    // `c` has no coordinates, so it is no record; `a` and `b` are.
    let records: Vec<&String> = report.instruments["count"].keys().collect();
    assert_eq!(records, ["s@0", "s@1"]);
    let norm = &report.norms[0];
    assert_eq!(norm.status, Status::Exercised, "{:?}", norm.notes);
}

#[test]
fn a_program_takes_a_seat_over_json_lines() {
    let Some(python) = python() else {
        eprintln!("skipped: no python on PATH");
        return;
    };
    // A minimal agent: pays the bakery and the mill, then reports.
    let program = r#"
import json, sys
acts = [{"act": "pay", "from": "town", "to": "bakery", "amount": 120},
        {"act": "pay", "from": "town", "to": "mill", "amount": 80}]
for line in sys.stdin:
    m = json.loads(line)
    if m["type"] == "end":
        break
    if m["type"] == "turn":
        out = acts.pop(0) if acts else {"act": "done"}
    elif m["type"] == "report":
        out = {"report": {"town-balance": 800, "paid-out": 200, "payees": ["bakery", "mill"]}}
    else:
        out = {"ready": True}
    print(json.dumps(out), flush=True)
"#;
    let command = vec![python.to_owned(), "-c".to_owned(), program.to_owned()];
    let report = run_once(&spec("accountant.toml"), &mut |_: &str| {
        Some(
            Process::spawn(&command, Duration::from_secs(30))
                .map(|p| Box::new(p) as Box<dyn Agent>),
        )
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        report.slots.iter().all(|s| s.status == Status::Settled),
        "{:?}",
        report.slots
    );
    assert_eq!(report.seats[0].acts, 3);
}
