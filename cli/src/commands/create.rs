use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use oxosim_project::Project;

use crate::shell;
use crate::target::install_library;

pub fn new(path: &Path) -> Result<()> {
    finish("Created", &oxosim_project::create(&absolute(path)?)?)
}

pub fn init(path: &Path) -> Result<()> {
    finish(
        "Initialized",
        &oxosim_project::initialize(&absolute(path)?)?,
    )
}

/// The name of a project comes from its directory, so `.` has to be resolved.
fn absolute(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).with_context(|| format!("failed to resolve `{}`", path.display()))
}

fn finish(verb: &str, project: &Project) -> Result<()> {
    install_library(project)?;
    shell::status(verb, format_args!("project `{}`", project.name));
    Ok(())
}
