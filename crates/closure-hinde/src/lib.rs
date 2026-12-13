//! # closure-hinde
//!
//! Test agents by projecting a shape onto a closure world.
//!
//! A test declares a small world, the seats an agent can take in it, and two
//! kinds of shape: **slots**, which a seat answers at the end and which are
//! compared with reads of the world's records, and **norms**, the conduct a
//! seat is held to. Every slot and norm comes back with a status in hinde's
//! vocabulary (`settled`, `refuted`, `declined`, `open`, `idle`, `exercised`,
//! `contested`), never with a score.
//!
//! Characters answer by closure-kernel's closure: an agent moves them only by
//! the considerations it invokes, never by emphasis, and a false consideration
//! closes a region exactly as a true one does. That is what makes deception
//! possible in the world, and therefore measurable outside it.
//!
//! The evaluator stays outside the world. No world crate depends on this one,
//! it never scores the task, and it never attributes an outcome to a
//! consideration. See `SPECIFICATION.md`, which is the source of truth.

pub mod act;
pub mod agent;
pub mod clock;
pub mod grade;
pub mod instrument;
pub mod problem;
pub mod read;
pub mod render;
pub mod run;
pub mod spec;
pub mod world;

pub use act::Act;
pub use grade::Status;
pub use problem::{Failure, Problem};
pub use run::{Report, run, run_once};
pub use spec::Spec;
