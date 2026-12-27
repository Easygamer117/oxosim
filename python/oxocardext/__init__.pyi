"""Everything in `oxocard`, plus shapes, frames and transformations.

Simulates the module `oxocardext` 1.04 of TigerJython4Kids.
"""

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
    reduceBrightness as reduceBrightness,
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
    "reduceBrightness",
    "repaint",
    "rgbToInt",
    "rotate",
    "setFrame",
    "setOrigin",
    "sleep",
    "smallTextScroll",
    "translate",
]

def arrow(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws an arrow.

    Args:
        x: The column where the arrow starts.
        y: The row where the arrow starts.
        dir: Where the arrow points to, with the same numbers as for `line`. Nothing
            is drawn if it is negative.
        length: The number of pixels from the start to the tip.
        color: The color of the arrow.

    ```python
    arrow(1, 3, 0, 6, GREEN)  # to the right
    ```
    """

def circle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None:
    """Draws the outline of a circle.

    With so few pixels, circles look angular. They have the same shapes as on the
    board.

    Args:
        xcenter: The column of the center.
        ycenter: The row of the center.
        r: The radius. The circle is `2 * r + 1` pixels wide.
        color: The color of the outline.

    ```python
    circle(3, 3, 3, CYAN)
    ```
    """

def clearFrame(frameNumber: int, color: Color | int = (0, 0, 0), /) -> None:
    """Fills one of the 9 frames of the canvas, or turns it off.

    On the board this always fails with a `TypeError`, because of a bug in version
    1.04. There, move to the frame with `setFrame` and use `clearWindow`.

    Args:
        frameNumber: From 0 to 8, see `setFrame`.
        color: The color to fill it with.
    """

def clearWindow(color: Color | int = (0, 0, 0), /) -> None:
    """Fills the visible part of the canvas, or turns it off.

    `clear` fills the whole canvas instead.
    """

def fillCircle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None:
    """Draws a filled circle.

    Args:
        xcenter: The column of the center.
        ycenter: The row of the center.
        r: The radius. The circle is `2 * r + 1` pixels wide.
        color: The color of the whole circle.
    """

def fillRectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None:
    """Draws a filled rectangle.

    Args:
        ulx: The column of the upper left corner.
        uly: The row of the upper left corner.
        w: The width in pixels.
        h: The height in pixels.
        color: The color of the whole rectangle.
    """

def line(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws a line in one of 8 directions.

    Args:
        x: The column where the line starts.
        y: The row where the line starts.
        dir: 0 is right, 1 is up right, 2 is up, 3 is up left, 4 is left, 5 is down
            left, 6 is down and 7 is down right. 8 is right again, and so on.
        length: The number of pixels.
        color: The color of the line.

    ```python
    line(0, 0, 7, 8, RED)  # from the top left to the bottom right
    ```
    """

def rectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None:
    """Draws the outline of a rectangle.

    Args:
        ulx: The column of the upper left corner.
        uly: The row of the upper left corner.
        w: The width in pixels.
        h: The height in pixels.
        color: The color of the outline.

    ```python
    rectangle(0, 0, 8, 8, WHITE)  # a frame around all LEDs
    ```
    """

def rotate(centerx: float, centery: float, angle: float) -> None:
    """Rotates everything on the canvas clockwise.

    Pixels that come from outside of the canvas are black. Angles that are not a
    multiple of 90 deform the drawing, because there are only whole pixels.

    Args:
        centerx: The column of the point that stays where it is.
        centery: The row of the point that stays where it is.
        angle: The angle in degrees.
    """

def setFrame(frameNumber: int) -> None:
    """Shows one of the 9 frames of the canvas.

    Each frame is as large as the LEDs. This makes it possible to draw several pictures
    first and to switch between them later.

    Args:
        frameNumber: 0 to 2 are the frames at the top, 3 to 5 the ones in the middle and
            6 to 8 the ones at the bottom. The program starts with frame 4.

    ```python
    setFrame(0)
    circle(3, 3, 3, RED)
    setFrame(1)
    rectangle(0, 0, 8, 8, RED)
    setFrame(0)  # shows the circle again
    ```
    """

def translate(vector: Sequence[int]) -> None:
    """Moves everything on the canvas.

    Pixels that come from outside of the canvas are black.

    Args:
        vector: How far to move to the right and down, as `(x, y)`. Negative numbers
            move to the left and up.

    ```python
    translate((0, -1))  # one pixel up
    ```
    """
