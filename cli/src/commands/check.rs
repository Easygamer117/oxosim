use std::time::Instant;

use anyhow::{Result, bail};
use oxosim_check::Input;

use crate::shell;
use crate::target::Target;

pub fn check(target: &Target) -> Result<()> {
    shell::status(
        "Checking",
        format_args!("{} {}", target.name, target.details),
    );
    let start = Instant::now();
    let input = Input {
        root: &target.root,
        sources: &target.sources,
        search_paths: &target.search_paths(),
    };
    let report = oxosim_check::check(&input, shell::supports_color())?;
    shell::print(&report.output);

    let warnings = count(report.warnings, "warning");
    if report.errors > 0 {
        let errors = count(report.errors, "previous error");
        let warnings = match report.warnings {
            0 => String::new(),
            _ => format!("; {warnings} emitted"),
        };
        bail!(
            "could not check `{}` due to {errors}{warnings}",
            target.name
        );
    }
    let warnings = match report.warnings {
        0 => String::new(),
        _ => format!(" with {warnings}"),
    };
    let seconds = start.elapsed().as_secs_f64();
    shell::status(
        "Finished",
        format_args!("checking in {seconds:.2}s{warnings}"),
    );
    Ok(())
}

fn count(n: usize, noun: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural}")
}
