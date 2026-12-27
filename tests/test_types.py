"""The compiled modules have no types, so the stubs have to match them."""

import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from test_modules import MODULES

ROOT = Path(__file__).parent.parent
CHECKERS = [["mypy"], ["pyrefly", "check"], ["pyright"], ["ty", "check"]]

PROGRAM = """
from music import playTone
from oxoaccelerometer import *
from oxobutton import *
from oxocardext import *
from oxosnake import makeSnake

count = 0


def on_click(pin: int) -> None:
    global count
    count += pin


def on_tap() -> None:
    playTone("c2", 100)


button = Button(BUTTON_R2, on_click)
sensor = Accelerometer.create(on_tap, trigger_level=5)
makeSnake(headColor=(1, 2, 3))
while not button.wasPressed():
    circle(3, 3, 2, (0, 0, 90))
    dot(int(sensor.getX()), 0, 0xFF0000)
    display(count)
    sleep(0.1)
"""


def check(command: list[str], source: str, tmp_path: Path) -> subprocess.CompletedProcess[str]:
    (tmp_path / "pyproject.toml").write_text("[tool.pyrefly]\n", encoding="utf-8")
    main = tmp_path / "main.py"
    main.write_text(source, encoding="utf-8")
    name, *args = command
    python = {
        "mypy": ["--python-executable", sys.executable],
        "pyrefly": ["--python-interpreter-path", sys.executable],
        "pyright": ["--pythonpath", sys.executable],
        "ty": ["--python", sys.executable],
    }[name]
    program = shutil.which(name, path=Path(sys.executable).parent)
    assert program, f"{name} is not installed"
    return subprocess.run(
        [program, *args, *python, main], cwd=tmp_path, capture_output=True, encoding="utf-8"
    )


def test_stubs_match_the_modules() -> None:
    command = [
        sys.executable,
        "-m",
        "mypy.stubtest",
        "--concise",
        "--ignore-disjoint-bases",
        *MODULES,
    ]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, encoding="utf-8")
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("command", CHECKERS, ids=lambda command: command[0])
def test_type_checkers_understand_the_modules(command: list[str], tmp_path: Path) -> None:
    result = check(command, PROGRAM, tmp_path)
    assert result.returncode == 0, result.stdout + result.stderr
    result = check(command, "from oxocard import *\ndot(1, 2, 'red')\n", tmp_path)
    assert result.returncode == 1, result.stdout + result.stderr
