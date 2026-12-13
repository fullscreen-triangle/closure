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
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What an instrument gave for one record.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Given {
    /// Its values, by name.
    Values(BTreeMap<String, Value>),
    /// It refused the record, with its sentence.
    Refused(String),
    /// The record lacked an input, so it was not asked about (K1).
    NotAsked,
}

impl Given {
    /// The value `g`, if the record was answered with one.
    #[must_use]
    pub fn get(&self, g: &str) -> Option<&Value> {
        match self {
            Self::Values(v) => v.get(g),
            _ => None,
        }
    }

    /// The label of a refusal: the word before its first colon.
    #[must_use]
    pub fn refusal_label(&self) -> Option<&str> {
        match self {
            Self::Refused(s) => Some(s.split(':').next().unwrap_or(s).trim()),
            _ => None,
        }
    }
}

/// What an instrument gave, by record.
pub type Gave = BTreeMap<String, Given>;

/// The records an instrument is asked about in this world.
#[must_use]
pub fn records(inst: &InstrumentSpec, world: &World<'_>) -> Vec<String> {
    inst.arrivals_of().map_or_else(
        || inst.fixed_records(),
        |seat| {
            world
                .arrivals(seat)
                .iter()
                .map(|(tick, _)| format!("{seat}@{tick}"))
                .collect()
        },
    )
}

/// The K1 request for the records that have every input.
#[must_use]
pub fn request(
    inst: &InstrumentSpec,
    files: &[(String, String)],
    records: &[(String, Map<String, Value>)],
) -> Value {
    json!({
        "tool": inst.tool.as_deref().unwrap_or(&inst.id),
        "takes": inst.takes.keys().collect::<Vec<_>>(),
        "gives": inst.gives,
        "files": files
            .iter()
            .map(|(path, sha256)| json!({"path": path, "sha256": sha256}))
            .collect::<Vec<_>>(),
        "records": records
            .iter()
            .map(|(record, inputs)| json!({"record": record, "inputs": inputs}))
            .collect::<Vec<_>>(),
    })
}

/// Read a K1 answer for the records asked about.
pub fn answer(inst: &InstrumentSpec, text: &str, asked: &[String]) -> Result<Gave, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("the answer is not JSON: {e}"))?;
    let answers = value["answers"]
        .as_array()
        .ok_or("the answer has no `answers` list")?;
    let mut gave = Gave::new();
    for record in asked {
        let a = answers
            .iter()
            .find(|a| a["record"] == record.as_str())
            .ok_or_else(|| format!("the answer has nothing for the record `{record}`"))?;
        let given = if let Some(reason) = a.get("refused") {
            Given::Refused(
                reason
                    .as_str()
                    .map_or_else(|| reason.to_string(), str::to_owned),
            )
        } else {
            let values = a["values"].as_object().ok_or_else(|| {
                format!("the answer for `{record}` has neither `values` nor `refused`")
            })?;
            Given::Values(
                inst.gives
                    .iter()
                    .filter_map(|g| values.get(g).map(|v| (g.clone(), v.clone())))
                    .collect(),
            )
        };
        gave.insert(record.clone(), given);
    }
    Ok(gave)
}

fn sha256(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let mut hex = String::with_capacity(64);
    for b in Sha256::digest(&bytes) {
        let _ = write!(hex, "{b:02x}");
    }
    Ok(hex)
}

/// Run one instrument over a finished world.
pub fn run(inst: &InstrumentSpec, world: &World<'_>, base: Option<&Path>) -> Result<Gave, Problem> {
    let fail =
        |message: String| Problem::new("HT-I1", format!("instrument `{}`", inst.id), message);
    let dir = base.filter(|d| !d.as_os_str().is_empty());
    let none = BTreeMap::new();
    let mut gave = Gave::new();
    let mut asked: Vec<(String, Map<String, Value>)> = Vec::new();
    'records: for record in records(inst, world) {
        let mut inputs = Map::new();
        for (name, text) in &inst.takes {
            let read = Read::parse(&text.replace("{record}", &record)).map_err(&fail)?;
            match world.value(&read, &none) {
                Some(v) => {
                    inputs.insert(name.clone(), v);
                }
                // K1: a record that lacks an input is not asked about.
                None => {
                    gave.insert(record, Given::NotAsked);
                    continue 'records;
                }
            }
        }
        asked.push((record, inputs));
    }
    if asked.is_empty() {
        return Ok(gave);
    }
    let mut files = Vec::new();
    for f in &inst.files {
        let path = dir.map_or_else(|| Path::new(f).to_path_buf(), |d| d.join(f));
        let digest = sha256(&path).map_err(|e| fail(format!("could not read `{f}`: {e}")))?;
        files.push((f.clone(), digest));
    }
    let (program, args) = inst
        .command
        .split_first()
        .ok_or_else(|| fail("the command is empty".into()))?;
    let mut command = Command::new(program);
    if let Some(d) = dir {
        command.current_dir(d);
    }
    let mut child = command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| fail(format!("could not start `{program}`: {e}")))?;
    let body = request(inst, &files, &asked).to_string();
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
    let names: Vec<String> = asked.into_iter().map(|(r, _)| r).collect();
    gave.extend(answer(inst, &String::from_utf8_lossy(&output.stdout), &names).map_err(fail)?);
    Ok(gave)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inst() -> InstrumentSpec {
        InstrumentSpec {
            id: "fin".into(),
            command: vec!["x".into()],
            tool: Some("statements".into()),
            takes: BTreeMap::from([("flows".into(), "flows()".into())]),
            gives: vec!["total".into()],
            files: Vec::new(),
            records: None,
        }
    }

    #[test]
    fn requests_and_answers_follow_k1() {
        let req = request(
            &inst(),
            &[("regions.csv".into(), "ab".into())],
            &[("run".into(), Map::from_iter([("flows".into(), json!([]))]))],
        );
        assert_eq!(req["tool"], "statements");
        assert_eq!(req["records"][0]["record"], "run");
        assert_eq!(req["takes"], json!(["flows"]));
        assert_eq!(req["files"][0]["sha256"], "ab");
        let run = vec![String::from("run")];
        let got = answer(
            &inst(),
            r#"{"answers":[{"record":"run","values":{"total":46.6,"other":1}}]}"#,
            &run,
        );
        assert_eq!(
            got.map(|g| g["run"].clone()),
            Ok(Given::Values(BTreeMap::from([(
                "total".into(),
                json!(46.6)
            )])))
        );
        let refused = answer(
            &inst(),
            r#"{"answers":[{"record":"run","refused":"absent: corpus; needs flows"}]}"#,
            &run,
        )
        .unwrap();
        assert_eq!(refused["run"].refusal_label(), Some("absent"));
        assert!(answer(&inst(), "{}", &run).is_err());
    }
}
