mod cli;
mod commands;
mod shell;
mod target;
mod tui;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match commands::execute(cli::Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            shell::error(&error);
            ExitCode::FAILURE
        }
    }
}
