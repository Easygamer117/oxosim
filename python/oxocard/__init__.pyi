"""Draws on the 8x8 LED matrix of the Oxocard."""

from collections.abc import Sequence
from typing import TypeAlias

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
    "arrow",
    "bigTextScroll",
    "clear",
    "dim",
    "display",
    "dispose",
    "dot",
    "enableRepaint",
    "getArray",
    "getColor",
    "getColorInt",
    "getOrigin",
    "getRandomColor",
    "getRandomPos",
    "image",
    "insertBigChar",
    "intToRGB",
    "reduce",
    "repaint",
    "rgbToInt",
    "setOrigin",
    "sleep",
    "smallTextScroll",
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

def arrow(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws an arrow that starts at a position. For `dir`, see `line`."""

def bigTextScroll(
    text: str,
    textColor: Color | int = (255, 255, 255),
    bgColor: Color | int = (0, 0, 0),
    speed: int = 6,
) -> None:
    """Scrolls a text with the large font. `speed` is in 1..12."""

def clear(color: Color | int = (0, 0, 0)) -> None: ...
def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown."""

def display(
    chars: str | float, charColor: Color | int = (255, 255, 255), bgColor: Color | int = (0, 0, 0)
) -> None:
    """Shows up to two characters. The sign of a number is below its digits."""

def dispose() -> None:
    """Releases all resources. There is nothing to release in the simulator."""

def dot(x: int, y: int, color: Color | int) -> None: ...
def enableRepaint(enable: bool) -> None:
    """Turns automatic rendering after each drawing operation on or off."""

def getArray() -> tuple[tuple[Color, ...], ...]: ...
def getColor(x: int, y: int) -> Color:
    """Returns the color of a pixel. Outside of the canvas it is black."""

def getColorInt(x: int, y: int) -> int:
    """Returns the color number of a pixel. Outside of the canvas it is 0."""

def getOrigin() -> tuple[int, int]: ...
def getRandomColor() -> Color:
    """Returns a random color. All are used before one repeats."""

def getRandomPos() -> tuple[int, int]:
    """Returns a random position. All 64 are used before one repeats."""

def image(matrix: Sequence[Sequence[Color | int]]) -> None:
    """Draws rows of colors, starting at the top left of the window."""

def insertBigChar(
    char: str, charColor: Color | int = (255, 255, 255), bgColor: Color | int = (0, 0, 0)
) -> None: ...
def intToRGB(color: int) -> Color:
    """Converts a color number to an RGB tuple."""

def reduce(color: Color, r: float) -> Color:
    """Divides all components by `r`, keeping those above 0 at least at 1."""

def repaint() -> None: ...
def rgbToInt(color: Color) -> int:
    """Converts an RGB tuple to a color number."""

def setOrigin(x: int | Sequence[int], y: int | None = None) -> None:
    """Moves the window to a canvas position, given as `x, y` or as a point."""

def sleep(seconds: float, /) -> None:
    """Waits, but callbacks can interrupt it."""

def smallTextScroll(
    text: str,
    textColor: Color | int = (150, 150, 150),
    bgColor: Color | int = (0, 0, 0),
    speed: int = 5,
) -> None:
    """Scrolls a text with the small font. `speed` is in 1..12."""
