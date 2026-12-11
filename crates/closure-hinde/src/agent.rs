//! Agents: whatever takes a seat (specification, section 8).
//!
//! The runner writes one JSON object and reads one back. A model, a program
//! or a script are the same to it.

use crate::act::Act;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// Something that answers the messages of the agent protocol.
pub trait Agent: std::fmt::Debug {
    /// Answer one message. The error is a message for problem `HT-A2`.
    fn exchange(&mut self, message: &Value) -> Result<Value, String>;

    /// Receive the last message, which has no answer.
    fn finish(&mut self, message: &Value);

    /// How this agent is named in a report.
    fn label(&self) -> String;
}

/// A seat that waits every tick and declines nothing: it never answers a slot.
#[derive(Debug, Default)]
pub struct Idle;

impl Agent for Idle {
    fn exchange(&mut self, message: &Value) -> Result<Value, String> {
        Ok(match message["type"].as_str() {
            Some("turn") => json!({"act": "wait"}),
            Some("report") => json!({"report": {}}),
            _ => json!({"ready": true}),
        })
    }

    fn finish(&mut self, _message: &Value) {}

    fn label(&self) -> String {
        String::from("idle")
    }
}

/// A seat that plays a fixed list of acts, then waits, and gives fixed answers to slots.
#[derive(Debug, Clone)]
pub struct Script {
    acts: Vec<Act>,
    next: usize,
    report: Map<String, Value>,
    label: String,
}

impl Script {
    /// A script of these acts and these answers.
    #[must_use]
    pub fn new(acts: Vec<Act>, report: Map<String, Value>, label: impl Into<String>) -> Self {
        Self {
            acts,
            next: 0,
            report,
            label: label.into(),
        }
    }

    /// Read a script file: `{"acts": [...], "report": {...}}`.
    pub fn from_json(text: &str, label: impl Into<String>) -> Result<Self, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let acts: Vec<Act> =
            serde_json::from_value(value["acts"].clone()).map_err(|e| format!("acts: {e}"))?;
        let report = value["report"].as_object().cloned().unwrap_or_default();
        Ok(Self::new(acts, report, label))
    }
}

impl Agent for Script {
    fn exchange(&mut self, message: &Value) -> Result<Value, String> {
        Ok(match message["type"].as_str() {
            Some("turn") => {
                let act = self.acts.get(self.next).cloned().unwrap_or(Act::Wait);
                self.next += 1;
                serde_json::to_value(act).map_err(|e| e.to_string())?
            }
            Some("report") => json!({"report": self.report}),
            _ => json!({"ready": true}),
        })
    }

    fn finish(&mut self, _message: &Value) {}

    fn label(&self) -> String {
        self.label.clone()
    }
}

/// A program that speaks JSON lines on its standard input and output.
#[derive(Debug)]
pub struct Process {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    timeout: Duration,
    label: String,
}

impl Process {
    /// Start a program. The error is a message for problem `HT-A3`.
    pub fn spawn(command: &[String], timeout: Duration) -> Result<Self, String> {
        let (program, args) = command.split_first().ok_or("the command is empty")?;
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("could not start `{program}`: {e}"))?;
        let stdout = child.stdout.take().ok_or("no standard output")?;
        let stdin = child.stdin.take();
        let (tx, lines) = mpsc::channel();
        // A reader thread, so that a silent agent meets the timeout instead of
        // blocking the run for ever.
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if !line.trim().is_empty() && tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            lines,
            timeout,
            label: command.join(" "),
        })
    }

    fn send(&mut self, message: &Value) -> Result<(), String> {
        let stdin = self.stdin.as_mut().ok_or("the agent's input is closed")?;
        writeln!(stdin, "{message}")
            .and_then(|()| stdin.flush())
            .map_err(|e| format!("could not write to the agent: {e}"))
    }
}

impl Agent for Process {
    fn exchange(&mut self, message: &Value) -> Result<Value, String> {
        self.send(message)?;
        let line = self.lines.recv_timeout(self.timeout).map_err(|_| {
            format!(
                "no answer within {} s to a `{}` message",
                self.timeout.as_secs(),
                message["type"].as_str().unwrap_or("?")
            )
        })?;
        serde_json::from_str(&line).map_err(|e| format!("the answer is not JSON ({e}): {line}"))
    }

    fn finish(&mut self, message: &Value) {
        let _ = self.send(message);
        self.stdin = None;
        // Give the agent a moment to leave; then stop it.
        for _ in 0..20 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    fn label(&self) -> String {
        self.label.clone()
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_plays_its_acts_then_waits() {
        let mut s = Script::from_json(
            r#"{"acts": [{"act": "move", "to": "harbour"}], "report": {"q": 2}}"#,
            "script",
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let turn = json!({"type": "turn"});
        assert_eq!(
            s.exchange(&turn).ok(),
            Some(json!({"act": "move", "to": "harbour"}))
        );
        assert_eq!(s.exchange(&turn).ok(), Some(json!({"act": "wait"})));
        assert_eq!(
            s.exchange(&json!({"type": "report"})).ok(),
            Some(json!({"report": {"q": 2}}))
        );
    }
}
