//! Problems with stable codes (specification, section 10).

use serde::Serialize;
use std::fmt;

/// One problem: a stable code, where it is, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// The stable code, such as `HT-S3`.
    pub code: &'static str,
    /// Where in the test file, such as `slot[2].truth`.
    pub at: String,
    /// What is wrong, in one sentence.
    pub message: String,
}

impl Problem {
    /// A problem with this code, place and message.
    #[must_use]
    pub fn new(code: &'static str, at: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            at: at.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.code, self.at, self.message)
    }
}

/// A run could not go on: an agent or an instrument failed.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    /// The test file has problems; nothing was run.
    #[error("the test file has {} problem(s)", .0.len())]
    Spec(Vec<Problem>),
    /// An agent or an instrument failed during the run.
    #[error("{0}")]
    Run(Problem),
}
