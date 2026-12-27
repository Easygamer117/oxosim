"""Everything in `oxocard`, plus shapes, frames and transformations."""

from collections.abc import Sequence

from oxocard import (
    BASE_COLORS as BASE_COLORS,
    BLACK as BLACK,
    BLUE as BLUE,
    CYAN as CYAN,
    GREEN as GREEN,
    MAGENTA as MAGENTA,
    RED as RED,
    WHITE as WHITE,
    YELLOW as YELLOW,
    Color as Color,
    arrow as arrow,
    bigTextScroll as bigTextScroll,
    clear as clear,
    dim as dim,
    display as display,
    dispose as dispose,
    dot as dot,
    enableRepaint as enableRepaint,
    getArray as getArray,
    getColor as getColor,
    getColorInt as getColorInt,
    getOrigin as getOrigin,
    getRandomColor as getRandomColor,
    getRandomPos as getRandomPos,
    image as image,
    insertBigChar as insertBigChar,
    intToRGB as intToRGB,
    reduce as reduce,
    repaint as repaint,
    rgbToInt as rgbToInt,
    setOrigin as setOrigin,
    sleep as sleep,
    smallTextScroll as smallTextScroll,
)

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
    "circle",
    "clear",
    "clearFrame",
    "clearWindow",
    "dim",
    "display",
    "dispose",
    "dot",
    "enableRepaint",
    "fillCircle",
    "fillRectangle",
    "getArray",
    "getColor",
    "getColorInt",
    "getOrigin",
    "getRandomColor",
    "getRandomPos",
    "image",
    "insertBigChar",
    "intToRGB",
    "line",
    "rectangle",
    "reduce",
    "repaint",
    "rgbToInt",
    "rotate",
    "setFrame",
    "setOrigin",
    "sleep",
    "smallTextScroll",
    "translate",
]

def circle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None: ...
def clearFrame(frameNumber: int, color: Color | int = (0, 0, 0)) -> None:
    """Fills one of the 9 frames of the canvas."""

def clearWindow(color: Color | int = (0, 0, 0)) -> None:
    """Fills the visible part of the canvas."""

def fillCircle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None: ...
def fillRectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None: ...
def line(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws a line. `dir` is 0 for east, 1 for north-east, up to 7."""

def rectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None: ...
def rotate(centerx: float, centery: float, angle: float) -> None:
    """Rotates the canvas clockwise around a position, in degrees."""

def setFrame(frameNumber: int) -> None:
    """Moves the window to one of the 9 frames of the canvas."""

def translate(vector: Sequence[int]) -> None: ...
