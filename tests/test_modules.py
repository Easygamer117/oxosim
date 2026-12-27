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
import inspect
from pathlib import Path
import {module}

stub = ast.parse(Path({module}.__file__).with_suffix(".pyi").read_text(encoding="utf-8"))
for node in stub.body:
    if isinstance(node, ast.Assign) and ast.unparse(node.targets[0]) == "__all__":
        print(sorted(ast.literal_eval(node.value)) == sorted({module}.__all__))
print(inspect.getdoc({module}) == ast.get_docstring(stub))
"""
    assert output(source) == "True\nTrue\n"


@pytest.mark.parametrize("module", MODULES)
def test_everything_has_documentation(module: str, output: Output) -> None:
    """Editors show the one of the stubs, `help` only knows the summary."""
    source = f"""
import ast
from pathlib import Path
import {module}


def check(body, owner, prefix):
    for node, following in zip(body, [*body[1:], None]):
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            name, doc = node.name, ast.get_docstring(node) or ""
            if name not in ("__init__", "sleep"):
                summary = (getattr(owner, name).__doc__ or "").strip()
                if doc.split("\\n")[0] != summary:
                    print(prefix + name, "has another summary:", summary)
            if isinstance(node, ast.ClassDef):
                check(node.body, getattr(owner, name), name + ".")
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            name = ast.unparse(node.targets[0] if isinstance(node, ast.Assign) else node.target)
            value = following.value if isinstance(following, ast.Expr) else None
            doc = name == "__all__" or getattr(value, "value", "")
        else:
            continue
        if not doc:
            print(prefix + name, "has no documentation")


stub = ast.parse(Path({module}.__file__).with_suffix(".pyi").read_text(encoding="utf-8"))
check(stub.body, {module}, "")
"""
    assert output(source) == ""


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
(5, 6, 6) (128, 0, 0) 658188
(0, 0) (10, 11, 12) 24 24
[(1, 1, 2), (0, 0, 128)]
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
    assert output(source) == "(0, 0, 0)\n(128, 0, 0)\n(6, 0, 0) (255, 0, 0)\n"


def test_only_waits_if_the_program_wants_it(output: Output) -> None:
    """The original modules wait 0.01 s in all of these functions."""
    source = """
import time

time.sleep = lambda seconds: print("waits", seconds)

import oxosnake
from oxoaccelerometer import Accelerometer
from oxobutton import *
from oxocardext import *

clear()
dot(0, 0, RED)
fillCircle(3, 3, 2, BLUE)
insertBigChar("a")
display(12)
bigTextScroll("a")
repaint()
button = Button(BUTTON_L1)
sensor = Accelerometer.create()
print(button.isPressed(), button.wasPressed(), sensor.wasClicked())
oxosnake.makeSnake(speed=100)
oxosnake.forward(3)
oxosnake.setPos(1, 1)
oxosnake.repaint()
oxosnake.setSpeed(50)
oxosnake.forward()
"""
    assert output(source) == "False False False\nwaits 0.5\n"


def test_texts(output: Output) -> None:
    source = """
from oxocard import *
from oxosim._native import testing


def show() -> None:
    print("\\n".join("".join(".#"[any(led)] for led in row) for row in testing.frame()))


display(-1.5)
show()
enableRepaint(False)
insertBigChar(1)
bigTextScroll("7", speed=99)
show()
"""
    expected = """\
........
.#......
##......
.#......
.#......
###.....
........
###.....
######..
##..##..
....##..
...##...
..##....
..##....
..##....
........
"""
    assert output(source) == expected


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

makeSnake(speed=100, pos=(1, 4))
penDown()
forward(2)
right(90)
forward()
print(getPos(), getHeading(), getSize())
growTail()
print(getSize())
forward(3)
print(getPos(), intersect(), headInPlayground())
forward(5)
print(headInPlayground(), inPlayground())
hide()
frame = testing.frame()
print(frame[4][1], frame[2][1], frame[0][0])
makeSnake(penColor=RED)
print(getPos(), getSize(), getHeading())
"""
    expected = """\
(2, 2) 90 4
5
(5, 2) False True
False True
(0, 0, 128) (0, 0, 128) (0, 0, 0)
Illegal named parameter 'penColor' ignored
(1, 4) 4 0
"""
    assert output(source) == expected


def test_snakes_can_be_extended(output: Output) -> None:
    source = """
from oxosnake import *
from oxosim._native import testing


class Py(Snake):
    def __init__(self, color: Color) -> None:
        Snake.__init__(self, headColor=color, tailColor=reduceBrightness(color, 2), speed=100)
        self.steps = 0

    def step(self) -> None:
        self.forward()
        self.right(45)
        self.steps += 1


a = Py(RED)
b = Py(YELLOW)
print(inTouch(a, b), inTouch(a, a), a.hidden())
a.step()
a.setPos((7, 7))
a.setHeadColor(1, 2, 3)
print(a.getPos(), b.getPos(), inTouch(a, b), a.steps)
print(testing.frame()[7][7], testing.frame()[5][1])
a.setX(1)
a.setY(4)
print(inTouch(a, b))
a.hide()
print(inTouch(a, b), a.hidden())
"""
    expected = """\
True True False
(7, 7) (1, 4) False 1
(1, 1, 2) (64, 64, 0)
True
False True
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
later((testing.press, BUTTON_L1), (testing.press, BUTTON_L3), (testing.release, BUTTON_L3))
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
    if len(steps) == 100:
        print(steps == sorted(steps), steps[-1] > steps[0])
        raise SystemExit


def click() -> None:
    while True:
        count = len(steps)
        testing.press(BUTTON_L1)
        testing.release(BUTTON_L1)
        while len(steps) == count:
            pass


enableRepaint(False)
makeSnake(speed=100, heading=90)
Button(BUTTON_L1, on_click)
Thread(target=click, daemon=True).start()
forward(2_000_000_000)
"""
    assert output(source) == "True True\n"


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
later(*[(testing.press, 0), (testing.release, 0)] * 2)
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
    print(sensor.getValues(), sensor.getRoll(), sensor.getPitch())
    testing.set_tilt(0, -20)
    print(sensor.getValues(), sensor.getRoll(), sensor.getPitch())
    raise SystemExit


Accelerometer.create(lambda: print("replaced"))
sensor = Accelerometer.create(on_tap)
print(sensor.getValues(), sensor is Accelerometer.create(on_tap))
later((testing.set_tilt, 30, 0), (testing.tap,))
while True:
    sleep(1)
"""
    expected = """\
(0.0, 0.0, 9.81) True
tap True False
(4.9, 0.0, 8.5) 30 0
(0.0, 3.36, 9.22) 0 -20
"""
    assert output(source) == expected


def test_tones_take_time(output: Output) -> None:
    source = """
from time import monotonic
import music
from music import *
from oxosim._native import testing

start = monotonic()
playTone("c:3", 20)
playSong([440, "g", "c#"], 10)
beep(1)
print(monotonic() - start >= 0.29, testing.tone())
for name in music.__all__:
    if name.isupper():
        playSong(getattr(music, name), 0)
switchOff()
"""
    assert output(source) == "True None\n"


@pytest.mark.parametrize(
    ("call", "error"),
    [
        ("dot(0, 0, (256, 0, 0))", "ValueError: color components must be in 0..255"),
        ("dot(0, 0, (1, 2))", "ValueError: a color needs 3 components"),
        ("dot(0, 0, 'red')", "TypeError"),
        ("setFrame(9)", "ValueError: frame number must be in 0..8, got 9"),
        ("setOrigin(1)", "TypeError: expected x and y, or a point"),
        ("dim(0.5)", "ValueError: the dim factor must be at least 1"),
        ("bigTextScroll('Zürich')", "ValueError: the large font of the board has no 'ü'"),
        ("insertBigChar('ab')", 'ValueError: expected a single character, got "ab"'),
        ("insertBigChar(1.5)", "TypeError: expected a character or a digit"),
        ("sleep(-1)", "ValueError"),
        ("Button(6)", "ValueError: 6 is not a button, use a constant such as BUTTON_L1"),
        ("Accelerometer()", "TypeError: use Accelerometer.create() to get the accelerometer"),
        ("playTone('x', 1)", 'ValueError: unknown note "x"'),
        ("Snake('Monty')", "TypeError"),
        ("forward()", "RuntimeError: there is no snake yet"),
    ],
)
def test_rejects_invalid_arguments(call: str, error: str, run: Run) -> None:
    source = f"""
from oxosnake import Snake, forward
from oxoaccelerometer import Accelerometer
from oxobutton import Button
from music import playTone
from oxocardext import *
{call}
"""
    result = run(source)
    assert result.returncode == 1
    assert any(line.startswith(error) for line in result.stderr.splitlines()), result.stderr


def test_old_names_still_work(output: Output) -> None:
    """The board never had them, but the documentation and older versions of oxosim did."""
    source = """
from oxoaccelerometer import Accel
from oxocard import reduce
from oxosnake import *

a, b = Snake(), Snake()
makeSnake(hidden=True)
print(isInTouch(a, b), a.isHidden(), isHidden(), reduce(RED, 2), Accel.create().get())
"""
    assert output(source) == "True False True (127, 0, 0) (0.0, 0.0, 9.81)\n"


def test_only_the_last_object_for_a_button_reacts(output: Output) -> None:
    source = """
from oxobutton import *
from oxosim._native import testing

first = Button(BUTTON_R1, lambda pin: print("first", pin))
second = Button(BUTTON_R1, lambda pin: print("second", pin))
testing.press(BUTTON_R1)
print(first.isPressed(), first.wasPressed(), second.wasPressed(), second.wasPressed())
testing.release(BUTTON_R1)
"""
    assert output(source) == "True False True False\nsecond 14\n"
