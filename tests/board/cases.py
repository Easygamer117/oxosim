"""What programs do on the board and in oxosim, to compare both.

Prints what oxosim does. `record.py` runs the same cases with the original modules.

The deliberate differences are missing here: `clearFrame`, the module function `getSize`,
`Snake.spot`, functions without a snake, invalid values, `dispose`, circles with a negative
radius, buttons that change within 0.2 s, `trigger_level` and `click_config`.
"""

import io
import json
import string
import time
from collections.abc import Callable, Iterable, Sequence
from contextlib import redirect_stdout
from itertools import product
from typing import Protocol

Color = tuple[int, int, int]

BLACK = (0, 0, 0)
LETTERS = string.ascii_letters + string.digits + "+-*/=%&$@!?<>"


class Board(Protocol):
    """Takes the place of the person holding the board. Pins are the ones of the buttons."""

    def frame(self) -> Sequence[Sequence[Color]]: ...
    def frames(self) -> Sequence[Sequence[Sequence[Color]]]: ...
    def tone(self) -> float | None: ...
    def press(self, pin: int, /) -> None: ...
    def release(self, pin: int, /) -> None: ...
    def tap(self) -> None: ...
    def set_tilt(self, roll: float, pitch: float, /) -> None: ...


class Recorder:
    """Writes down what each case shows, and for how long.

    A step such as `0.5 ........ ........` is a pause of half a second, with what the LEDs
    show meanwhile. The LEDs are missing if they are the same as before. The pause is 0
    for what oxosim only shows for a moment, because the board always waits in between.
    """

    board: Board

    def __init__(self) -> None:
        self.cases: dict[str, dict[str, object]] = {}
        self.prepare: Callable[[], object] = lambda: None
        self.recording = False
        self.letters: dict[Color, str] = {}
        self.steps: list[str] = []
        self.shown = ""

    def sleep(self, seconds: float) -> None:
        if self.recording and seconds > 0:
            self.pause(seconds, self.board.tone())

    def pause(self, seconds: float, tone: float | None) -> None:
        step = f"{round(seconds, 4):g}"
        self.step(step if tone is None else f"{step} {tone:g}Hz")

    def catch_up(self) -> None:
        for frame in map(self.draw, self.board.frames()):
            if frame != self.shown:
                self.steps.append(f"0 {frame}")
                self.shown = frame

    def step(self, step: str) -> None:
        self.catch_up()
        frame = self.draw(self.board.frame())
        self.steps.append(step if frame == self.shown else f"{step} {frame}")
        self.shown = frame

    def draw(self, rows: Iterable[Iterable[Color]]) -> str:
        return " ".join("".join(self.letter(tuple(color)) for color in row) for row in rows)

    def letter(self, color: Color) -> str:
        if color not in self.letters:
            self.letters[color] = LETTERS[len(self.letters) - 1]
        return self.letters[color]

    def __call__(
        self,
        name: str,
        action: Callable[[], object],
        canvas: bool = False,
        tolerance: float | None = None,
    ) -> None:
        assert name not in self.cases, name
        case = self.cases[name] = {}
        self.letters = {BLACK: "."}
        self.steps = []
        self.shown = self.draw([[BLACK] * 8] * 8)
        output = io.StringIO()
        try:
            self.prepare()
            self.board.frames()
            self.recording = True
            with redirect_stdout(output):
                result = action()
            self.recording = False
            self.catch_up()
            if self.draw(self.board.frame()) != self.shown:
                self.step("end")
            if tolerance is not None:
                case |= {"tolerance": tolerance, "returns": result}
            elif result is not None:
                case["returns"] = repr(result)
            if canvas:
                case["canvas"] = self.draw(
                    [ext.intToRGB(color) for color in row] for row in ext.getArray()
                ).split(" ")
        except Exception as error:
            case["raises"] = f"{type(error).__name__}: {error}"
        finally:
            self.recording = False
        if output.getvalue():
            case["prints"] = output.getvalue()
        if self.steps:
            case["steps"] = self.steps
        if len(self.letters) > 1:
            colors = [f"{letter}={bytes(color).hex()}" for color, letter in self.letters.items()]
            case["colors"] = " ".join(colors[1:])


case = Recorder()
time.sleep = case.sleep

# The modules have to use the function above.
import music  # noqa: E402
import oxoaccelerometer as accelerometer  # noqa: E402
import oxobutton as buttons  # noqa: E402
import oxocard as card  # noqa: E402
import oxocardext as ext  # noqa: E402
import oxosnake as snake  # noqa: E402

RED = (200, 10, 0)
BLUE = (0, 0, 90)
COLORS = "RED GREEN BLUE WHITE YELLOW CYAN MAGENTA BLACK BASE_COLORS".split()
DRAWING = """
    bigTextScroll clear dim display dispose dot enableRepaint getArray getColor getColorInt
    getOrigin getRandomColor getRandomPos image insertBigChar intToRGB reduceBrightness
    repaint rgbToInt setOrigin sleep smallTextScroll
""".split()
SHAPES = """
    arrow circle clearFrame clearWindow fillCircle fillRectangle line rectangle rotate setFrame
    translate
""".split()
STEERING = """
    clean dim dispose dot enableRepaint forward getHeading getName getPos getSize getX getY
    growTail headInPlayground hidden hide inPlayground intersect left penDown penUp repaint
    right setBgColor setHeadColor setHeading setName setPenColor setPos setSpeed setTailColor
    setX setY shortenTail show spot
""".split()
SONGS = """
    BIRTHDAY BOOGYWOODY DADADADUM ENTERTAINER JUMP_DOWN JUMP_UP POWER_DOWN POWER_UP PRELUDE
    PUNCHLINE RINGTONE WEDDING
""".split()
NOTES = """
    r C C# D D# E F F# G G# A A# H c c# d d# e f f# g g# a a# h
    c2 c2# d2 d2# e2 f2 f2# g2 g2# a2 a2# h2 c3
""".split()


def missing(owner: object, names: Iterable[str]) -> list[str]:
    return [name for name in names if not hasattr(owner, name)]


def ignore(*results: object) -> None:
    """Python runs everything that is an argument, one after another."""


def sequence(*actions: Callable[[], object]) -> list[object]:
    """Runs the actions, and returns what is not `None`."""
    return [result for action in actions if (result := action()) is not None]


def names() -> None:
    shared = ["getRandomColor", "getRandomPos", "intToRGB", "reduceBrightness", "rgbToInt"]
    case("names oxocard", lambda: missing(card, [*COLORS, *DRAWING]))
    case("names oxocardext", lambda: missing(ext, [*COLORS, *DRAWING, *SHAPES]))
    case("names oxosnake", lambda: missing(snake, [*COLORS, *shared, *STEERING, "makeSnake"]))
    case("names oxosnake.Snake", lambda: missing(snake.Snake, [*STEERING, "rgbToInt", "intToRGB"]))
    tones = ["beep", "playSong", "playTone", "switchOff"]
    case("names music", lambda: missing(music, [*SONGS, *tones]))
    for module in (card, ext, snake):
        name = module.__name__.rpartition(".")[2]
        case(f"colors {name}", lambda: {name: getattr(module, name) for name in COLORS})
    case("only oxocardext has shapes", lambda: missing(card, SHAPES))


def reset_canvas() -> None:
    ext.enableRepaint(True)
    ext.setOrigin(8, 8)
    ext.dim(1)
    ext.clear()


def one_by_one(draw: Callable[..., object], arguments: Iterable[Sequence[object]]) -> None:
    for args in arguments:
        ext.clear()
        draw(*args)


def shapes() -> None:
    """Something without symmetry, which also reaches out of the window"""
    ext.fillRectangle(0, 0, 5, 2, RED)
    ext.dot(6, 6, BLUE)
    ext.line(-5, 2, 7, 6, (1, 2, 3))
    ext.dot(10, 1, (9, 9, 9))


def drawing() -> None:
    case.prepare = reset_canvas
    case("dot", lambda: ignore(ext.dot(0, 0, RED), ext.dot(7, 7, BLUE), ext.dot(3, 4, [1, 2, 3])))
    case("dot with a color number", lambda: ext.dot(2, 1, 0x0A0B0C))
    outside = [(8, 0, RED), (-1, 3, RED), (99, 0, RED)]
    case("dot outside", lambda: ignore([ext.dot(*dot) for dot in outside]), True)

    for dir in [*range(16), -1, -3]:
        arguments = [(3, 3, dir, length, RED) for length in (1, 2, 3, 5, 9)]
        case(f"line {dir}", lambda: one_by_one(ext.line, arguments))
        case(f"arrow {dir}", lambda: one_by_one(ext.arrow, arguments))
    for draw in (ext.line, ext.arrow):
        name = draw.__name__
        action = lambda: ignore([draw(3, 3, 1, size, RED) for size in (0, -2)])
        case(f"{name} without a length", action)
        case(f"{name} from outside", lambda: draw(-7, 6, 1, 12, RED), True)
        case(f"{name} over everything", lambda: draw(-20, -22, 7, 50, RED), True)

    for radius in range(13):
        case(f"circle {radius}", lambda: ext.circle(3, 3, radius, RED), radius > 3)
        case(f"fillCircle {radius}", lambda: ext.fillCircle(3, 3, radius, RED), radius > 3)
    for x, y, radius in [(0, 7, 4), (-6, 3, 6), (13, -7, 9), (-30, 0, 25)]:
        case(f"circle {radius} at {x}, {y}", lambda: ext.circle(x, y, radius, RED), True)
        case(f"fillCircle {radius} at {x}, {y}", lambda: ext.fillCircle(x, y, radius, RED), True)

    for width in (-2, 0, 1, 2, 5):
        arguments = [(2, 3, width, height, RED) for height in (-2, 0, 1, 2, 4)]
        case(f"rectangle {width} wide", lambda: one_by_one(ext.rectangle, arguments))
        case(f"fillRectangle {width} wide", lambda: one_by_one(ext.fillRectangle, arguments))
    case("rectangle partly outside", lambda: ext.rectangle(-10, 4, 15, 30, RED), True)
    case("fillRectangle partly outside", lambda: ext.fillRectangle(-10, 4, 15, 30, RED), True)

    case("clear", lambda: ignore(shapes(), ext.clear()), True)
    case("clear with a color", lambda: ext.clear(RED), True)
    case("clear with a color number", lambda: ext.clear(0x010203))
    case("clearWindow", lambda: ignore(ext.clear(RED), ext.clearWindow()), True)
    case("clearWindow with a color", lambda: ext.clearWindow(RED), True)
    for origin in [(0, 0), (3, 5), (16, 16)]:
        action = lambda: ignore(ext.setOrigin(*origin), ext.clearWindow(RED))
        case(f"clearWindow at {origin}", action, True)
    transformations()
    windows()
    reading()
    keywords()


def transformations() -> None:
    # Without angles where positions are exactly between two pixels, except for quarter
    # turns: There, the result depends on the last digit of the sine.
    for angle in (0, 10, 25, 45, 70, 90, 125, 180, 200, 270, -35, -90, 360, 400, 12.5):
        case(f"rotate {angle}", lambda: ignore(shapes(), ext.rotate(3, 3, angle)), True)
    for x, y in [(0, 0), (3.5, 3.5), (7, 2), (-4, 10), (2.25, 5.75)]:
        for angle in (20, 90, 180, -100):
            action = lambda: ignore(shapes(), ext.rotate(x, y, angle))
            case(f"rotate {angle} around {x}, {y}", action, True)
    case("rotate twice", lambda: ignore(shapes(), ext.rotate(3, 3, 40), ext.rotate(3, 3, 40)), True)
    for vector in [(0, 0), (2, -3), (-5, 9), (30, 0), [1, 1]]:
        action = lambda: ignore(shapes(), ext.translate(vector))
        case(f"translate {tuple(vector)}, {type(vector).__name__}", action, True)


def windows() -> None:
    def frames() -> list[tuple[int, int]]:
        origins = []
        for number in range(9):
            ext.setFrame(number)
            ext.dot(number % 5, number % 7, (10 * number + 5, 0, 0))
            origins.append(ext.getOrigin())
        return origins

    case("setFrame", frames, True)
    for origin in [(0, 0), (-3, 4), (20, 20), (30, 0), (-8, -8), (5, 9)]:
        action = lambda: sequence(
            lambda: ext.clear(BLUE),
            lambda: ext.setOrigin(*origin),
            ext.getOrigin,
            lambda: ext.dot(4, 1, RED),
            lambda: ext.dot(0, 0, RED),
            lambda: ext.getColor(4, 1),
            lambda: ext.getColorInt(0, 0),
        )
        case(f"setOrigin {origin}", action, True)

    def without_repaint() -> None:
        ext.enableRepaint(False)
        ext.dot(0, 0, RED)
        shapes()
        ext.setOrigin(7, 7)
        ext.sleep(1)
        ext.repaint()
        ext.sleep(1)
        ext.dim(20)
        ext.sleep(1)
        ext.enableRepaint(True)
        ext.sleep(1)
        ext.dot(5, 5, BLUE)

    case("enableRepaint", without_repaint)
    case("repaint", lambda: ignore(ext.repaint(), ext.repaint()))
    case("sleep", lambda: ignore(ext.sleep(0.25), ext.sleep(2)))

    for factor in (1, 1.5, 2, 3, 7, 20, 300):
        for start in (0, 32):
            ramp = [[(8 * y + x + start, 95 + y, 255 - 3 * x) for x in range(8)] for y in range(8)]
            action = lambda: ignore(ext.dim(factor), ext.image(ramp))
            case(f"dim {factor}, colors {start}", action)
    values = [0, 1, 2, 3, 4, 5, 39, 40, 41, 59, 60, 61, 127, 128, 254, 255]
    row = [(value, 0, 0) for value in values]
    for factor in (1, 2, 20):
        action = lambda: ignore(ext.dim(factor), ext.image([row[:8], row[8:]]))
        case(f"dim {factor}, edges", action)


def reading() -> None:
    def positions() -> list[object]:
        shapes()
        places = [(0, 0), (6, 6), (7, 7), (-5, 2), (10, 1), (99, 0), (-9, 0), (0, 16)]
        return [(ext.getColor(x, y), ext.getColorInt(x, y)) for x, y in places]

    def array() -> tuple[object, ...]:
        ext.dot(1, 0, RED)
        rows = ext.getArray()
        return type(rows), len(rows), type(rows[0]), len(rows[0]), rows[8][8:12]

    def restored() -> None:
        shapes()
        ext.setOrigin(0, 0)
        rows = ext.getArray()
        ext.clear()
        ext.image(rows)

    case("getColor and getColorInt", positions)
    case("getArray", array)
    case("getArray and image", restored, True)
    case("image", lambda: ext.image(((RED, BLUE, 5), (0xFF0000, BLACK, [1, 2, 3]))))
    large = [[RED if (x + y) % 3 else BLUE for x in range(20)] for y in range(18)]
    case("image outside", lambda: ext.image(large), True)

    colors = [RED, BLUE, BLACK, (255, 255, 255), (1, 2, 3)]
    for name in ("oxocard", "oxosnake"):
        module = {"oxocard": card, "oxosnake": snake}[name]
        action = lambda: [
            tuple(module.reduceBrightness(color, divider))
            for color, divider in product([*colors, 0x0A0B0C], (1, 2, 3, 7, 300, 2.5))
        ]
        case(f"reduceBrightness {name}", action)
        case(f"rgbToInt {name}", lambda: [module.rgbToInt(color) for color in [*colors, 77]])
        numbers = [0, 1, 0xFFFFFF, 0x0A0B0C, 0xFF00]
        case(f"intToRGB {name}", lambda: [module.intToRGB(number) for number in numbers])
        case(f"getRandomPos {name}", lambda: sorted(module.getRandomPos() for _ in range(64)))
        action = lambda: [sorted(module.getRandomColor() for _ in range(7)) for _ in range(2)]
        case(f"getRandomColor {name}", action)


def keywords() -> None:
    position = {"x": 2, "y": 3}
    center = {"xcenter": 3, "ycenter": 2}
    corner = {"ulx": 1, "uly": 2, "w": 3, "h": 4}
    actions = {
        "dot": lambda: ext.dot(**position, color=RED),
        "line": lambda: ext.line(**position, dir=1, length=2, color=RED),
        "arrow": lambda: ext.arrow(**position, dir=1, length=2, color=RED),
        "rectangle": lambda: ext.rectangle(**corner, color=RED),
        "fillRectangle": lambda: ext.fillRectangle(**corner, color=RED),
        "circle": lambda: ext.circle(**center, r=2, color=RED),
        "fillCircle": lambda: ext.fillCircle(**center, r=2, color=RED),
        "rotate": lambda: ignore(shapes(), ext.rotate(centerx=1, centery=2, angle=90)),
        "translate": lambda: ignore(shapes(), ext.translate(vector=(1, 0))),
        "setFrame": lambda: ext.setFrame(frameNumber=0),
        "dim": lambda: ignore(ext.dot(0, 0, RED), ext.dim(dimFactor=5)),
        "image": lambda: ext.image(matrix=[[RED]]),
        "enableRepaint": lambda: ignore(ext.enableRepaint(enable=False), ext.dot(1, 1, RED)),
        "insertBigChar": lambda: ext.insertBigChar(char="A", charColor=RED, bgColor=BLUE),
        "display": lambda: ext.display(chars="A", charColor=RED, bgColor=BLUE),
        "bigTextScroll": lambda: ext.bigTextScroll(
            text="AB", textColor=RED, bgColor=BLUE, speed=9
        ),
        "smallTextScroll": lambda: ext.smallTextScroll(
            text="ABCD", textColor=RED, bgColor=BLUE, speed=9
        ),
        "reduceBrightness": lambda: tuple(ext.reduceBrightness(color=RED, divider=2)),
        "rgbToInt": lambda: ext.rgbToInt(c=RED),
        "intToRGB": lambda: ext.intToRGB(c=5),
    }
    for name, action in actions.items():
        case(f"keywords {name}", action)


def texts() -> None:
    case.prepare = reset_canvas
    characters = [chr(code) for code in range(32, 128)]
    for start in range(0, len(characters), 12):
        group = characters[start : start + 12]
        name = f"insertBigChar {group[0]!r} to {group[-1]!r}"
        case(name, lambda: ignore([ext.insertBigChar(char, RED, BLUE) for char in group]))
    pairs = [chr(code) + chr(code + 1) for code in range(32, 128, 2)]
    for start in range(0, len(pairs), 12):
        group = pairs[start : start + 12]
        name = f"display {group[0]!r} to {group[-1]!r}"
        case(name, lambda: ignore([ext.display(chars, RED, BLUE) for chars in group]))
    case("insertBigChar with a number", lambda: ext.insertBigChar(5))
    values = [0, 5, 42, -7, -42, 123, -123, 3.7, -3.7, -0.5, "A", "ABC", "a", "", "-5", "ä", " 7"]
    for value in values:
        case(f"display {value!r}", lambda: ext.display(value))
    case("display with a color number", lambda: ext.display(-12, 0x0A0000, 0x000005))
    case("display at another origin", lambda: ignore(ext.setOrigin(5, 9), ext.display("AB")), True)

    for scroll in (ext.bigTextScroll, ext.smallTextScroll):
        name = scroll.__name__
        for text in ("", "H", "Hi", "Hey", "Hey!", "abcde", "a-1 =7"):
            case(f"{name} {text!r}", lambda: scroll(text, RED, BLUE))
        case(f"{name} with defaults", lambda: scroll("Oxo"), True)
        for speed in (-5, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13):
            text = "1!" if scroll == ext.bigTextScroll else "1+1!"
            case(f"{name}, speed {speed}", lambda: scroll(text, RED, BLACK, speed))

        def without_repaint() -> None:
            ext.enableRepaint(False)
            ext.setOrigin(7, 8)
            scroll("12 3", RED, BLUE, 12)
            ext.dot(0, 0, 0xFFFFFF)
            ext.sleep(1)
            ext.repaint()

        case(f"{name} without repaint", without_repaint, True)


snakes: list[snake.Snake] = []
made = False


def reset_snakes() -> None:
    """Snakes exist forever, but they can become invisible."""
    snake.enableRepaint(True)
    for old in [snake, *snakes] if made else snakes:
        old.penUp()
        old.hide()
        old.clean()
        old.setPos(100, 100)
        old.setPenColor(0, 0, 255)
        old.setBgColor(BLACK)
        old.dim(1)
    snakes.clear()


def make(**options: object) -> None:
    global made
    snake.makeSnake(**options)
    made = True


def create(**options: object) -> snake.Snake:
    snakes.append(snake.Snake(**options))
    return snakes[-1]


def traces() -> None:
    def trace() -> None:
        make(pos=(1, 1), heading=90, speed=100)
        snake.penDown()
        snake.forward(3)
        snake.right(90)
        snake.forward(2)
        snake.penUp()
        snake.forward()
        snake.hide()

    def pen_down_from_the_start() -> None:
        make(pos=(1, 1), heading=90, speed=100, penDown=True)
        snake.hide()
        snake.forward(2)

    def crossing() -> None:
        make(pos=(3, 3), heading=90, speed=100, penDown=True, size=1)
        snake.forward(2)
        snake.setPenColor(0, 40, 0)
        snake.right(180)
        snake.forward()
        snake.hide()
        snake.penUp()
        snake.show()
        snake.setPos(7, 7)

    def jumps() -> None:
        make(pos=(3, 3), speed=100, size=2)
        snake.penDown()
        snake.setPos(6, 6)
        snake.setPos(-1, 6)
        snake.setX(5)
        snake.setY(1)
        snake.setPenColor(RED)
        snake.setPos((5, 1))
        snake.hide()

    def outside() -> None:
        make(pos=(6, 4), heading=90, speed=100, penDown=True)
        snake.forward(4)
        snake.right(180)
        snake.forward(3)
        snake.hide()

    def clean() -> None:
        make(pos=(1, 1), heading=90, speed=100, penDown=True)
        snake.forward(3)
        snake.clean()
        snake.hide()
        snake.penUp()
        snake.clean()

    def clean_one_of_two() -> None:
        first = create(pos=(1, 1), heading=90, speed=100, penDown=True, size=1)
        second = create(pos=(1, 3), heading=90, speed=100, penDown=True, size=1)
        first.forward(3)
        second.forward(3)
        first.clean()

    def shared_pen_color() -> None:
        first = create(pos=(1, 1), heading=90, speed=100, penDown=True, size=1)
        second = create(pos=(1, 3), heading=90, speed=100, penDown=True, size=1)
        first.setPenColor(RED)
        second.forward(2)
        first.forward(2)
        create(pos=(1, 6), traceColor=(1, 2, 3))
        second.forward(2)

    def background() -> None:
        make(size=2)
        snake.setBgColor(1, 2, 3)
        snake.setBgColor(RED)
        create(bgColor=BLUE, pos=(5, 5))
        snakes[-1].setBgColor([4, 5, 6])

    case("trace", trace)
    case("trace with penDown=True", pen_down_from_the_start)
    case("trace that crosses itself", crossing)
    case("trace of jumps", jumps)
    case("trace outside", outside)
    case("clean", clean)
    case("clean one of two snakes", clean_one_of_two)
    case("pen color of all snakes", shared_pen_color)
    case("setBgColor", background)


def moving() -> None:
    def state(owner: object) -> list[object]:
        getters = "Name Pos X Y Heading".split()
        questions = "hidden intersect inPlayground headInPlayground".split()
        names = [*(f"get{name}" for name in getters), *questions]
        return [getattr(owner, name)() for name in names]

    options: list[dict[str, object]] = [
        {},
        {"name": "Kaa", "size": 1},
        {"size": 7, "pos": [3, 0], "heading": 180},
        {"size": 0},
        {"size": -3, "pos": (7, 7)},
        {"headColor": RED, "tailColor": BLUE},
        {"headColor": 0xFF, "tailColor": 0x0A0B0C},
        {"hidden": True},
        {"hidden": 0, "penDown": 0},
        {"dim": 20},
        {"dim": 2.5},
        {"dim": 0},
        {"dim": 0.5, "pos": (9, 4), "heading": 90},
        {"bgColor": (0, 5, 0), "traceColor": RED, "penDown": True},
        {"pos": (-5, 3)},
        {"penColor": RED},
        {"color": RED, "Size": 2, "size": 2},
    ]
    for number, given in enumerate(options):
        text = ", ".join(f"{name}={value}" for name, value in given.items())

        def make_and_move() -> list[object]:
            make(**given)
            before = state(snake)
            snake.forward()
            return before + state(snake)

        def create_and_move() -> list[object]:
            monty = create(**given)
            before = [*state(monty), monty.getSize()]
            monty.forward()
            return [*before, *state(monty)]

        case(f"makeSnake({text})", make_and_move)
        case(f"Snake({text})", create_and_move)
    for heading in (*range(45, 360, 45), 22, 23, 30.7, -45, 337, 338, 400):
        action = lambda: (create(size=3, pos=(3, 3), heading=heading), snakes[-1].getHeading())[1]
        case(f"Snake(heading={heading})", action)

    for speed in (-5, 0, 1, 10, 25, 50, 75, 90, 98, 99, 100, 101, 110, 120):
        action = lambda: create(speed=speed).forward(2)
        case(f"Snake(speed={speed})", action)
        action = lambda: ignore(make(), snake.setSpeed(speed), snake.forward())
        case(f"setSpeed({speed})", action)

    def without_repaint() -> None:
        make(speed=60)
        snake.enableRepaint(False)
        snake.forward()
        snake.forward(3)
        snake.setHeadColor(BLUE)
        snake.repaint()
        snake.sleep(1)
        snake.setSpeed(100)
        snake.forward(2)
        snake.enableRepaint(True)
        snake.sleep(1)
        snake.left(90)
        snake.sleep(1)
        snake.setTailColor(BLUE)

    case("forward without repaint", without_repaint)
    case("forward 0", lambda: ignore(make(), snake.forward(0)))
    case("forward 3", lambda: ignore(make(), snake.forward(3)))

    headings = [0, 1, 20, 22, 22.9, 23, 45, 67, 68, 90, 112, 113, 180, 270, 337, 338, 359, 360]
    for heading in [*headings, 720, 1000, 30.7, -1, -22, -23, -30.7, -45, -90, -400]:

        def step() -> list[object]:
            monty = create(pos=(3, 3), speed=100, hidden=True)
            monty.setHeading(heading)
            monty.forward()
            return [monty.getHeading(), monty.getPos()]

        case(f"setHeading {heading}", step)

    def turns(name: str, angles: Sequence[float]) -> list[object]:
        monty = create(pos=(3, 3), speed=100, hidden=True)
        results: list[object] = []
        for angle in angles:
            getattr(monty, name)(angle)
            monty.forward()
            results.append((monty.getHeading(), monty.getPos()))
        return results

    for name in ("left", "right"):
        for angles in [(45, 90, 180, 360), (30, 30, 30), (-45, -100), (22.9, 22.9), (-0.9, 700)]:
            case(f"{name} {angles}", lambda: turns(name, angles))

    def positions() -> list[object]:
        make(size=2)
        snake.setPos(5, 3)
        snake.setPos((2, 2))
        snake.setPos([4, 4])
        snake.setX(6)
        snake.setY(-1)
        return [snake.getPos(), snake.getX(), snake.getY()]

    def colors() -> None:
        make()
        snake.setHeadColor(RED)
        snake.setHeadColor(1, 2, 3)
        snake.setTailColor([9, 9, 9])
        snake.setTailColor(4, 5, 6)
        snake.dim(5)
        snake.dim(0.1)

    def tail() -> list[int]:
        monty = create(size=2, speed=100)
        sizes = []
        for action in (monty.growTail, monty.growTail, monty.forward, monty.shortenTail):
            action()
            sizes.append(monty.getSize())
        monty.forward(2)
        for _ in range(4):
            monty.shortenTail()
            sizes.append(monty.getSize())
        return sizes

    def tail_of_a_jump() -> None:
        monty = create(size=2)
        monty.growTail()
        monty.setPos(-5, -3)

    def bite() -> list[bool]:
        monty = create(size=5, speed=100, pos=(3, 3))
        bites = []
        for _ in range(4):
            monty.right(90)
            monty.forward()
            bites.append(monty.intersect())
        return bites

    def edge() -> list[object]:
        monty = create(size=2, speed=100, pos=(1, 1))
        results = []
        for _ in range(5):
            monty.forward()
            results.append((monty.getPos(), monty.headInPlayground(), monty.inPlayground()))
        return results

    def rename() -> list[str]:
        monty = create(name="Kaa")
        monty.setName("Nagini")
        return [monty.getName()]

    case("setPos, setX and setY", positions)
    case("setHeadColor, setTailColor and dim", colors)
    case("growTail and shortenTail", tail)
    case("growTail and setPos", tail_of_a_jump)
    case("intersect", bite)
    case("headInPlayground and inPlayground", edge)
    case("setName", rename)
    actions = [make, snake.hide, snake.hidden, snake.show, snake.hidden]
    case("show and hide", lambda: sequence(*actions))

    def by_name() -> list[object]:
        make()
        snake.left(angle=45)
        snake.right(angle=90)
        snake.setHeading(dir=180)
        snake.setName(name="Kaa")
        snake.setSpeed(speed=80)
        snake.setX(x=4)
        snake.setY(y=2)
        snake.dim(dimFactor=3)
        snake.enableRepaint(enable=True)
        snake.forward()
        return state(snake)

    case("keywords oxosnake", by_name)


def several() -> None:
    def pair(**options: object) -> tuple[snake.Snake, snake.Snake]:
        first = create(pos=(3, 3), headColor=RED, tailColor=(20, 0, 0), speed=100, **options)
        second = create(pos=(4, 4), heading=90, headColor=BLUE, tailColor=(0, 0, 9), speed=100)
        return first, second

    actions: dict[str, Callable[[snake.Snake], object]] = {
        "forward": lambda monty: monty.forward(),
        "forward 0": lambda monty: monty.forward(0),
        "left": lambda monty: monty.left(0),
        "right": lambda monty: monty.right(90),
        "setHeading": lambda monty: monty.setHeading(90),
        "setPos": lambda monty: monty.setPos(3, 3),
        "show": lambda monty: monty.show(),
        "hide": lambda monty: monty.hide(),
        "setSpeed": lambda monty: monty.setSpeed(3),
        "setHeadColor": lambda monty: monty.setHeadColor(1, 1, 1),
        "growTail": lambda monty: monty.growTail(),
        "dim": lambda monty: monty.dim(2),
        "enableRepaint": lambda monty: monty.enableRepaint(True),
    }
    for name, action in actions.items():
        case(f"on top after {name}", lambda: ignore(action(pair()[0]), snake.repaint()))

    def trace_on_top() -> None:
        first, second = pair(penDown=True)
        first.setPos(3, 6)
        first.forward(3)
        second.setPos(4, 4)
        first.setPos(0, 0)

    def touching() -> list[bool]:
        first, second = pair()
        touches = [snake.inTouch(first, second), snake.inTouch(first, first)]
        second.setPos(6, 7)
        touches.append(snake.inTouch(first, second))
        first.growTail()
        second.growTail()
        touches.append(snake.inTouch(second, first))
        first.setPos(6, 7)
        first.hide()
        touches.append(snake.inTouch(first, second))
        return touches

    def static() -> list[object]:
        pair()
        snake.Snake.enableRepaint(False)
        snakes[0].setPos(6, 6)
        snake.Snake.repaint()
        snake.Snake.enableRepaint(True)
        return [snake.Snake.rgbToInt(RED), snakes[0].rgbToInt(BLUE), snakes[0].intToRGB(300)]

    class Python(snake.Snake):
        def __init__(self, color: Color) -> None:
            snake.Snake.__init__(self, headColor=color, speed=100)
            snakes.append(self)
            self.steps = 0

        def step(self) -> None:
            self.forward()
            self.steps += 1

    def extended() -> int:
        python = Python(BLUE)
        python.step()
        python.step()
        return python.steps

    case("traces of the snake on top", trace_on_top)
    case("inTouch", touching)
    case("static methods", static)
    case("class with Snake as its base", extended)


def dotting() -> None:
    def hide_dots() -> None:
        reset_snakes()
        for x, y in product(range(8), repeat=2):
            snake.dot(x, y, 0)

    def dots() -> None:
        make(pos=(2, 2), size=3)
        snake.dot(2, 2, RED)
        snake.dot(5, 5, 10, 20, 30)
        snake.dot(6, 5, [1, 2, 3])
        snake.dot(7, 5, 0xFF)
        for x, y in [(8, 0), (0, 8), (-1, 3)]:
            snake.dot(x, y, RED)
        snake.clean()
        snake.hide()

    def dots_and_traces() -> None:
        monty = create(pos=(2, 4), speed=100, size=2, penDown=True)
        monty.dot(2, 2, RED)
        monty.dot(2, 3, RED)
        monty.dot(6, 3, RED)
        monty.forward(2)
        monty.setPos(5, 5)
        monty.clean()

    def spots() -> None:
        make(pos=(2, 2), size=1, speed=100, heading=90)
        snake.spot(RED)
        snake.forward()
        snake.spot(1, 2, 3)
        snake.forward()
        snake.setPos(-3, 3)
        snake.spot(RED)

    def another() -> list[object]:
        make(pos=(1, 4), headColor=RED)
        make(pos=(5, 4), headColor=BLUE, speed=100)
        snake.forward()
        snake.hide()
        return [snake.getPos()]

    case("dot of a snake", dots)
    # Dots stay forever, but they can be as dark as the background.
    case.prepare = hide_dots
    case("dots below traces", dots_and_traces)
    case("spot", spots)
    # The first snake of this case can't be hidden anymore.
    case("second makeSnake", another)


def pushing() -> None:
    case.prepare = reset_canvas
    pins = "BUTTON_L1 BUTTON_L2 BUTTON_L3 BUTTON_R1 BUTTON_R2 BUTTON_R3".split()
    case("pins", lambda: {name: getattr(buttons, name) for name in pins})
    for name in pins:

        def polled() -> list[bool]:
            pin = getattr(buttons, name)
            button = buttons.Button(pin)
            answers = [button.isPressed(), button.wasPressed()]
            for change in (case.board.press, case.board.release, case.board.press):
                change(pin)
                answers += [button.isPressed(), button.wasPressed(), button.wasPressed()]
            case.board.release(pin)
            return answers

        def called() -> list[object]:
            pin = getattr(buttons, name)
            calls: list[object] = []
            button = buttons.Button(pin, calls.append)
            for _ in range(2):
                case.board.press(pin)
                calls.append("pressed")
                case.board.release(pin)
                calls.append("released")
            return [*calls, button.wasPressed(), button.wasPressed()]

        case(f"isPressed and wasPressed {name}", polled)
        case(f"buttonClick {name}", called)

    def two_buttons() -> list[bool]:
        left = buttons.Button(pinNumber=buttons.BUTTON_L2)
        right = buttons.Button(pinNumber=buttons.BUTTON_R2, buttonClick=None)
        case.board.press(buttons.BUTTON_L2)
        answers = [left.isPressed(), right.isPressed(), right.wasPressed()]
        case.board.press(buttons.BUTTON_R2)
        case.board.release(buttons.BUTTON_L2)
        answers += [left.isPressed(), right.isPressed(), left.wasPressed(), right.wasPressed()]
        case.board.release(buttons.BUTTON_R2)
        return answers

    def same_pin() -> list[object]:
        pin = buttons.BUTTON_R1
        calls: list[object] = []
        old = buttons.Button(pin, lambda _: calls.append("old"))
        new = buttons.Button(pin, lambda _: calls.append("new"))
        case.board.press(pin)
        calls += [old.isPressed(), new.isPressed(), old.wasPressed(), new.wasPressed()]
        case.board.release(pin)
        return calls

    def no_longer_called() -> list[object]:
        pin = buttons.BUTTON_R3
        calls: list[object] = []
        old = buttons.Button(pin, calls.append)
        new = buttons.Button(pin)
        case.board.press(pin)
        case.board.release(pin)
        return [*calls, old.wasPressed(), new.wasPressed()]

    def drawing_callback() -> None:
        button = buttons.Button(buttons.BUTTON_L3, lambda pin: ext.dot(0, pin % 8, RED))
        case.board.press(buttons.BUTTON_L3)
        ext.sleep(1)
        case.board.release(buttons.BUTTON_L3)
        ext.sleep(1)
        button.isPressed()

    case("two buttons", two_buttons)
    case("only the last Button for a pin reacts", same_pin)
    case("a Button without buttonClick replaces the last one", no_longer_called)
    case("buttonClick that draws", drawing_callback)


def tilting() -> None:
    accelerometer.Accelerometer.create()
    kinds = [f"{count}_CLICK_{axis}" for count in ("SINGLE", "DOUBLE") for axis in "XYZ"]
    action = lambda: {kind: getattr(accelerometer.Accelerometer, kind) for kind in kinds}
    case("kinds of clicks", action)

    def forbidden() -> bool:
        try:
            accelerometer.Accelerometer()
        except Exception:
            return True
        return False

    def same() -> bool:
        create = accelerometer.Accelerometer.create
        return create() is create(None, trigger_level=5, rearm_time=0.1, click_config=1)

    case("Accelerometer without create", forbidden)
    case("Accelerometer.create returns the same", same)

    tilts = [(0, 0), (30, 0), (-30, 0), (0, 30), (0, -30), (20, 50), (-70, 10), (90, 0), (0, -90)]
    for roll, pitch in tilts:

        def values() -> list[float]:
            sensor = accelerometer.Accelerometer.create()
            case.board.set_tilt(roll, pitch)
            return [*sensor.getValues(), sensor.getX(), sensor.getY(), sensor.getZ()]

        def angles() -> list[float]:
            sensor = accelerometer.Accelerometer.create()
            case.board.set_tilt(roll, pitch)
            return [sensor.getRoll(), sensor.getPitch()]

        # The sensor has steps, and the board cuts off the decimals of angles.
        case(f"values at {roll}, {pitch}", values, tolerance=0.011)
        case(f"angles at {roll}, {pitch}", angles, tolerance=1)

    def types() -> list[object]:
        sensor = accelerometer.Accelerometer.create()
        case.board.set_tilt(12, 34)
        results = [sensor.getX(), sensor.getRoll(), sensor.getPitch(), sensor.getTemperature()]
        return [type(sensor.getValues()), *map(type, results)]

    def polled() -> list[bool]:
        sensor = accelerometer.Accelerometer.create(rearm_time=0)
        answers = [sensor.wasClicked()]
        case.board.tap()
        return [*answers, sensor.wasClicked(), sensor.wasClicked()]

    def called() -> list[object]:
        calls: list[object] = []
        create = accelerometer.Accelerometer.create
        sensor = create(lambda: calls.append("first"), rearm_time=0)
        case.board.tap()
        create(click_callback=lambda: calls.append("second"), rearm_time=0)
        case.board.tap()
        create()
        case.board.tap()
        return [*calls, sensor.wasClicked(), sensor.wasClicked()]

    case("types of the sensor", types)
    case("getTemperature", lambda: accelerometer.Accelerometer.create().getTemperature())
    case("wasClicked", polled)
    case("click_callback", called)


def playing() -> None:
    case.prepare = reset_canvas
    for song in SONGS:
        case(f"song {song}", lambda: getattr(music, song))
    case("notes", lambda: ignore([music.playTone(note, 100) for note in NOTES]))
    lengths = [("c2:3", 30), ("r:2", 30)]
    case("notes with a length", lambda: ignore([music.playTone(*tone) for tone in lengths]))
    tones = [(440, 50), (523.25, 1000), (0, 200), (1, 2)]
    case("frequencies", lambda: ignore([music.playTone(*tone) for tone in tones]))
    case("playSong", lambda: music.playSong(["c", "r", 500, "a#:3"], 200))
    case("playSong with the default duration", lambda: music.playSong(music.POWER_DOWN))
    case("beep", lambda: ignore(music.beep(2), music.beep(0), music.beep(1, 500)))
    case("keywords playTone", lambda: music.playTone(freq="a", duration=10))
    case("keywords playSong", lambda: music.playSong(song=("c", "d"), duration=10))
    case("keywords beep", lambda: music.beep(n=1, freq=700))
    # Nothing turns the loudspeaker on again.
    case("switchOff", lambda: ignore(music.switchOff(), music.playSong(["c", 440], 100)))


def run(board: Board) -> dict[str, dict[str, object]]:
    case.board = board
    names()
    case.prepare = reset_snakes
    moving()
    traces()
    several()
    dotting()
    drawing()
    texts()
    pushing()
    tilting()
    playing()
    return case.cases


if __name__ == "__main__":
    from oxosim._native import testing

    print(json.dumps(run(testing)))
