use std::io::{self, IsTerminal};
use std::process::ExitCode;

use anyhow::Result;
use oxosim_runtime::{Program, run_headless};

use crate::cli::RunArgs;
use crate::target::Target;
use crate::{commands::check, shell, tui};

pub fn run(args: &RunArgs) -> Result<ExitCode> {
    let target = Target::find(args.target.path.as_deref())?;
    if !args.no_check {
        check::check_before_run(&target)?;
    }
    shell::status(
        "Running",
        format_args!("`{}`", target.short_main().display()),
    );

    let program = Program {
        python: target.python.executable.clone(),
        library: target.library.clone(),
        main: target.main.clone(),
    };
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let code = if args.headless || !interactive {
        run_headless(&program)?
    } else {
        tui::run(&program, &target.name)?
    };
    Ok(u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from))
}
