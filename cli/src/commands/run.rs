use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Result, bail};
use oxosim_core::Device;
use oxosim_runtime::{Outcome, Program};

use crate::cli::RunArgs;
use crate::target::Target;
use crate::{commands::check, shell, tui};

pub fn run(args: &RunArgs) -> Result<ExitCode> {
    let target = Target::find(args.target.path.as_deref())?;
    if !args.no_check {
        check::check(&target)?;
    }
    shell::status(
        "Running",
        format_args!("`{}`", target.short_main().display()),
    );

    let program = Program {
        main: target.main.clone(),
        search_paths: target.search_paths().map(Into::into).into(),
    };
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let outcome = if args.headless || !interactive {
        Some(run_headless(program)?)
    } else {
        tui::run(program, &target.name)?
    };
    match outcome {
        None => Ok(ExitCode::SUCCESS),
        Some(Outcome::Exited(code)) => Ok(ExitCode::from(u8::try_from(code).unwrap_or(1))),
        Some(Outcome::Failed(traceback)) => {
            shell::print(&traceback);
            bail!("`{}` failed", target.name)
        }
    }
}

fn run_headless(program: Program) -> Result<Outcome> {
    let output = Arc::new(|text: &str| {
        let mut stdout = io::stdout().lock();
        // Nobody is listening anymore if this fails, for example after `| head`.
        if stdout
            .write_all(text.as_bytes())
            .and_then(|()| stdout.flush())
            .is_err()
        {
            std::process::exit(1);
        }
    });
    Ok(oxosim_runtime::start(program, Arc::new(Device::new()), output)?.join())
}
