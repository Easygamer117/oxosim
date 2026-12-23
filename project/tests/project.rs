use std::fs;
use std::path::Path;

use oxosim_project::{Error, Project, TypeCheck, create, initialize};

fn write(root: &Path, path: &str, content: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn created_project_is_discovered_from_a_subdirectory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("blink");
    let project = create(&root).unwrap();

    assert_eq!(project.name, "blink");
    assert_eq!(project.main, root.join("src/main.py"));
    assert_eq!(Project::discover(&root.join("src")).unwrap(), project);
    assert!(matches!(create(&root), Err(Error::DestinationExists(_))));
}

#[test]
fn plain_python_project_needs_no_configuration() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "pyproject.toml", "[project]\nname = 'plain'\n");
    write(dir.path(), "main.py", "");
    let project = Project::discover(dir.path()).unwrap();
    assert_eq!(project.main, dir.path().join("main.py"));
    assert_eq!(project.version, None);
    assert_eq!(project.type_check, TypeCheck::Off);
}

#[test]
fn python_and_type_checker_are_configurable() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "main.py", "");
    let manifest = "[project]\nname = 'x'\n[tool.oxosim]\npython = 'python3.13'\ntype-check = ";
    for (value, expected) in [("auto", TypeCheck::Auto), ("pyrefly", TypeCheck::Pyrefly)] {
        write(
            dir.path(),
            "pyproject.toml",
            &format!("{manifest}'{value}'\n"),
        );
        let project = Project::discover(dir.path()).unwrap();
        assert_eq!(project.type_check, expected);
        assert_eq!(project.python.as_deref(), Some(Path::new("python3.13")));
    }
}

#[test]
fn init_keeps_an_existing_program() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("game");
    write(&root, "main.py", "print('mine')\n");
    let project = initialize(&root).unwrap();

    assert_eq!(project.main, root.join("main.py"));
    assert!(!root.join("src").exists());
    assert_eq!(
        fs::read_to_string(&project.main).unwrap(),
        "print('mine')\n"
    );
    assert!(matches!(
        initialize(&root),
        Err(Error::AlreadyInitialized(_))
    ));
}

#[test]
fn sources_skip_hidden_directories_and_environments() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "pyproject.toml", "[project]\nname = 'x'\n");
    write(dir.path(), "main.py", "");
    write(dir.path(), "game/level.py", "");
    write(dir.path(), "notes.txt", "");
    write(dir.path(), ".oxosim/lib/oxocard.py", "");
    write(dir.path(), "env/pyvenv.cfg", "");
    write(dir.path(), "env/lib/other.py", "");

    let project = Project::discover(dir.path()).unwrap();
    let expected = [dir.path().join("game/level.py"), dir.path().join("main.py")];
    assert_eq!(project.sources().unwrap(), expected);
}

#[test]
fn reports_what_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let discover = || Project::discover(dir.path());

    write(dir.path(), "pyproject.toml", "[tool.x]\n");
    assert!(matches!(discover(), Err(Error::NoProjectTable(_))));

    write(dir.path(), "pyproject.toml", "[project]\nname = 'x'\n");
    assert!(matches!(discover(), Err(Error::NoMain)));

    let with_settings = |settings: &str| {
        let manifest = format!("[project]\nname = 'x'\n[tool.oxosim]\n{settings}\n");
        write(dir.path(), "pyproject.toml", &manifest);
    };
    with_settings("main = 'nope.py'");
    assert!(matches!(discover(), Err(Error::MissingMain(_))));

    with_settings("board = 'galaxy'");
    let message = discover().unwrap_err().to_string();
    assert!(
        message.contains("galaxy") && message.contains("oxocard"),
        "{message}"
    );

    with_settings("mian = 'main.py'");
    assert!(discover().unwrap_err().to_string().contains("mian"));
}

#[test]
fn rejects_invalid_names() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["1st", "with space", "trailing-"] {
        let result = create(&dir.path().join(name));
        assert!(matches!(result, Err(Error::InvalidName(_))), "{name}");
        assert!(!dir.path().join(name).exists());
    }
}
