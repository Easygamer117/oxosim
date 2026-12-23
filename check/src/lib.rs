//! Type checks programs with the engine of [ty](https://docs.astral.sh/ty/).
//!
//! On top of the rules of ty, every function has to be fully annotated.

mod annotations;
mod database;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ruff_db::diagnostic::{Diagnostic, DisplayDiagnosticConfig, Severity};
use ruff_db::files::system_path_to_file;
use ruff_db::system::SystemPathBuf;
use ty_python_semantic::Db as _;

use database::Database;

#[derive(Debug, Clone)]
pub struct Input<'a> {
    /// File names in messages are relative to this directory.
    pub root: &'a Path,
    pub sources: &'a [PathBuf],
    /// Directories to import from, the first one takes precedence.
    pub search_paths: &'a [&'a Path],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub errors: usize,
    pub warnings: usize,
    pub output: String,
}

pub fn check(input: &Input, color: bool) -> Result<Report> {
    let search_paths = input
        .search_paths
        .iter()
        .map(|path| system_path(path))
        .collect::<Result<_>>()?;
    let db = Database::new(&system_path(input.root)?, search_paths)?;
    let config = DisplayDiagnosticConfig::new("oxosim").color(color);

    let mut report = Report::default();
    for source in input.sources {
        let path = system_path(source)?;
        let file = system_path_to_file(&db, &path)
            .map_err(|error| anyhow::anyhow!("failed to read `{path}`: {error}"))?;

        let mut diagnostics = db.check_file(file);
        diagnostics.extend(annotations::check(&db, db.program_file(file)));
        diagnostics.sort_by(|a, b| a.rendering_sort_key(&db).cmp(&b.rendering_sort_key(&db)));
        for diagnostic in &diagnostics {
            report.add(diagnostic, &db, &config);
        }
    }
    Ok(report)
}

impl Report {
    fn add(&mut self, diagnostic: &Diagnostic, db: &Database, config: &DisplayDiagnosticConfig) {
        match diagnostic.severity() {
            Severity::Hint | Severity::Info => {}
            Severity::Warning => self.warnings += 1,
            Severity::Error | Severity::Fatal => self.errors += 1,
        }
        self.output += &diagnostic.display(db, config).to_string();
    }
}

fn system_path(path: &Path) -> Result<SystemPathBuf> {
    // The engine only accepts absolute paths in UTF-8.
    let absolute = std::path::absolute(path)
        .with_context(|| format!("failed to resolve `{}`", path.display()))?;
    SystemPathBuf::from_path_buf(absolute)
        .map_err(|path| anyhow::anyhow!("`{}` is not valid UTF-8", path.display()))
}
