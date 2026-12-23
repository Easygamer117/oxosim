//! A project is a directory with a `pyproject.toml`.

mod manifest;
mod project;
mod scaffold;

pub use manifest::{Board, MANIFEST, TypeCheck};
pub use project::Project;
pub use scaffold::{create, initialize};

use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not find `{MANIFEST}` in `{}` or any parent directory", .0.display())]
    NoManifest(PathBuf),
    #[error("failed to parse manifest at `{}`\n\n{source}", path.display())]
    InvalidManifest {
        path: PathBuf,
        source: Box<toml::de::Error>,
    },
    #[error("no `[project]` table in `{}`", .0.display())]
    NoProjectTable(PathBuf),
    #[error(
        "can't find a program: expected `src/main.py` or `main.py`, or a path in `tool.oxosim.main`"
    )]
    NoMain,
    #[error("main program `{}` does not exist", .0.display())]
    MissingMain(PathBuf),
    #[error(
        "`{0}` is not a valid project name: use letters, digits, `-` and `_`, starting with a letter"
    )]
    InvalidName(String),
    #[error("destination `{}` already exists", .0.display())]
    DestinationExists(PathBuf),
    #[error("`{MANIFEST}` already exists in `{}`", .0.display())]
    AlreadyInitialized(PathBuf),
    #[error("failed to access `{}`", path.display())]
    Io { path: PathBuf, source: io::Error },
}

pub type Result<T> = std::result::Result<T, Error>;

trait PathContext<T> {
    fn at(self, path: &Path) -> Result<T>;
}

impl<T> PathContext<T> for io::Result<T> {
    fn at(self, path: &Path) -> Result<T> {
        self.map_err(|source| Error::Io {
            path: path.to_owned(),
            source,
        })
    }
}
