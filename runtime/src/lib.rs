//! Runs Oxocard programs with an installed Python.

pub mod library;
mod program;
mod python;

pub use program::{Output, Program, RunningProgram, run_headless, start};
pub use python::Python;
