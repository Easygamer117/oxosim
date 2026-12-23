mod check;
mod create;
mod run;

use std::process::ExitCode;

use anyhow::Result;

use crate::cli::{Cli, Command};
use crate::target::Target;

pub fn execute(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::New { path } => create::new(&path),
        Command::Init { path } => create::init(&path),
        Command::Check(args) => check::check(&Target::find(args.path.as_deref())?),
        Command::Run(args) => return run::run(&args),
    }
    .map(|()| ExitCode::SUCCESS)
}
