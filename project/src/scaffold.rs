use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::manifest::MANIFEST;
use crate::project::find_main;
use crate::{Error, PathContext, Project, Result};

const MAIN: &str = include_str!("../template/main.py");
const GITIGNORE: &str = "/.oxosim/\n__pycache__/\n";

pub fn create(path: &Path) -> Result<Project> {
    if path.exists() {
        return Err(Error::DestinationExists(path.to_owned()));
    }
    let name = project_name(path)?;
    fs::create_dir_all(path).at(path)?;
    write_project(path, &name)
}

/// Turns the existing directory `path` into a project, keeping its files.
pub fn initialize(path: &Path) -> Result<Project> {
    if path.join(MANIFEST).exists() {
        return Err(Error::AlreadyInitialized(path.to_owned()));
    }
    let name = project_name(path)?;
    write_project(path, &name)
}

fn project_name(path: &Path) -> Result<String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.ends_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    if valid {
        Ok(name.into_owned())
    } else {
        Err(Error::InvalidName(name.into_owned()))
    }
}

fn write_project(root: &Path, name: &str) -> Result<Project> {
    if find_main(root).is_none() {
        let src = root.join("src");
        fs::create_dir_all(&src).at(&src)?;
        write_new(&src.join("main.py"), MAIN)?;
    }
    let gitignore = root.join(".gitignore");
    if !gitignore.exists() {
        write_new(&gitignore, GITIGNORE)?;
    }
    let manifest = include_str!("../template/pyproject.toml").replace("{name}", name);
    write_new(&root.join(MANIFEST), &manifest)?;
    Project::discover(root)
}

fn write_new(path: &Path, content: &str) -> Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(content.as_bytes()))
        .at(path)
}
