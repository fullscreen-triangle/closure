//! # closure-experiments
//!
//! An experimental module for quantifying finite weighted contact graphs
//! against concrete real-world access scenarios, on top of
//! `closure-kernel`'s `MediumGraph`/`Separation` apparatus.
//!
//! A [`scenario::ScenarioBuilder`] declares named positions and weighted
//! contacts; [`scenario::ScenarioBuilder::report`] runs every position
//! through `MediumGraph::separation` (max-flow, strongly polynomial) and
//! returns a [`scenario::ScenarioReport`] ready to serialise.
//!
//! Concrete scenario sets live in their own modules, one per subject (see
//! [`hydrofoil`]). Add a new subject by adding a new module with the same
//! shape: a handful of `pub fn` scenario builders plus an `all()` that
//! collects them, so the CLI and any future caller can run the whole set
//! without change.

pub mod hydrofoil;
pub mod scenario;

pub use scenario::{PositionReport, ScenarioBuilder, ScenarioReport};
