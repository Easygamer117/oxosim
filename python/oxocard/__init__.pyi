"""Draws on the 8x8 LEDs of the Oxocard.

Simulates the module `oxocard` 1.05 of TigerJython4Kids.
"""

from collections.abc import Sequence
from typing import TypeAlias

from typing_extensions import deprecated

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
    "reduceBrightness",
    "repaint",
    "rgbToInt",
    "setOrigin",
    "sleep",
    "smallTextScroll",
]

Color: TypeAlias = tuple[int, int, int]
"""A color as `(red, green, blue)`, each from 0 (off) to 255 (as bright as possible)."""

BLACK: Color
"""The color `(0, 0, 0)`. The LED is off."""
WHITE: Color
"""The color `(255, 255, 255)`."""
RED: Color
"""The color `(255, 0, 0)`."""
GREEN: Color
"""The color `(0, 255, 0)`."""
BLUE: Color
"""The color `(0, 0, 255)`."""
YELLOW: Color
"""The color `(255, 255, 0)`."""
CYAN: Color
"""The color `(0, 255, 255)`."""
MAGENTA: Color
"""The color `(255, 0, 255)`."""
BASE_COLORS: tuple[Color, ...]
"""All 7 color constants except `BLACK`. `getRandomColor` chooses from them."""

def bigTextScroll(
    text: str,
    textColor: Color | int = (255, 255, 255),
    bgColor: Color | int = (0, 0, 0),
    speed: int = 10,
) -> None:
    """Scrolls a text to the left with the large font.

    The program waits until the text is through. The first character is there from
    the start, and the last one stops when it has nearly arrived. A single character
    is only shown, without scrolling.

    Args:
        text: ASCII characters. Others, such as `ä`, raise a `ValueError`.
        textColor: The color of the characters.
        bgColor: The color of all other LEDs.
        speed: From 1 (1.8 s for each column of LEDs) to 12 (as fast as possible).
            5 takes 0.18 s for each column.

    ```python
    bigTextScroll("Hello", YELLOW, BLACK, 8)
    ```
    """

def clear(color: Color | int = (0, 0, 0), /) -> None:
    """Fills the whole canvas with a color, or turns everything off.

    The canvas has 24x24 pixels, of which the LEDs show 8x8. `clearWindow` in
    `oxocardext` only fills these.

    ```python
    clear()      # everything off
    clear(BLUE)  # everything blue
    ```
    """

def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown.

    This stays in effect, also for what is drawn later. The colors on the canvas do
    not change, so `getColor` still returns the original ones.

    Args:
        dimFactor: At least 1. 1 is the full brightness, 2 is half of it. Colors never
            get completely dark: components above 0 stay at least at 1.
    """

def display(
    chars: str | float,
    charColor: Color | int = (255, 255, 255),
    bgColor: Color | int = (0, 0, 0),
) -> None:
    """Shows a number or a text with up to two characters.

    The first character is on the left half of the LEDs, the second one on the right.
    Everything after that is ignored, so 123 looks like 12.

    Args:
        chars: A number or a text. Negative numbers get a line below the left digit,
            and decimal places are cut off. Letters appear in upper case, characters
            that the small font does not have are blank.
        charColor: The color of the characters.
        bgColor: The color of all other LEDs.

    ```python
    display(42)
    display(-7, RED)
    display("Hi", GREEN, BLACK)
    ```
    """

def dispose() -> None:
    """Releases the memory of the module.

    This does nothing in the simulator. On the board, nothing can be drawn afterwards.
    """

def dot(x: int, y: int, color: Color | int) -> None:
    """Sets the color of a single pixel.

    Args:
        x: The column, from 0 on the left to 7 on the right.
        y: The row, from 0 at the top to 7 at the bottom.
        color: A color such as `RED` or `(255, 128, 0)`, or a number such as
            `0xFF8000`.

    Other positions are allowed. They are on the part of the canvas that is not
    visible, or have no effect.

    ```python
    dot(0, 0, RED)            # top left
    dot(7, 7, (0, 100, 100))  # bottom right
    ```
    """

def enableRepaint(enable: bool) -> None:
    """Turns on or off that every drawing function updates the LEDs.

    Each update takes at least 0.01 s, and half-finished drawings are visible as
    flickering. For animations, turn it off and call `repaint` once per picture.

    Args:
        enable: `False` to update the LEDs only with `repaint`, `True` to go back.

    ```python
    enableRepaint(False)
    for x in range(8):
        clear()
        dot(x, 3, RED)
        dot(x, 4, RED)
        repaint()
        sleep(0.1)
    ```
    """

def getArray() -> tuple[list[int], ...]:
    """Returns the color numbers of the whole canvas.

    There are 24 rows with 24 numbers each, so the color of a canvas position is
    `getArray()[y][x]`. `intToRGB` converts the numbers to colors.
    """

def getColor(x: int, y: int, /) -> Color:
    """Returns the color of a pixel.

    Positions are the same as for `dot`. Outside of the canvas it is `(0, 0, 0)`.
    """

def getColorInt(x: int, y: int, /) -> int:
    """Returns the color of a pixel as a number.

    Positions are the same as for `dot`. Outside of the canvas it is 0.
    """

def getOrigin() -> tuple[int, int]:
    """Returns the position of the window on the canvas.

    It is `(8, 8)` until `setOrigin` or `setFrame` moves the window.
    """

def getRandomColor() -> Color:
    """Returns a random color from `BASE_COLORS`.

    No color comes twice until all 7 were there.
    """

def getRandomPos() -> tuple[int, int]:
    """Returns a random position on the LEDs as `(x, y)`.

    No position comes twice until all 64 were there.

    ```python
    x, y = getRandomPos()
    dot(x, y, getRandomColor())
    ```
    """

def image(matrix: Sequence[Sequence[Color | int]]) -> None:
    """Draws a picture from rows of colors.

    Args:
        matrix: The rows from top to bottom, each with its colors from left to right.
            All rows need the same length. The first color goes to the top left LED.

    ```python
    R, o = RED, BLACK
    image([
        [o, R, o, R, o],
        [R, R, R, R, R],
        [R, R, R, R, R],
        [o, R, R, R, o],
        [o, o, R, o, o],
    ])
    ```
    """

def insertBigChar(
    char: str | int,
    charColor: Color | int = (255, 255, 255),
    bgColor: Color | int = (0, 0, 0),
) -> None:
    """Shows a single character with the large font.

    Args:
        char: An ASCII character, or a digit as a number. Others, such as `ä`, raise a
            `ValueError`.
        charColor: The color of the character.
        bgColor: The color of all other LEDs.
    """

def intToRGB(c: Color | int) -> Color:
    """Converts a color number to `(red, green, blue)`.

    ```python
    intToRGB(0xFF8000)  # (255, 128, 0)
    ```
    """

@deprecated("The board does not have `reduce`, use `reduceBrightness`.")
def reduce(color: Color | int, r: float) -> Color:
    """Divides the brightness of a color.

    Only the documentation of the modules has this name. `reduceBrightness` does the
    same and also works on the board.
    """

def reduceBrightness(color: Color | int, divider: float) -> Color:
    """Returns a darker version of a color.

    Args:
        color: The color to start with. It does not change.
        divider: 2 halves the brightness, 10 leaves a tenth. Components above 0 stay
            at least at 1, so that the kind of color remains.

    ```python
    reduceBrightness((200, 100, 0), 2)  # (100, 50, 0)
    ```
    """

def repaint() -> None:
    """Shows the current drawing on the LEDs.

    This is only necessary after `enableRepaint(False)`. It takes 0.01 s.
    """

def rgbToInt(c: Color | int) -> int:
    """Converts `(red, green, blue)` to a color number.

    ```python
    rgbToInt((255, 128, 0))  # 16744448, the same as 0xFF8000
    ```
    """

def setOrigin(x: int | Sequence[int], y: int | None = None, /) -> None:
    """Moves the window, the part of the canvas that the LEDs show.

    The canvas has 24x24 pixels, and the window starts in its center at `(8, 8)`.
    Positions in other functions are relative to the window, so the drawing seems to
    move in the opposite direction. Outside of the canvas everything is black.

    Args:
        x: The column of the canvas for the left edge of the window. The
            documentation also allows a point `(x, y)` as the only argument, but
            version 1.05 on the board fails with that.
        y: The row of the canvas for the top edge of the window.
    """

def sleep(seconds: float, /) -> None:
    """Waits for some seconds.

    Callbacks of buttons and of the accelerometer still run meanwhile.

    ```python
    sleep(0.5)  # half a second
    ```
    """

def smallTextScroll(
    text: str,
    textColor: Color | int = (255, 255, 255),
    bgColor: Color | int = (0, 0, 0),
    speed: int = 5,
) -> None:
    """Scrolls a text to the left with the small font.

    The program waits until the text is through. The first two characters are there
    from the start, and the last two stop when they have nearly arrived. A text with
    one or two characters is only shown, without scrolling.

    Args:
        text: Letters appear in upper case. Characters that the small font does not
            have are blank, for example `?` and `ä`.
        textColor: The color of the characters.
        bgColor: The color of all other LEDs.
        speed: From 1 (1.8 s for each column of LEDs) to 12 (as fast as possible).
            5 takes 0.18 s for each column.

    ```python
    smallTextScroll("Game over", RED, BLACK, 8)
    ```
    """
