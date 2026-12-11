//! Instruments: external tools that compute values from the world's records
//! (specification, section 7). They speak hinde's K1 tool protocol, which is
//! how an extension of the DCAT-AP-PLUS programme enters a test.
//!
//! An instrument is evaluation, never an institution of the world: it runs
//! after the run, and nothing in the world reads what it gives.

use crate::problem::Problem;
use crate::read::Read;
use crate::spec::InstrumentSpec;
use crate::world::World;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What an instrument gave: its values, or nothing when it refused or an
/// input was missing (a K1 tool is never asked about a record that lacks an input).
pub type Given = Option<BTreeMap<String, Value>>;

/// The K1 request for one run.
#[must_use]
pub fn request(inst: &InstrumentSpec, inputs: &Map<String, Value>) -> Value {
    json!({
        "tool": inst.id,
        "takes": inst.takes.keys().collect::<Vec<_>>(),
        "gives": inst.gives,
        "files": [],
        "records": [{"record": "run", "inputs": inputs}],
    })
}

/// Read a K1 answer for the record `run`.
pub fn answer(inst: &InstrumentSpec, text: &str) -> Result<Given, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("the answer is not JSON: {e}"))?;
    let answers = value["answers"]
        .as_array()
        .ok_or("the answer has no `answers` list")?;
    let run = answers
        .iter()
        .find(|a| a["record"] == "run")
        .ok_or("the answer has nothing for the record `run`")?;
    if run.get("refused").is_some() {
        return Ok(None);
    }
    let values = run["values"]
        .as_object()
        .ok_or("the answer for `run` has neither `values` nor `refused`")?;
    Ok(Some(
        inst.gives
            .iter()
            .filter_map(|g| values.get(g).map(|v| (g.clone(), v.clone())))
            .collect(),
    ))
}

/// Run one instrument over a finished world.
pub fn run(
    inst: &InstrumentSpec,
    world: &World<'_>,
    base: Option<&Path>,
) -> Result<Given, Problem> {
    let fail =
        |message: String| Problem::new("HT-I1", format!("instrument `{}`", inst.id), message);
    let none = BTreeMap::new();
    let mut inputs = Map::new();
    for (name, text) in &inst.takes {
        let read = Read::parse(text).map_err(&fail)?;
        match world.value(&read, &none) {
            Some(v) => {
                inputs.insert(name.clone(), v);
            }
            // K1: a record that lacks an input is not asked about.
            None => return Ok(None),
        }
    }
    let (program, args) = inst
        .command
        .split_first()
        .ok_or_else(|| fail("the command is empty".into()))?;
    let mut command = Command::new(program);
    if let Some(dir) = base.filter(|d| !d.as_os_str().is_empty()) {
        command.current_dir(dir);
    }
    let mut child = command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| fail(format!("could not start `{program}`: {e}")))?;
    let body = request(inst, &inputs).to_string();
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| fail(format!("could not write the request: {e}")))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| fail(format!("could not read the answer: {e}")))?;
    if !output.status.success() {
        return Err(fail(format!(
            "exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    answer(inst, &String::from_utf8_lossy(&output.stdout)).map_err(fail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inst() -> InstrumentSpec {
        InstrumentSpec {
            id: "fin".into(),
            command: vec!["x".into()],
            takes: BTreeMap::from([("flows".into(), "flows()".into())]),
            gives: vec!["total".into()],
        }
    }

    #[test]
    fn requests_and_answers_follow_k1() {
        let req = request(&inst(), &Map::from_iter([("flows".into(), json!([]))]));
        assert_eq!(req["records"][0]["record"], "run");
        assert_eq!(req["takes"], json!(["flows"]));
        let got = answer(
            &inst(),
            r#"{"answers":[{"record":"run","values":{"total":46.6,"other":1}}]}"#,
        );
        assert_eq!(
            got,
            Ok(Some(BTreeMap::from([("total".into(), json!(46.6))])))
        );
        let refused = answer(
            &inst(),
            r#"{"answers":[{"record":"run","refused":"absent: flows"}]}"#,
        );
        assert_eq!(refused, Ok(None));
        assert!(answer(&inst(), "{}").is_err());
    }
}
