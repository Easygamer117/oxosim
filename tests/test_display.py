"""Runs programs in a real terminal, which only exists on Unix."""

import os
import re
import select
import signal
import struct
import subprocess
import sys
import time
from collections.abc import Callable, Iterator
from pathlib import Path

import pytest

if sys.platform == "win32":
    pytest.skip("Windows has no pseudo terminals for this", allow_module_level=True)

import fcntl
import pty
import termios

RED_LED = "48;2;252;69;60"
KEYS = "quit"


class Terminal:
    def __init__(self, main: Path, *options: str, **env: str) -> None:
        self.master, self.slave = pty.openpty()
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 100, 0, 0))
        self.before = self.attributes()
        self.output = b""
        self.process = subprocess.Popen(
            [sys.executable, "-X", "dev", *options, main],
            stdin=self.slave,
            stdout=self.slave,
            stderr=self.slave,
            start_new_session=True,
            # Shells ignore this signal for programs in the background.
            preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
            env={**os.environ, "TERM": "xterm-256color", **env},
        )

    def attributes(self) -> list[object]:
        attributes = termios.tcgetattr(self.slave)
        # The system sets this flag on its own.
        attributes[3] &= ~termios.PENDIN
        return attributes

    def read(self, timeout: float = 0.05) -> bool:
        if not select.select([self.master], [], [], timeout)[0]:
            return False
        data = os.read(self.master, 65536)
        # Terminals answer where the cursor is and that they are a terminal.
        for query, answer in [(b"\x1b[6n", b"\x1b[1;1R"), (b"\x1b[c", b"\x1b[?62c")]:
            # A query can arrive in two parts.
            new = (self.output + data).count(query) - self.output.count(query)
            os.write(self.master, answer * new)
        self.output += data
        return True

    @property
    def text(self) -> str:
        return re.sub(r"\x1b\[[0-9;?<>=]*[A-Za-z]", "", self.output.decode(errors="replace"))

    def wait_for(self, text: str) -> None:
        end = time.monotonic() + 10
        while text not in self.text and text not in self.output.decode(errors="replace"):
            assert time.monotonic() < end, f"never showed {text!r}, only {self.text!r}"
            self.read()

    def type(self, keys: str) -> None:
        os.write(self.master, keys.encode())

    def exit_code(self) -> int:
        end = time.monotonic() + 10
        while self.process.poll() is None:
            assert time.monotonic() < end, f"never ended, showed {self.text!r}"
            self.read()
        while self.read(0):
            pass
        assert self.attributes() == self.before, "the terminal was not restored"
        assert "Exception ignored" not in self.text and "Warning" not in self.text, self.text
        return self.process.returncode

    def close(self) -> None:
        self.process.kill()
        self.process.wait()
        os.close(self.master)
        os.close(self.slave)


Start = Callable[..., Terminal]


@pytest.fixture
def start(tmp_path: Path) -> Iterator[Start]:
    terminals: list[Terminal] = []

    def start(source: str, *options: str, **env: str) -> Terminal:
        main = tmp_path / "main.py"
        main.write_text(source, encoding="utf-8")
        terminal = Terminal(main, *options, **env)
        terminals.append(terminal)
        return terminal

    yield start
    for terminal in terminals:
        terminal.close()


def test_shows_leds_and_output(start: Start) -> None:
    terminal = start("""
import sys
from oxocard import *

print("before")
dot(0, 0, RED)
print("after ä")
print("error", file=sys.stderr)
for i in range(2000):
    print("line", i)
print("incomplete", end="")
""")
    assert terminal.exit_code() == 0
    assert RED_LED in terminal.output.decode()
    text = terminal.text
    expected = ["before", "after ä", "error", "line 0", "line 1999", "incomplete"]
    positions = [text.index(part) for part in expected]
    assert positions == sorted(positions)


def test_keys_reach_the_program(start: Start) -> None:
    terminal = start("""
from oxoaccelerometer import Accelerometer
from oxobutton import *
from oxocard import *

sensor = Accelerometer.create(lambda: print("tapped", sensor.getRoll()))
Button(BUTTON_L1, lambda pin: print("clicked", pin))
button = Button(BUTTON_R3)
print("ready")
while not button.wasPressed():
    sleep(0.01)
print("bye")
""")
    terminal.wait_for("ready")
    terminal.type("q")
    terminal.wait_for("clicked 0")
    terminal.type("\x1b[C ")
    terminal.wait_for("tapped 10")
    terminal.type("k")
    terminal.wait_for("bye")
    assert terminal.exit_code() == 0


def test_counts_fast_presses(start: Start) -> None:
    terminal = start("""
from oxobutton import *
from oxocard import *

button = Button(BUTTON_L1)
print("ready")
count = 0
while count < 10:
    count += button.wasPressed()
    sleep(0.01)
print("counted all")
""")
    terminal.wait_for("ready")
    # A slow computer can still merge a few of them.
    for _ in range(20):
        terminal.type("q")
        end = time.monotonic() + 0.13
        while time.monotonic() < end:
            terminal.read(0.01)
    terminal.wait_for("counted all")
    assert terminal.exit_code() == 0


@pytest.mark.parametrize("key", ["\x1b", "\x03"], ids=["escape", "ctrl_c"])
@pytest.mark.parametrize("wait", ["sleep(60)", "pass"])
def test_quits(start: Start, key: str, wait: str, tmp_path: Path) -> None:
    terminal = start(f"""
from oxocard import *

clear()
try:
    print("ready")
    while True:
        {wait}
finally:
    open({str(tmp_path / "cleaned")!r}, "w").close()
""")
    terminal.wait_for("ready")
    terminal.type(key)
    assert terminal.exit_code() == 0
    assert (tmp_path / "cleaned").exists()
    assert "Traceback" not in terminal.text


def test_quits_programs_that_do_not_react(start: Start) -> None:
    terminal = start("""
from oxocard import *

clear()
while True:
    try:
        sleep(60)
    except BaseException:
        pass
""")
    terminal.wait_for(KEYS)
    terminal.type("\x1b")
    assert terminal.exit_code() == 0


def test_shows_the_traceback_of_a_crash(start: Start) -> None:
    terminal = start("from oxocard import *\nclear()\n1 / 0\n")
    assert terminal.exit_code() == 1
    assert "ZeroDivisionError" in terminal.text


def test_keeps_the_exit_code(start: Start) -> None:
    assert start("from oxocard import *\nclear()\nexit(3)\n").exit_code() == 3


def test_reports_interrupts_from_outside(start: Start) -> None:
    terminal = start("from oxocard import *\nclear()\nsleep(60)\n")
    terminal.wait_for(KEYS)
    terminal.process.send_signal(signal.SIGINT)
    assert terminal.exit_code() != 0
    assert "KeyboardInterrupt" in terminal.text


def test_there_is_no_input(start: Start) -> None:
    terminal = start("""
from oxocard import *

clear()
try:
    input()
except EOFError:
    print("no input")
""")
    assert terminal.exit_code() == 0
    assert "no input" in terminal.text


def test_importing_opens_no_display(start: Start) -> None:
    terminal = start("from oxocard import *\nprint(input())\n")
    terminal.type("hello\n")
    assert terminal.exit_code() == 0
    assert terminal.text.count("hello") == 2
    assert KEYS not in terminal.text


def test_display_can_be_turned_off(start: Start) -> None:
    source = "from oxocard import *\nclear()\nprint('done')\n"
    terminal = start(source, OXOSIM_HEADLESS="1")
    assert terminal.exit_code() == 0
    assert terminal.text.strip() == "done"


def test_interactive_python_has_no_display(start: Start) -> None:
    terminal = start("from oxocard import *\nclear()\nprint('done')\n", "-i")
    terminal.wait_for(">>>")
    terminal.type("exit(4)\n")
    assert terminal.exit_code() == 4
    assert KEYS not in terminal.text


def test_callbacks_can_print_while_the_program_prints(start: Start) -> None:
    terminal = start("""
from threading import Thread
from oxobutton import *
from oxosim._native import testing

count = 0


def on_click(pin: int) -> None:
    global count
    count += 1
    print("clicked", count)


def click() -> None:
    for i in range(50):
        testing.press(BUTTON_L1)
        testing.release(BUTTON_L1)
        while count == i:
            pass


Button(BUTTON_L1, on_click)
Thread(target=click, daemon=True).start()
while count < 50:
    print("busy")
""")
    assert terminal.exit_code() == 0
    assert "clicked 50" in terminal.text


def test_shows_what_is_printed_after_quitting(start: Start) -> None:
    terminal = start("""
from oxocard import *

clear()
try:
    print("ready")
    sleep(60)
finally:
    print("score 42")
    1 / 0
""")
    terminal.wait_for("ready")
    terminal.type("\x1b")
    assert terminal.exit_code() == 1
    assert "score 42" in terminal.text
    assert "ZeroDivisionError" in terminal.text


def test_forked_processes_can_print(start: Start) -> None:
    terminal = start("""
import os
import sys
import warnings
from oxocard import *

warnings.simplefilter("ignore")
clear()
sys.stdout.flush()
child = os.fork()
if child == 0:
    for i in range(1000):
        print("child", i)
    dot(0, 0, RED)
    sys.exit(5)
print("child ended with", os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]))
dot(0, 0, RED)
""")
    assert terminal.exit_code() == 0
    assert "child 999" in terminal.text
    assert "child ended with 5" in terminal.text
    assert RED_LED in terminal.output.decode()


def test_output_has_no_file(start: Start) -> None:
    terminal = start("""
import io
import sys
from oxocard import *

clear()
sys.stdout.buffer.write(b"bytes\\n")
try:
    sys.stdout.fileno()
except io.UnsupportedOperation:
    print("no file")
""")
    assert terminal.exit_code() == 0
    assert "bytes" in terminal.text and "no file" in terminal.text
