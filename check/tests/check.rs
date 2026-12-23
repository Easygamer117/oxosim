//! These tests need all supported type checkers, so they only run on request:
//! `pip install pyrefly ty pyright mypy`, then `cargo test -- --include-ignored`

use std::fs;
use std::path::Path;

use oxosim_check::{Checker, Input};
use oxosim_project::TypeCheck;
use oxosim_runtime::{Python, library};

const TOOLS: [TypeCheck; 4] = [
    TypeCheck::Pyrefly,
    TypeCheck::Ty,
    TypeCheck::Pyright,
    TypeCheck::Mypy,
];

fn check(tool: TypeCheck, files: &[(&str, &str)]) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join(".oxosim/lib");
    library::install(&library).unwrap();
    let mut sources = Vec::new();
    for (name, content) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        if name.ends_with(".py") {
            sources.push(path);
        }
    }
    let python = Python::find(Path::new("."), None).unwrap();
    let checker = Checker::find(tool, python.scripts.as_deref()).expect("not installed");
    let input = Input {
        python: &python.executable,
        root: dir.path(),
        sources: &sources,
        search_paths: &[&library, &dir.path().join("src")],
    };
    checker.check(&input).unwrap()
}

#[test]
#[ignore = "needs the type checkers"]
fn accepts_a_typed_program() {
    let main = "from oxocardext import *
from oxobutton import *
from oxoaccelerometer import *
from oxosnake import makeSnake
from music import playTone
from helper import double

count = 0


def on_click(pin: int) -> None:
    global count
    count += double(1)


def on_tap() -> None:
    playTone('c2', 100)


button = Button(BUTTON_R2, on_click)
sensor = Accelerometer.create(on_tap, trigger_level=5)
makeSnake()
while not button.wasPressed():
    circle(3, 3, 2, (0, 0, 90))
    dot(int(sensor.getX()), 0, 0xFF0000)
    display(count)
    sleep(0.1)
";
    let helper = "def double(n: int) -> int:\n    return n * 2\n";
    for tool in TOOLS {
        let files = [("src/main.py", main), ("src/helper.py", helper)];
        assert!(check(tool, &files), "{tool:?}");
    }
}

#[test]
#[ignore = "needs the type checkers"]
fn rejects_wrong_types_for_the_oxocard_modules() {
    let main = "from oxocard import *\ndot(1, 2, 'red')\n";
    // Without any configuration, pyrefly only reports obvious mistakes.
    let manifest = "[tool.pyrefly]\n";
    for tool in TOOLS {
        let files = [("src/main.py", main), ("pyproject.toml", manifest)];
        assert!(!check(tool, &files), "{tool:?}");
    }
}

#[test]
#[ignore = "needs the type checkers"]
fn the_type_checker_decides_on_the_rules() {
    let main = ("src/main.py", "def f(x):\n    return x\n");
    let strict = "[tool.pyrefly.errors]\nunannotated-return = true\n";
    assert!(check(TypeCheck::Pyrefly, &[main]));
    assert!(!check(
        TypeCheck::Pyrefly,
        &[main, ("pyproject.toml", strict)]
    ));

    let strict = "[tool.mypy]\ndisallow_untyped_defs = true\n";
    assert!(check(TypeCheck::Mypy, &[main]));
    assert!(!check(TypeCheck::Mypy, &[main, ("pyproject.toml", strict)]));
}

#[test]
#[ignore = "needs the type checkers"]
fn oxocard_modules_pass_the_check() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path();
    library::install(library).unwrap();
    let modules = |dir: &Path| -> Vec<_> {
        let entries = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path());
        entries
            .filter(|path| path.extension().is_some_and(|ext| ext == "py"))
            .collect()
    };
    let mut sources = modules(library);
    sources.extend(modules(&library.join("_oxo")));
    assert!(sources.len() > 10);

    let python = Python::find(Path::new("."), None).unwrap();
    for tool in TOOLS {
        let checker = Checker::find(tool, python.scripts.as_deref()).expect("not installed");
        let input = Input {
            python: &python.executable,
            root: library,
            sources: &sources,
            search_paths: &[library],
        };
        assert!(checker.check(&input).unwrap(), "{tool:?}");
    }
}
