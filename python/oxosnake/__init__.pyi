"""Moves snakes over the 8x8 LED matrix, similar to turtle graphics."""

from collections.abc import Sequence
from typing import TypeAlias, overload

from oxocard import getRandomPos as getRandomPos
from oxocard import intToRGB as intToRGB
from oxocard import rgbToInt as rgbToInt
from oxocard import sleep as sleep

__all__ = [
    "BASE_COLORS",
    "BLACK",
    "BLUE",
    "CYAN",
    "GREEN",
    "MAGENTA",
    "RED",
    "WHITE",
    "YELLOW",
    "Color",
    "Snake",
    "clean",
    "dim",
    "dispose",
    "dot",
    "enableRepaint",
    "forward",
    "getHeading",
    "getName",
    "getPos",
    "getRandomColor",
    "getRandomPos",
    "getSize",
    "getX",
    "getY",
    "growTail",
    "headInPlayground",
    "hide",
    "inPlayground",
    "intToRGB",
    "intersect",
    "isHidden",
    "isInTouch",
    "left",
    "makeSnake",
    "penDown",
    "penUp",
    "reduceBrightness",
    "repaint",
    "rgbToInt",
    "right",
    "setBgColor",
    "setHeadColor",
    "setHeading",
    "setName",
    "setPenColor",
    "setPos",
    "setSpeed",
    "setTailColor",
    "shortenTail",
    "show",
    "sleep",
    "spot",
]

Color: TypeAlias = tuple[int, int, int]

BLACK: Color
WHITE: Color
RED: Color
GREEN: Color
BLUE: Color
YELLOW: Color
CYAN: Color
MAGENTA: Color
BASE_COLORS: tuple[Color, ...]

class Snake:
    def __init__(
        self,
        name: str = "Monty",
        size: int = 4,
        pos: tuple[int, int] = (1, 4),
        headColor: Color | int = (100, 0, 5),
        tailColor: Color | int = (0, 70, 5),
        penColor: Color | int = (0, 0, 30),
        bgColor: Color | int = (0, 0, 0),
        heading: float = 0.0,
        speed: int = 50,
        hidden: bool = False,
        penDown: bool = False,
        dim: float = 1.0,
    ) -> None: ...
    def forward(self, steps: int = 1) -> None: ...
    def left(self, angle: float) -> None:
        """Turns counterclockwise, in steps of 45 degrees."""
    def right(self, angle: float) -> None:
        """Turns clockwise, in steps of 45 degrees."""
    def getHeading(self) -> int:
        """Returns the direction in degrees clockwise from north."""
    def setHeading(self, dir: float) -> None:
        """Sets the direction in degrees clockwise from north."""
    def getName(self) -> str: ...
    def setName(self, name: str) -> None: ...
    def setSpeed(self, speed: int) -> None: ...
    def getX(self) -> int: ...
    def getY(self) -> int: ...
    def getPos(self) -> tuple[int, int]: ...
    def setPos(self, x: int | Sequence[int], y: int | None = None) -> None:
        """Moves the whole snake, with the head at `x, y` or at a point."""
    def penDown(self) -> None: ...
    def penUp(self) -> None: ...
    def show(self) -> None: ...
    def hide(self) -> None:
        """Makes the snake invisible. It can still move and leave a trace."""
    def isHidden(self) -> bool: ...
    def getSize(self) -> int:
        """Returns the length including the head."""
    @overload
    def setHeadColor(self, r: Color | int, g: None = None, b: None = None) -> None: ...
    @overload
    def setHeadColor(self, r: int, g: int, b: int) -> None: ...
    @overload
    def setTailColor(self, r: Color | int, g: None = None, b: None = None) -> None: ...
    @overload
    def setTailColor(self, r: int, g: int, b: int) -> None: ...
    @overload
    def setPenColor(self, r: Color | int, g: None = None, b: None = None) -> None: ...
    @overload
    def setPenColor(self, r: int, g: int, b: int) -> None: ...
    def shortenTail(self) -> None:
        """Removes the last segment, but never the head."""
    def growTail(self) -> None:
        """Adds a segment, which appears with the next step."""
    def intersect(self) -> bool:
        """Returns whether the head is on the tail."""
    def inPlayground(self) -> bool: ...
    def headInPlayground(self) -> bool: ...
    @overload
    def spot(self, r: Color | int, g: None = None, b: None = None) -> None:
        """Colors the background below the head."""
    @overload
    def spot(self, r: int, g: int, b: int) -> None: ...
    def dispose(self) -> None: ...

def clean() -> None:
    """Removes all traces, but not the snakes."""

def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown."""

def dispose() -> None: ...
@overload
def dot(x: int, y: int, r: Color | int, g: None = None, b: None = None) -> None:
    """Colors a pixel of the background."""

@overload
def dot(x: int, y: int, r: int, g: int, b: int) -> None: ...
def enableRepaint(enable: bool) -> None:
    """Turns automatic rendering after each step on or off."""

def forward(steps: int = 1) -> None: ...
def getHeading() -> int: ...
def getName() -> str: ...
def getPos() -> tuple[int, int]: ...
def getRandomColor() -> Color:
    """Returns a random color. All are used before one repeats."""

def getSize() -> int: ...
def getX() -> int: ...
def getY() -> int: ...
def growTail() -> None: ...
def headInPlayground() -> bool: ...
def hide() -> None: ...
def inPlayground() -> bool: ...
def intersect() -> bool: ...
def isHidden() -> bool: ...
def isInTouch(snake1: Snake, snake2: Snake) -> bool: ...
def left(angle: float) -> None: ...
def makeSnake(
    name: str = "Monty",
    size: int = 4,
    pos: tuple[int, int] = (1, 4),
    headColor: Color | int = (255, 0, 0),
    tailColor: Color | int = (0, 200, 0),
    penColor: Color | int = (0, 0, 255),
    bgColor: Color | int = (0, 0, 0),
    heading: float = 0.0,
    speed: int = 50,
    hidden: bool = False,
    penDown: bool = False,
    dim: float = 1.0,
) -> None:
    """Creates the snake that all functions of this module refer to."""

def penDown() -> None: ...
def penUp() -> None: ...
def reduceBrightness(color: Color, r: float) -> Color:
    """Divides all components by `r`, keeping those above 0 at least at 1."""

def repaint() -> None: ...
def right(angle: float) -> None: ...
@overload
def setBgColor(r: Color | int, g: None = None, b: None = None) -> None: ...
@overload
def setBgColor(r: int, g: int, b: int) -> None: ...
@overload
def setHeadColor(r: Color | int, g: None = None, b: None = None) -> None: ...
@overload
def setHeadColor(r: int, g: int, b: int) -> None: ...
def setHeading(dir: float) -> None: ...
def setName(name: str) -> None: ...
@overload
def setPenColor(r: Color | int, g: None = None, b: None = None) -> None: ...
@overload
def setPenColor(r: int, g: int, b: int) -> None: ...
def setPos(x: int | Sequence[int], y: int | None = None) -> None: ...
def setSpeed(speed: int) -> None: ...
@overload
def setTailColor(r: Color | int, g: None = None, b: None = None) -> None: ...
@overload
def setTailColor(r: int, g: int, b: int) -> None: ...
def shortenTail() -> None: ...
def show() -> None: ...
@overload
def spot(r: Color | int, g: None = None, b: None = None) -> None: ...
@overload
def spot(r: int, g: int, b: int) -> None: ...
