use std::path::{Path, PathBuf};

use crate::manifest::{Board, MANIFEST, Manifest, TypeCheck};
use crate::{Error, PathContext, Result};

const DEFAULT_MAINS: [&str; 2] = ["src/main.py", "main.py"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub version: Option<String>,
    pub board: Board,
    pub root: PathBuf,
    pub main: PathBuf,
    /// Command or path of the interpreter, if configured.
    pub python: Option<PathBuf>,
    pub type_check: TypeCheck,
}

impl Project {
    /// Finds the project that `start` belongs to, searching upwards like Cargo.
    pub fn discover(start: &Path) -> Result<Self> {
        let root = start
            .ancestors()
            .find(|dir| dir.join(MANIFEST).is_file())
            .ok_or_else(|| Error::NoManifest(start.to_owned()))?;
        Self::load(root)
    }

    fn load(root: &Path) -> Result<Self> {
        let path = root.join(MANIFEST);
        let manifest = Manifest::read(&path)?;
        let project = manifest.project.ok_or(Error::NoProjectTable(path))?;
        let settings = manifest.tool.oxosim;

        let main = match settings.main {
            Some(main) => {
                let main = root.join(main);
                if !main.is_file() {
                    return Err(Error::MissingMain(main));
                }
                main
            }
            None => find_main(root).ok_or(Error::NoMain)?,
        };

        Ok(Self {
            name: project.name,
            version: project.version,
            board: settings.board,
            root: root.to_owned(),
            main,
            python: settings.python,
            type_check: settings.type_check,
        })
    }

    pub fn source_dir(&self) -> &Path {
        self.main.parent().unwrap_or(&self.root)
    }

    pub fn sources(&self) -> Result<Vec<PathBuf>> {
        let mut sources = Vec::new();
        collect_sources(self.source_dir(), &mut sources)?;
        sources.sort();
        Ok(sources)
    }
}

pub(crate) fn find_main(root: &Path) -> Option<PathBuf> {
    DEFAULT_MAINS
        .iter()
        .map(|main| root.join(main))
        .find(|main| main.is_file())
}

fn collect_sources(dir: &Path, sources: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir).at(dir)? {
        let entry = entry.at(dir)?;
        let path = entry.path();
        // Symlinks to directories are not followed, which also rules out cycles.
        if entry.file_type().at(&path)?.is_dir() {
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            let environment = path.join("pyvenv.cfg").is_file();
            if !hidden && !environment {
                collect_sources(&path, sources)?;
            }
        } else if path.extension().is_some_and(|ext| ext == "py") {
            sources.push(path);
        }
    }
    Ok(())
}
