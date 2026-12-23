//! Messages in the style of Cargo. They go to stderr, stdout is for programs.

use std::fmt::Display;

use anstyle::{AnsiColor, Style};

pub const HEADER: Style = AnsiColor::BrightGreen.on_default().bold();
pub const LITERAL: Style = AnsiColor::BrightCyan.on_default().bold();
pub const PLACEHOLDER: Style = AnsiColor::Cyan.on_default();
const WARNING: Style = AnsiColor::BrightYellow.on_default().bold();
const ERROR: Style = AnsiColor::BrightRed.on_default().bold();

pub fn status(verb: &str, message: impl Display) {
    anstream::eprintln!("{HEADER}{verb:>12}{HEADER:#} {message}");
}

pub fn warning(message: impl Display) {
    anstream::eprintln!("{WARNING}warning{WARNING:#}: {message}");
}

pub fn error(error: &anyhow::Error) {
    anstream::eprintln!("{ERROR}error{ERROR:#}: {error}");
    let causes: Vec<_> = error.chain().skip(1).collect();
    if !causes.is_empty() {
        anstream::eprintln!("\nCaused by:");
        for cause in causes {
            anstream::eprintln!("  {cause}");
        }
    }
}
