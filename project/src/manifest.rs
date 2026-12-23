use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, PathContext, Result};

pub const MANIFEST: &str = "pyproject.toml";

/// The parts of `pyproject.toml` that matter here. Other tools own the rest.
#[derive(Debug, Deserialize)]
pub(crate) struct Manifest {
    pub project: Option<ProjectTable>,
    #[serde(default)]
    pub tool: ToolTable,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProjectTable {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct ToolTable {
    #[serde(default)]
    pub oxosim: Settings,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    pub main: Option<PathBuf>,
    #[serde(default)]
    pub board: Board,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Board {
    /// The original Oxocard with an 8x8 LED matrix, programmed in Python.
    #[default]
    Oxocard,
}

impl Manifest {
    pub fn read(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).at(path)?;
        toml::from_str(&text).map_err(|source| Error::InvalidManifest {
            path: path.to_owned(),
            source: Box::new(source),
        })
    }
}
