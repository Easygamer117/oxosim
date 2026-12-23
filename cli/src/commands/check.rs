use std::time::Instant;

use anyhow::{Result, bail};
use oxosim_check::{Checker, Input};
use oxosim_project::TypeCheck;

use crate::shell;
use crate::target::Target;

pub fn check(target: &Target) -> Result<()> {
    match find(target) {
        Some(checker) => check_with(&checker, target),
        None => match target.type_check {
            TypeCheck::Auto | TypeCheck::Off => {
                bail!("could not find a type checker, install for example `pyrefly`")
            }
            _ => bail!("the configured type checker is not installed"),
        },
    }
}

/// Unlike an explicit check, this one is skipped without a type checker.
pub fn check_before_run(target: &Target) -> Result<()> {
    if target.type_check == TypeCheck::Off {
        return Ok(());
    }
    if let Some(checker) = find(target) {
        return check_with(&checker, target);
    }
    if target.type_check != TypeCheck::Auto {
        shell::warning("the configured type checker is not installed, skipping the check");
    }
    Ok(())
}

fn find(target: &Target) -> Option<Checker> {
    Checker::find(target.type_check, target.python.scripts.as_deref())
}

fn check_with(checker: &Checker, target: &Target) -> Result<()> {
    let tool = checker.name();
    shell::status(
        "Checking",
        format_args!("{} {} with {tool}", target.name, target.details),
    );
    let start = Instant::now();
    let passed = checker.check(&Input {
        python: &target.python.executable,
        root: &target.root,
        sources: &target.sources,
        search_paths: &target.search_paths(),
    })?;
    if !passed {
        bail!("`{}` did not pass the check with {tool}", target.name);
    }
    let seconds = start.elapsed().as_secs_f64();
    shell::status("Finished", format_args!("checking in {seconds:.2}s"));
    Ok(())
}
