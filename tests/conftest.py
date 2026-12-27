import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

Run = Callable[[str], subprocess.CompletedProcess[str]]


@pytest.fixture
def run(tmp_path: Path) -> Run:
    """Runs a program without a terminal. Every program has its own simulator."""

    def run(source: str) -> subprocess.CompletedProcess[str]:
        main = tmp_path / "main.py"
        main.write_text(source, encoding="utf-8")
        return subprocess.run(
            [sys.executable, "-X", "utf8", main],
            capture_output=True,
            encoding="utf-8",
            stdin=subprocess.DEVNULL,
            timeout=20,
        )

    return run


@pytest.fixture
def output(run: Run) -> Callable[[str], str]:
    """Returns what a program prints, which must not fail."""

    def output(source: str) -> str:
        result = run(source)
        assert result.returncode == 0, result.stderr
        assert result.stderr == ""
        return result.stdout

    return output
