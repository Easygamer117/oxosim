use std::fs;

use oxosim_check::{Input, Report, check};
use oxosim_runtime::library;

fn check_files(files: &[(&str, &str)]) -> Report {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join(".oxosim/lib");
    library::install(&library).unwrap();
    let mut sources = Vec::new();
    for (name, content) in files {
        let path = dir.path().join(name);
        fs::write(&path, content).unwrap();
        sources.push(path);
    }
    let input = Input {
        root: dir.path(),
        sources: &sources,
        search_paths: &[&library, dir.path()],
    };
    check(&input, false).unwrap()
}

fn check_source(source: &str) -> Report {
    check_files(&[("main.py", source)])
}

#[track_caller]
fn assert_errors(source: &str, expected: &[&str]) {
    let report = check_source(source);
    assert_eq!(report.errors, expected.len(), "{}", report.output);
    for rule in expected {
        assert!(
            report.output.contains(&format!("error[{rule}]")),
            "{}",
            report.output
        );
    }
}

#[test]
fn accepts_a_typed_program() {
    let report = check_source(
        "from oxocardext import *
from oxobutton import *
from oxoaccelerometer import *
from music import playTone

count = 0


def on_click(pin: int) -> None:
    global count
    count += 1


def on_tap() -> None:
    playTone('c2', 100)


button = Button(BUTTON_R2, on_click)
sensor = Accelerometer.create(on_tap, trigger_level=5)
while not button.wasPressed():
    circle(3, 3, 2, (0, 0, 90))
    dot(int(sensor.getX()), 0, 0xFF0000)
    display(count)
    sleep(0.1)
",
    );
    assert_eq!(report, Report::default());
}

#[test]
fn reports_wrong_types_of_the_oxocard_modules() {
    assert_errors(
        "from oxocard import *\ndot(1, 2, 'red')\n",
        &["invalid-argument-type"],
    );
    assert_errors(
        "from oxosnake import *\nmakeSnake()\nsetPenColor(1, 2)\n",
        &["no-matching-overload"],
    );
}

#[test]
fn shapes_need_the_extended_module() {
    assert_errors("from oxocard import circle\n", &["missing-module-member"]);
}

#[test]
fn requires_annotations_everywhere() {
    assert_errors("def f(x) -> None: ...\n", &["missing-parameter-annotation"]);
    assert_errors(
        "def f(*args: int, **kw) -> None: ...\n",
        &["missing-parameter-annotation"],
    );
    assert_errors("def f(): ...\n", &["missing-return-annotation"]);
    assert_errors(
        "if True:\n    def f() -> None:\n        def g(): ...\n",
        &["missing-return-annotation"],
    );
}

#[test]
fn methods_do_not_annotate_the_instance() {
    let class = "class A:
    def __init__(self, x: int):
        self.x = x

    @classmethod
    def make(cls) -> 'A':
        return cls(1)
";
    assert_errors(class, &[]);
    let with_static = format!("{class}\n    @staticmethod\n    def f(x) -> None: ...\n");
    assert_errors(&with_static, &["missing-parameter-annotation"]);
}

#[test]
fn checks_across_files_and_shows_relative_paths() {
    let report = check_files(&[
        ("main.py", "from helper import double\n\ndouble('x')\n"),
        (
            "helper.py",
            "def double(n: int) -> int:\n    return n * 2\n",
        ),
    ]);
    assert_eq!(report.errors, 1);
    assert!(
        report.output.contains("--> main.py:3:8"),
        "{}",
        report.output
    );
}

#[test]
fn reports_syntax_errors() {
    assert_errors("def f(x):\n    1 +\n", &["invalid-syntax"]);
}

#[test]
fn oxocard_modules_pass_the_check() {
    let dir = tempfile::tempdir().unwrap();
    library::install(dir.path()).unwrap();
    let modules = |dir: &std::path::Path| -> Vec<_> {
        let entries = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path());
        entries
            .filter(|path| path.extension().is_some_and(|ext| ext == "py"))
            .collect()
    };
    let mut sources = modules(dir.path());
    sources.extend(modules(&dir.path().join("_oxo")));
    assert!(sources.len() > 10);

    let input = Input {
        root: dir.path(),
        sources: &sources,
        search_paths: &[dir.path()],
    };
    let report = check(&input, false).unwrap();
    assert_eq!(report.output, "");
}
