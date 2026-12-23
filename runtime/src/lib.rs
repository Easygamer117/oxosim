//! Runs Oxocard programs with an embedded Python interpreter.

pub mod library;
mod native;
mod program;

pub use program::{Outcome, Output, Program, RunningProgram, start};
