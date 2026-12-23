use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};

const MINIMUM: (u32, u32) = (3, 9);

#[cfg(windows)]
const SCRIPTS: &str = "Scripts";
#[cfg(not(windows))]
const SCRIPTS: &str = "bin";

/// An installed Python interpreter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Python {
    pub executable: PathBuf,
    /// The scripts of the virtual environment, if it belongs to one.
    pub scripts: Option<PathBuf>,
}

impl Python {
    /// Uses the `configured` command or path, or else the environment in
    /// `root`, the active environment, or the first suitable one in `PATH`.
    pub fn find(root: &Path, configured: Option<&Path>) -> Result<Self> {
        if let Some(command) = configured {
            let Ok(executable) = which::which_in(command, env::var_os("PATH"), root) else {
                bail!(
                    "could not find the configured Python `{}`",
                    command.display()
                );
            };
            return match version(&executable) {
                Some(version) if version >= MINIMUM => Ok(Self::new(executable)),
                Some((major, minor)) => bail!(
                    "`{}` is Python {major}.{minor}, but at least {}.{} is required",
                    command.display(),
                    MINIMUM.0,
                    MINIMUM.1
                ),
                None => bail!("`{}` is not a working Python", command.display()),
            };
        }

        let active = env::var_os("VIRTUAL_ENV").map(PathBuf::from);
        let environments = [Some(root.join(".venv")), active].into_iter().flatten();
        let in_environments = environments
            .filter_map(|dir| which::which_in("python", Some(dir.join(SCRIPTS)), root).ok());
        let in_path = ["python3", "python"]
            .into_iter()
            .filter_map(|name| which::which_all(name).ok())
            .flatten();
        in_environments
            .chain(in_path)
            .find(|python| version(python).is_some_and(|version| version >= MINIMUM))
            .map(Self::new)
            .ok_or_else(|| {
                let (major, minor) = MINIMUM;
                anyhow::anyhow!(
                    "could not find Python {major}.{minor} or newer\n\n\
                     Install it from https://www.python.org, or set `tool.oxosim.python`"
                )
            })
    }

    fn new(executable: PathBuf) -> Self {
        let scripts = executable
            .parent()
            .filter(|scripts| scripts.join("../pyvenv.cfg").is_file())
            .map(Path::to_owned);
        Self {
            executable,
            scripts,
        }
    }
}

/// Runs the interpreter, because `python` can also be a placeholder that only
/// opens a store or an installer.
fn version(python: &Path) -> Option<(u32, u32)> {
    let output = Command::new(python)
        .args(["-c", "import sys; print(*sys.version_info[:2])"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let (major, minor) = text.trim().split_once(' ')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}
