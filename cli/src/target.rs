use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use oxosim_project::{Project, TypeCheck};
use oxosim_runtime::{Python, library};
use tempfile::TempDir;

/// Something to check or run: a project, or a single file without one.
pub struct Target {
    pub name: String,
    pub details: String,
    pub root: PathBuf,
    pub main: PathBuf,
    pub sources: Vec<PathBuf>,
    pub library: PathBuf,
    pub python: Python,
    pub type_check: TypeCheck,
    /// Keeps the library of a single file until the end.
    _temporary: Option<TempDir>,
}

impl Target {
    pub fn find(path: Option<&Path>) -> Result<Self> {
        let path = path.unwrap_or(Path::new("."));
        let path = std::path::absolute(path)
            .with_context(|| format!("failed to resolve `{}`", path.display()))?;
        if path.is_dir() {
            Self::project(Project::discover(&path)?)
        } else if path.is_file() {
            Self::file(path)
        } else {
            bail!("`{}` does not exist", path.display());
        }
    }

    fn project(project: Project) -> Result<Self> {
        let python = Python::find(&project.root, project.python.as_deref())?;
        let library = install_library(&project)?;
        let version = project.version.as_ref();
        let version = version.map_or(String::new(), |version| format!("v{version} "));
        Ok(Self {
            details: format!("{version}({})", project.root.display()),
            sources: project.sources()?,
            library,
            python,
            type_check: project.type_check,
            name: project.name,
            root: project.root,
            main: project.main,
            _temporary: None,
        })
    }

    fn file(path: PathBuf) -> Result<Self> {
        let library = TempDir::with_prefix("oxosim-").context("failed to create a directory")?;
        library::install(library.path()).context("failed to install the Oxocard modules")?;
        let root = path.parent().unwrap_or(&path).to_owned();
        let python = Python::find(&root, None)?;
        Ok(Self {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            details: format!("({})", root.display()),
            root,
            sources: vec![path.clone()],
            main: path,
            library: library.path().to_owned(),
            python,
            type_check: TypeCheck::default(),
            _temporary: Some(library),
        })
    }

    pub fn search_paths(&self) -> [&Path; 2] {
        [&self.library, self.main.parent().unwrap_or(&self.root)]
    }

    pub fn short_main(&self) -> &Path {
        self.main.strip_prefix(&self.root).unwrap_or(&self.main)
    }
}

pub fn install_library(project: &Project) -> Result<PathBuf> {
    let library = project.root.join(".oxosim").join("lib");
    library::install(&library).with_context(|| {
        format!(
            "failed to install the Oxocard modules in `{}`",
            library.display()
        )
    })?;
    Ok(library)
}
