use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use oxosim_runtime::Python;

fn oxosim(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oxosim"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A project whose Python is known, so that no type checker is in `PATH`.
fn project_without_checker(dir: &Path, settings: &str, main: &str) {
    let python = Python::find(dir, None).unwrap().executable;
    let manifest = format!(
        "[project]\nname = 'game'\n[tool.oxosim]\npython = '{}'\n{settings}\n",
        python.display()
    );
    fs::write(dir.join("pyproject.toml"), manifest).unwrap();
    fs::write(dir.join("main.py"), main).unwrap();
}

fn oxosim_without_checker(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oxosim"))
        .args(args)
        .current_dir(dir)
        .env("PATH", dir)
        .output()
        .unwrap()
}

#[test]
#[ignore = "needs a type checker"]
fn a_new_project_passes_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let output = oxosim(dir.path(), &["new", "blink"]);
    assert!(output.status.success(), "{}", stderr(&output));

    let output = oxosim(&dir.path().join("blink/src"), &["check"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).contains("    Checking blink v0.1.0"));
    assert!(stderr(&output).contains("    Finished"));
}

#[test]
#[ignore = "needs a type checker"]
fn run_refuses_what_the_type_checker_rejects() {
    let dir = tempfile::tempdir().unwrap();
    assert!(oxosim(dir.path(), &["new", "game"]).status.success());
    let project = dir.path().join("game");
    let main = "x: int = 'text'\nprint(1)\n";
    fs::write(project.join("src/main.py"), main).unwrap();
    let output = oxosim(&project, &["run"]);
    assert_eq!(stdout(&output), "1\n", "off by default");

    let manifest = project.join("pyproject.toml");
    let settings = fs::read_to_string(&manifest).unwrap();
    let settings = settings.replace("[tool.oxosim]", "[tool.oxosim]\ntype-check = 'auto'");
    fs::write(&manifest, settings).unwrap();
    let output = oxosim(&project, &["run"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert!(stderr(&output).contains("`game` did not pass the check with"));

    let output = oxosim(&project, &["run", "--no-check"]);
    assert_eq!(stdout(&output), "1\n");
}

#[test]
fn run_works_without_a_type_checker() {
    let dir = tempfile::tempdir().unwrap();
    for (settings, warns) in [
        ("", false),
        ("type-check = 'auto'", false),
        ("type-check = 'pyrefly'", true),
    ] {
        project_without_checker(dir.path(), settings, "print('hi')\n");
        let output = oxosim_without_checker(dir.path(), &["run"]);
        assert_eq!(stdout(&output), "hi\n", "{}", stderr(&output));
        assert_eq!(stderr(&output).contains("warning: "), warns, "{settings}");

        let output = oxosim_without_checker(dir.path(), &["check"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(stderr(&output).contains("type checker"));
    }
}

#[test]
fn explains_a_missing_python() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.py"), "").unwrap();
    let output = oxosim_without_checker(dir.path(), &["run", "a.py"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).starts_with("error: could not find Python 3.9 or newer"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn init_uses_the_name_of_the_directory() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("game");
    fs::create_dir(&project).unwrap();
    let output = oxosim(&project, &["init"]);
    assert!(
        stderr(&output).contains("Initialized project `game`"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn run_separates_program_output_from_messages() {
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("hello.py");
    fs::write(&main, "import sys\nprint('hi')\nsys.exit(3)\n").unwrap();
    let output = oxosim(dir.path(), &["run", "--no-check", "hello.py"]);
    assert_eq!(stdout(&output), "hi\n");
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).contains("     Running `hello.py`"));
}

#[test]
fn a_crashing_program_shows_its_traceback() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.py"), "[][0]\n").unwrap();
    let output = oxosim(dir.path(), &["run", "--no-check", "a.py"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("IndexError"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn explains_a_missing_project() {
    let dir = tempfile::tempdir().unwrap();
    let output = oxosim(dir.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: could not find `pyproject.toml`"));
}
