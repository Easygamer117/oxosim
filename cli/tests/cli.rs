use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn oxosim(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oxosim"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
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
    let output = oxosim(dir.path(), &["run", "hello.py"]);
    assert_eq!(output.stdout, b"hi\n");
    assert_eq!(output.status.code(), Some(3));
    assert!(stderr(&output).contains("     Running `hello.py`"));
}

#[test]
fn run_refuses_type_errors_unless_told_otherwise() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("a.py"),
        "def f(x):\n    print(x)\n\n\nf(1)\n",
    )
    .unwrap();

    let output = oxosim(dir.path(), &["run", "a.py"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert!(stderr(&output).contains("could not check `a.py` due to 2 previous errors"));

    let output = oxosim(dir.path(), &["run", "--no-check", "a.py"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"1\n");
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
    assert!(
        stderr(&output).contains("error: `a.py` failed"),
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
