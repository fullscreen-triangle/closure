//! # closure-experiments
//!
//! An experimental module for quantifying finite weighted contact graphs
//! against concrete real-world scenarios, on top of `closure-kernel`'s
//! graph and separation apparatus. Two distinct questions, two builders:
//!
//! * **Reaching a contact** — [`scenario::ScenarioBuilder`] declares named
//!   positions and weighted contacts around a distinguished medium ⊥, and
//!   [`scenario::ScenarioBuilder::report`] runs every position through
//!   `MediumGraph::separation` (σ, max-flow, strongly polynomial) to give
//!   the cost of the venture reaching that position at all.
//! * **Being a qualifying person** — [`persona::PersonaBuilder`] declares
//!   the traits that jointly constitute a person eligible to occupy one of
//!   those positions (no medium: there is no "outside" here, only the
//!   bundle's own internal seams), and
//!   [`persona::PersonaBuilder::report`] computes χ, the graph's global
//!   separation cost — the same quantity `closure_kernel::Agent::chi`
//!   caches for a runtime agent.
//!
//! Concrete scenario/persona sets live in their own modules, one per
//! subject (see [`hydrofoil`], [`hydrofoil_personas`]). Add a new subject
//! by adding a new module with the same shape: a handful of `pub fn`
//! builders plus an `all()` that collects them, so the CLI and any future
//! caller can run the whole set without change.

pub mod hydrofoil;
pub mod hydrofoil_personas;
pub mod persona;
pub mod scenario;

pub use persona::{PersonaBuilder, PersonaReport};
pub use scenario::{PositionReport, ScenarioBuilder, ScenarioReport};
