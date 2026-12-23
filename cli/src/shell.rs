//! Messages in the style of Cargo. They go to stderr, stdout is for programs.

use std::fmt::Display;
use std::io::IsTerminal;

use anstyle::{AnsiColor, Style};

pub const HEADER: Style = AnsiColor::BrightGreen.on_default().bold();
pub const LITERAL: Style = AnsiColor::BrightCyan.on_default().bold();
pub const PLACEHOLDER: Style = AnsiColor::Cyan.on_default();
const ERROR: Style = AnsiColor::BrightRed.on_default().bold();

pub fn status(verb: &str, message: impl Display) {
    anstream::eprintln!("{HEADER}{verb:>12}{HEADER:#} {message}");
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

pub fn print(text: &str) {
    anstream::eprint!("{text}");
}

pub fn supports_color() -> bool {
    std::io::stderr().is_terminal()
        && anstream::AutoStream::choice(&std::io::stderr()) != anstream::ColorChoice::Never
}
