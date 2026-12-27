from collections.abc import Callable

import pytest
from conftest import Run

Output = Callable[[str], str]

MODULES = ["music", "oxoaccelerometer", "oxobutton", "oxocard", "oxocardext", "oxosnake"]

# Presses buttons and so on, while the program is running.
LATER = """
from threading import Thread
from time import sleep as wait
from oxosim._native import testing


def later(*actions) -> None:
    def run() -> None:
        for action, *args in actions:
            wait(0.05)
            action(*args)

    Thread(target=run, daemon=True).start()
"""


@pytest.mark.parametrize("module", MODULES)
def test_modules_export_the_same_as_their_stubs(module: str, output: Output) -> None:
    source = f"""
import ast
from pathlib import Path
import {module}

stub = ast.parse(Path({module}.__file__).with_suffix(".pyi").read_text(encoding="utf-8"))
for node in stub.body:
    if isinstance(node, ast.Assign) and ast.unparse(node.targets[0]) == "__all__":
        print(sorted(ast.literal_eval(node.value)) == sorted({module}.__all__))
print({module}.__doc__ == ast.get_docstring(stub))
"""
    assert output(source) == "True\nTrue\n"


def test_draws(output: Output) -> None:
    source = """
from oxocardext import *
from oxosim._native import testing

dot(0, 0, 0x0a0b0c)
line(1, 1, 7, 2, RED)
print(testing.frame()[0][0], testing.frame()[2][2], getColorInt(0, 0))
setOrigin((0, 0))
print(getOrigin(), getColor(8, 8), len(getArray()), len(getArray()[0]))
setFrame(4)
translate((1, 0))
rotate(0, 0, 90)
image([[(1, 2, 3), 0xff]])
print(testing.frame()[0][:2])
"""
    expected = """\
(10, 11, 12) (250, 0, 0) 658188
(0, 0) (10, 11, 12) 24 24
[(1, 2, 3), (0, 0, 255)]
"""
    assert output(source) == expected


def test_drawing_waits_for_repaint_if_requested(output: Output) -> None:
    source = """
from oxocard import *
from oxosim._native import testing

enableRepaint(0)
dot(0, 0, RED)
print(testing.frame()[0][0])
repaint()
dim(20)
print(testing.frame()[0][0])
repaint()
print(testing.frame()[0][0], getColor(0, 0))
"""
    assert output(source) == "(0, 0, 0)\n(250, 0, 0)\n(12, 0, 0) (250, 0, 0)\n"


def test_texts(output: Output) -> None:
    source = """
from oxocard import *
from oxosim._native import testing


def show() -> None:
    print("\\n".join("".join(".#"[any(led)] for led in row) for row in testing.frame()))


display(-1.5)
show()
insertBigChar("ß!")
insertBigChar("")
bigTextScroll("A", RED, BLACK, 12)
smallTextScroll("A", speed=12)
show()
"""
    empty = "........\n" * 8
    expected = """\
........
..#.....
.##.....
..#.....
..#.....
.###..#.
........
.###....
"""
    assert output(source) == expected + empty


def test_random_values_do_not_repeat_early(output: Output) -> None:
    source = """
import random
from oxocard import *

print(len({getRandomPos() for _ in range(64)}), len({getRandomColor() for _ in range(7)}))
print(sorted(getRandomColor() for _ in range(7)) == sorted(BASE_COLORS))
random.seed(1)
first = [getRandomPos() for _ in range(64)]
random.seed(1)
print(first == [getRandomPos() for _ in range(64)])
"""
    assert output(source) == "64 7\nTrue\nTrue\n"


def test_snake_moves_turns_and_grows(output: Output) -> None:
    source = """
from oxosnake import *
from oxosim._native import testing

makeSnake(speed=110, pos=(1, 4))
penDown()
forward(2)
right(90)
forward()
print(getPos(), getHeading(), getSize())
growTail()
forward(3)
print(getPos(), getSize(), intersect(), headInPlayground())
forward(5)
print(headInPlayground(), inPlayground())
hide()
frame = testing.frame()
print(frame[4][1], frame[2][1], frame[0][0])
makeSnake()
print(getPos(), getSize(), getHeading())
"""
    expected = """\
(2, 2) 90 4
(5, 2) 5 False True
False True
(0, 0, 255) (0, 0, 255) (0, 0, 0)
(1, 4) 4 0
"""
    assert output(source) == expected


def test_snakes_can_be_extended(output: Output) -> None:
    source = """
from oxosnake import *
from oxosim._native import testing


class Py(Snake):
    def __init__(self, color: Color) -> None:
        Snake.__init__(self, headColor=color, tailColor=reduceBrightness(color, 2), speed=110)
        self.steps = 0

    def step(self) -> None:
        self.forward()
        self.right(45)
        self.steps += 1


a = Py(RED)
b = Py(YELLOW)
print(isInTouch(a, b), isInTouch(a, a))
a.step()
a.setPos((7, 7))
a.setHeadColor(1, 2, 3)
print(a.getPos(), b.getPos(), isInTouch(a, b), a.steps)
print(testing.frame()[7][7], testing.frame()[5][1])
a.dispose()
a.forward()
print(testing.frame()[7][7])
"""
    expected = """\
True True
(7, 7) (1, 4) False 1
(1, 2, 3) (127, 127, 0)
(0, 0, 0)
"""
    assert output(source) == expected


def test_buttons_can_be_polled(output: Output) -> None:
    source = f"""
{LATER}
from oxobutton import *
from oxocard import sleep

button = Button(BUTTON_R2)
later((testing.press, BUTTON_R2))
while not button.wasPressed():
    sleep(0.001)
print(button.isPressed(), button.wasPressed(), Button(BUTTON_L1).wasPressed())
"""
    assert output(source) == "True False False\n"


@pytest.mark.parametrize("wait", ["pass", "sleep(60)", "time.sleep(60)", "beep(1000)"])
def test_callbacks_interrupt_the_program(wait: str, output: Output) -> None:
    source = f"""
{LATER}
import time
from music import beep
from oxobutton import *
from oxocard import sleep


def on_click(pin: int) -> None:
    print("clicked", pin == BUTTON_L3, testing.tone())
    raise SystemExit


Button(BUTTON_L3, on_click)
later((testing.press, BUTTON_L1), (testing.press, BUTTON_L3))
while True:
    {wait}
"""
    assert output(source).startswith("clicked True ")


def test_callbacks_interrupt_long_calls(output: Output) -> None:
    """Without a pause between the steps, nothing else would notice the button."""
    source = """
from threading import Thread
from oxobutton import *
from oxosim._native import testing
from oxosnake import *

steps = []


def on_click(pin: int) -> None:
    steps.append(getX())


def click() -> None:
    while len(steps) < 100:
        count = len(steps)
        testing.press(0)
        testing.release(0)
        while len(steps) == count:
            pass


makeSnake(speed=110, heading=90)
Button(BUTTON_L1, on_click)
thread = Thread(target=click)
thread.start()
forward(100_000)
print(len(steps), steps[-1] < 100_000)
"""
    assert output(source) == "100 True\n"


def test_callbacks_run_one_after_another(output: Output) -> None:
    """A callback that waits must not be interrupted by the next one."""
    source = f"""
{LATER}
from oxobutton import *
from oxocard import sleep

count = 0


def on_click(pin: int) -> None:
    global count
    print("start")
    sleep(0.2)
    print("end")
    count += 1


Button(BUTTON_L1, on_click)
later((testing.press, 0), (testing.release, 0), (testing.press, 0))
while count < 2:
    sleep(0.01)
"""
    assert output(source) == "start\nend\nstart\nend\n"


def test_callbacks_are_never_lost(output: Output) -> None:
    source = """
from oxobutton import *
from oxosim._native import testing

count = 0


def on_click(pin: int) -> None:
    global count
    count += 1


Button(BUTTON_L1, on_click)
for _ in range(10_000):
    testing.press(0)
    testing.release(0)
print(count)
"""
    assert output(source) == "10000\n"


def test_accelerometer_follows_the_board(output: Output) -> None:
    source = f"""
{LATER}
from oxoaccelerometer import *
from oxocard import sleep


def on_tap() -> None:
    print("tap", sensor.wasClicked(), sensor.wasClicked())
    print([round(value, 1) for value in sensor.get()], sensor.getRoll(), sensor.getPitch())
    raise SystemExit


sensor = Accelerometer.create(on_tap)
print(sensor.get(), Accel is Accelerometer)
later((testing.set_tilt, 30, 0), (testing.tap,))
while True:
    sleep(1)
"""
    assert output(source) == "(0.0, 0.0, 9.81) True\ntap True False\n[4.9, 0.0, 8.5] 30.0 0.0\n"


def test_tones_take_time(output: Output) -> None:
    source = """
from time import monotonic
import music
from music import *
from oxosim._native import testing

start = monotonic()
playTone("c:3", 20)
playSong([440, "g", " c#"], 10)
beep(1)
print(monotonic() - start >= 0.29, testing.tone())
for name in music.__all__:
    if name.isupper():
        playSong(getattr(music, name), 0)
"""
    assert output(source) == "True None\n"


@pytest.mark.parametrize(
    ("call", "error"),
    [
        ("dot(0, 0, (256, 0, 0))", "ValueError: color components must be in 0..255"),
        ("dot(0, 0, (1, 2))", "ValueError: a color needs 3 components"),
        ("dot(0, 0, 'red')", "TypeError"),
        ("setFrame(9)", "ValueError: frame number must be in 0..8, got 9"),
        ("line(0, 0, 8, 1, RED)", "ValueError: direction must be in 0..7, got 8"),
        ("setOrigin(1)", "TypeError: expected x and y, or a point"),
        ("dim(0.5)", "ValueError: the dim factor must be at least 1"),
        ("bigTextScroll('a', speed=13)", "ValueError: speed must be in 1..12, got 13"),
        ("sleep(-1)", "ValueError"),
        ("Button(6)", "ValueError: button must be in 0..5, got 6"),
        ("playTone('x', 1)", 'ValueError: unknown note "x"'),
        ("Snake(size=0)", "ValueError: a snake needs at least a head"),
        ("makeSnake(size=0)", "ValueError: a snake needs at least a head"),
        ("forward()", "RuntimeError: there is no snake yet"),
    ],
)
def test_rejects_invalid_arguments(call: str, error: str, run: Run) -> None:
    source = f"""
from oxosnake import Snake, forward, makeSnake
from oxobutton import Button
from music import playTone
from oxocardext import *
{call}
"""
    result = run(source)
    assert result.returncode == 1
    assert any(line.startswith(error) for line in result.stderr.splitlines()), result.stderr
