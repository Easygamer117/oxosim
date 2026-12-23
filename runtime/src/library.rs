use std::path::Path;
use std::{fs, io};

macro_rules! files {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../lib/", $path)))),*]
    };
}

const FILES: &[(&str, &str)] = files![
    "_oxo/__init__.py",
    "_oxo/__main__.py",
    "_oxo/color.py",
    "_oxo/device.py",
    "_oxo/events.py",
    "_oxo/grid.py",
    "_oxo/text.py",
    "music.py",
    "oxoaccelerometer.py",
    "oxobutton.py",
    "oxocard.py",
    "oxocardext.py",
    "oxosnake.py",
];

/// Writes real files, so that Python, type checkers and editors all see the same modules.
pub fn install(dir: &Path) -> io::Result<()> {
    for (name, content) in FILES {
        let path = dir.join(name);
        if fs::read(&path).is_ok_and(|current| current == content.as_bytes()) {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, content)?;
    }
    Ok(())
}
