//! Checks programs with an installed type checker, which decides on the rules.

use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use oxosim_project::TypeCheck;

#[derive(Debug, Clone, Copy)]
enum Tool {
    Pyrefly,
    Ty,
    Pyright,
    Mypy,
}

#[derive(Debug, Clone)]
pub struct Checker {
    tool: Tool,
    path: PathBuf,
    in_environment: bool,
}

#[derive(Debug, Clone)]
pub struct Input<'a> {
    pub python: &'a Path,
    /// The configuration of the type checker is looked up from here.
    pub root: &'a Path,
    pub sources: &'a [PathBuf],
    /// Directories to import from, the first one takes precedence.
    pub search_paths: &'a [&'a Path],
}

impl Tool {
    /// In the order in which they are looked for.
    const ALL: &[Self] = &[Self::Pyrefly, Self::Ty, Self::Pyright, Self::Mypy];

    fn name(self) -> &'static str {
        match self {
            Self::Pyrefly => "pyrefly",
            Self::Ty => "ty",
            Self::Pyright => "pyright",
            Self::Mypy => "mypy",
        }
    }
}

impl Checker {
    /// Finds an installed type checker, first in the `scripts` of a virtual
    /// environment. `TypeCheck::Off` only applies to checks before a run.
    pub fn find(setting: TypeCheck, scripts: Option<&Path>) -> Option<Self> {
        let tools = match setting {
            TypeCheck::Auto | TypeCheck::Off => Tool::ALL,
            TypeCheck::Pyrefly => &[Tool::Pyrefly],
            TypeCheck::Ty => &[Tool::Ty],
            TypeCheck::Pyright => &[Tool::Pyright],
            TypeCheck::Mypy => &[Tool::Mypy],
        };
        tools.iter().find_map(|&tool| {
            let in_scripts =
                scripts.and_then(|dir| which::which_in(tool.name(), Some(dir), dir).ok());
            let path = in_scripts.or_else(|| which::which(tool.name()).ok())?;
            Some(Self {
                tool,
                path,
                in_environment: scripts.is_some(),
            })
        })
    }

    pub fn name(&self) -> &'static str {
        self.tool.name()
    }

    /// Returns whether the program passed. The type checker prints to stderr.
    pub fn check(&self, input: &Input) -> Result<bool> {
        let status = self
            .command(input)?
            .current_dir(input.root)
            .stdout(io::stderr())
            .status()
            .with_context(|| format!("failed to start `{}`", self.path.display()))?;
        Ok(status.success())
    }

    fn command(&self, input: &Input) -> Result<Command> {
        let mut command = Command::new(&self.path);
        match self.tool {
            Tool::Pyrefly => {
                command.args(["check", "--python-interpreter-path"]);
                command.arg(input.python);
                for path in input.search_paths {
                    command.arg("--search-path").arg(path);
                }
            }
            Tool::Ty => {
                command.arg("check");
                // A system-wide Python is not always accepted, but found by default.
                if self.in_environment {
                    command.arg("--python").arg(input.python);
                }
                for path in input.search_paths {
                    command.arg("--extra-search-path").arg(path);
                }
            }
            Tool::Pyright => {
                command.arg("--pythonpath").arg(input.python);
                command.env("PYTHONPATH", extended("PYTHONPATH", input.search_paths)?);
            }
            Tool::Mypy => {
                command.arg("--python-executable").arg(input.python);
                command.env("MYPYPATH", extended("MYPYPATH", input.search_paths)?);
            }
        }
        command.args(input.sources);
        Ok(command)
    }
}

/// Puts `paths` in front of the ones that are already in `variable`.
fn extended(variable: &str, paths: &[&Path]) -> Result<OsString> {
    let current = env::var_os(variable).unwrap_or_default();
    let current = env::split_paths(&current).filter(|path| path.as_os_str() != OsStr::new(""));
    let paths = paths.iter().map(|path| path.to_path_buf());
    env::join_paths(paths.chain(current)).context("unsupported character in a path")
}
