"""Moves snakes over the 8x8 LEDs of the Oxocard, similar to turtle graphics.

Simulates the module `oxosnake` 1.29 of TigerJython4Kids.
"""

from collections.abc import Sequence
from typing import overload

from typing_extensions import deprecated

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
    getRandomColor as getRandomColor,
    getRandomPos as getRandomPos,
    intToRGB as intToRGB,
    reduceBrightness as reduceBrightness,
    rgbToInt as rgbToInt,
    sleep as sleep,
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
    "hidden",
    "hide",
    "inPlayground",
    "inTouch",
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
    "setX",
    "setY",
    "shortenTail",
    "show",
    "sleep",
    "spot",
]

class Snake:
    """A snake that moves over the LEDs.

    This makes several snakes possible. For a single one, `makeSnake` and the functions of
    the module are enough. The snake that moved last is on top of the others.

    Args:
        name: The name, only for the program itself.
        size: The number of parts including the head, at least 1.
        pos: The position of the head as `(x, y)`. `(0, 0)` is at the top left.
        headColor: The color of the head.
        tailColor: The color of the tail.
        traceColor: The color of the trace. The documentation calls it `penColor`, which the
            board ignores with a message. All snakes share this color.
        bgColor: The color of the background. All snakes share it.
        heading: The direction in degrees. 0 is up, 90 is right, 180 is down and 270 is left.
        speed: From 1 (one step per second) to 100 (no waiting), see `setSpeed`.
        hidden: Whether the snake starts invisible.
        penDown: Whether the snake leaves a trace from the start.
        dim: Divides the brightness of everything, at least 1. All snakes share it.

    ```python
    a = Snake(pos=(2, 7), headColor=RED)
    b = Snake(pos=(5, 7), headColor=YELLOW)
    for _ in range(7):
        a.forward()
        b.forward()
    ```
    """

    def __init__(
        self,
        *,
        name: str = "Monty",
        size: int = 4,
        pos: Sequence[int] = (1, 4),
        headColor: Color | int = (255, 0, 0),
        tailColor: Color | int = (0, 200, 0),
        traceColor: Color | int = (0, 0, 255),
        bgColor: Color | int = (0, 0, 0),
        heading: float = 0.0,
        speed: int = 50,
        hidden: bool = False,
        penDown: bool = False,
        dim: float = 1.0,
    ) -> None:
        """Creates a snake and shows it.

        Args:
            name: The name, only for the program itself.
            size: The number of parts including the head, at least 1.
            pos: The position of the head as `(x, y)`. `(0, 0)` is at the top left.
            headColor: The color of the head.
            tailColor: The color of the tail.
            traceColor: The color of the trace. The documentation calls it `penColor`, which the
                board ignores with a message. All snakes share this color.
            bgColor: The color of the background. All snakes share it.
            heading: The direction in degrees. 0 is up, 90 is right, 180 is down and 270 is left.
            speed: From 1 (one step per second) to 100 (no waiting), see `setSpeed`.
            hidden: Whether the snake starts invisible.
            penDown: Whether the snake leaves a trace from the start.
            dim: Divides the brightness of everything, at least 1. All snakes share it.

        ```python
        snake = Snake(size=3, pos=(3, 7), headColor=YELLOW)
        snake.forward(4)
        ```
        """
    def forward(self, steps: int = 1, /) -> None:
        """Moves the snake forward.

        The program waits before each step, see `setSpeed`. After `enableRepaint(False)` it only
        waits once for all steps together.

        Args:
            steps: The number of steps.
        """
    def left(self, angle: float) -> None:
        """Turns the snake to the left.

        Args:
            angle: The angle in degrees. The snake can only move in 8 directions, so multiples
                of 45 make sense. Other angles add up, and the next step goes in the nearest
                direction.
        """
    def right(self, angle: float) -> None:
        """Turns the snake to the right.

        Args:
            angle: The angle in degrees. The snake can only move in 8 directions, so multiples
                of 45 make sense. Other angles add up, and the next step goes in the nearest
                direction.
        """
    def getHeading(self) -> int:
        """Returns the direction of the snake in degrees.

        0 is up, 90 is right, 180 is down and 270 is left.
        """
    def setHeading(self, dir: float) -> None:
        """Sets the direction of the snake.

        The tail stays where it is.

        Args:
            dir: The direction in degrees. 0 is up, 90 is right, 180 is down and 270 is left.
        """
    def getName(self) -> str:
        """Returns the name of the snake."""
    def setName(self, name: str) -> None:
        """Gives the snake a name."""
    def setSpeed(self, speed: int) -> None:
        """Sets how fast the snake moves.

        Args:
            speed: The snake waits `1 - speed / 100` seconds before each step. So 1 is about one
                step per second, 50 is two and 90 is ten. It does not wait at all from 100.
        """
    def getX(self) -> int:
        """Returns the column of the head.

        0 to 7 are on the LEDs, from left to right.
        """
    def getY(self) -> int:
        """Returns the row of the head.

        0 to 7 are on the LEDs, from top to bottom.
        """
    def getPos(self) -> tuple[int, int]:
        """Returns the position of the head as `(x, y)`."""
    def setX(self, x: int) -> None:
        """Moves the whole snake sideways, with the head in a column.

        Args:
            x: The new column of the head. 0 to 7 are on the LEDs, from left to right.
        """
    def setY(self, y: int) -> None:
        """Moves the whole snake up or down, with the head in a row.

        Args:
            y: The new row of the head. 0 to 7 are on the LEDs, from top to bottom.
        """
    def setPos(self, x: int | Sequence[int], y: int | None = None, /) -> None:
        """Moves the whole snake to another position, without steps in between.

        Args:
            x: The new column of the head, or a position `(x, y)` as the only argument.
            y: The new row of the head.
        """
    def penDown(self) -> None:
        """Lets the snake leave a trace from now on.

        It starts at the current position of the head.
        """
    def penUp(self) -> None:
        """Stops the trace of the snake.

        The trace that is already there stays. `clean` removes it.
        """
    def show(self) -> None:
        """Makes the snake visible again after `hide`."""
    def hide(self) -> None:
        """Makes the snake invisible.

        It can still move and leave a trace.
        """
    def hidden(self) -> bool:
        """Returns whether the snake is invisible."""
    def getSize(self) -> int:
        """Returns the length of the snake including its head."""
    @overload
    def setHeadColor(self, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of the head.

        Args:
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def setHeadColor(self, r: int, g: int, b: int, /) -> None:
        """Sets the color of the head.

        Args:
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    @overload
    def setTailColor(self, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of the tail.

        Args:
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def setTailColor(self, r: int, g: int, b: int, /) -> None:
        """Sets the color of the tail.

        Args:
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    @overload
    def setPenColor(self, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of new traces.

        All snakes share it.

        Args:
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def setPenColor(self, r: int, g: int, b: int, /) -> None:
        """Sets the color of new traces.

        All snakes share it.

        Args:
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    @overload
    def setBgColor(self, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of the background.

        All snakes share it.

        Args:
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def setBgColor(self, r: int, g: int, b: int, /) -> None:
        """Sets the color of the background.

        All snakes share it.

        Args:
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    def shortenTail(self) -> None:
        """Removes the last part of the tail.

        Nothing happens if only the head is left.
        """
    def growTail(self) -> None:
        """Makes the tail one part longer.

        `getSize` counts it at once, but it only becomes visible with the next step.
        """
    def intersect(self) -> bool:
        """Returns whether the head is on the tail.

        This is how to notice that the snake bites itself.
        """
    def inPlayground(self) -> bool:
        """Returns whether any part of the snake is on the LEDs."""
    def headInPlayground(self) -> bool:
        """Returns whether the head is on the LEDs."""
    @overload
    def spot(self, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of the background below the head.

        It becomes visible when the snake moves away, and stays also after `clean`. On the board
        this uses the position of the snake of `makeSnake` instead, because of a bug in version
        1.29. There, use `dot` with `getX()` and `getY()`.

        Args:
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def spot(self, r: int, g: int, b: int, /) -> None:
        """Sets the color of the background below the head.

        It becomes visible when the snake moves away, and stays also after `clean`. On the board
        this uses the position of the snake of `makeSnake` instead, because of a bug in version
        1.29. There, use `dot` with `getX()` and `getY()`.

        Args:
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    @overload
    def dot(self, x: int, y: int, r: Color | int, g: None = None, b: None = None, /) -> None:
        """Sets the color of a pixel of the background.

        Snakes and their traces cover it. It stays until another `dot` replaces it, also after
        `clean`.

        Args:
            x: The column, from 0 on the left to 7 on the right.
            y: The row, from 0 at the top to 7 at the bottom.
            r: A color such as `RED` or `(255, 128, 0)`, or a color number.
        """
    @overload
    def dot(self, x: int, y: int, r: int, g: int, b: int, /) -> None:
        """Sets the color of a pixel of the background.

        Snakes and their traces cover it. It stays until another `dot` replaces it, also after
        `clean`.

        Args:
            x: The column, from 0 on the left to 7 on the right.
            y: The row, from 0 at the top to 7 at the bottom.
            r: The red part of the color, from 0 to 255.
            g: The green part, from 0 to 255.
            b: The blue part, from 0 to 255.
        """
    def clean(self) -> None:
        """Removes the trace of the snake.

        The snake itself stays, and so do pixels from `dot` and `spot`.
        """
    def dim(self, dimFactor: float) -> None:
        """Divides the brightness of everything that is shown.

        All snakes share it, and it stays in effect.

        Args:
            dimFactor: 1 is the full brightness, 2 is half of it. Numbers below 1 count as 1.
                Colors never get completely dark: components above 0 stay at least at 1.
        """
    @staticmethod
    def enableRepaint(enable: bool) -> None:
        """Turns on or off that every change updates the LEDs.

        This makes it possible to move several snakes and then to show all of them at once with
        `repaint`. Each update takes at least 0.01 s.

        Args:
            enable: `False` to update the LEDs only with `repaint`, `True` to go back.
        """
    @staticmethod
    def repaint() -> None:
        """Shows the current state of all snakes on the LEDs.

        This is only necessary after `enableRepaint(False)`. It takes 0.01 s.
        """
    @staticmethod
    def dispose() -> None:
        """Releases the memory of the module.

        This does nothing in the simulator. On the board, nothing can be drawn afterwards.
        """
    @deprecated("The board does not have `isHidden`, use `hidden`.")
    def isHidden(self) -> bool:
        """Returns whether the snake is invisible.

        Only the simulator has this name. `hidden` does the same and also works on the
        board.
        """
    @staticmethod
    def rgbToInt(c: Color | int) -> int:
        """Converts `(red, green, blue)` to a color number."""
    @staticmethod
    def intToRGB(c: Color | int) -> Color:
        """Converts a color number to `(red, green, blue)`."""

def clean() -> None:
    """Removes the trace of the snake.

    The snake itself stays, and so do pixels from `dot` and `spot`.
    """

def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown.

    All snakes share it, and it stays in effect.

    Args:
        dimFactor: 1 is the full brightness, 2 is half of it. Numbers below 1 count as 1.
            Colors never get completely dark: components above 0 stay at least at 1.
    """

def dispose() -> None:
    """Releases the memory of the module.

    This does nothing in the simulator. On the board, nothing can be drawn afterwards.
    """

@overload
def dot(x: int, y: int, r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of a pixel of the background.

    Snakes and their traces cover it. It stays until another `dot` replaces it, also after
    `clean`.

    Args:
        x: The column, from 0 on the left to 7 on the right.
        y: The row, from 0 at the top to 7 at the bottom.
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def dot(x: int, y: int, r: int, g: int, b: int, /) -> None:
    """Sets the color of a pixel of the background.

    Snakes and their traces cover it. It stays until another `dot` replaces it, also after
    `clean`.

    Args:
        x: The column, from 0 on the left to 7 on the right.
        y: The row, from 0 at the top to 7 at the bottom.
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """

def enableRepaint(enable: bool) -> None:
    """Turns on or off that every change updates the LEDs.

    This makes it possible to move several snakes and then to show all of them at once with
    `repaint`. Each update takes at least 0.01 s.

    Args:
        enable: `False` to update the LEDs only with `repaint`, `True` to go back.
    """

def forward(steps: int = 1, /) -> None:
    """Moves the snake forward.

    The program waits before each step, see `setSpeed`. After `enableRepaint(False)` it only
    waits once for all steps together.

    Args:
        steps: The number of steps.
    """

def getHeading() -> int:
    """Returns the direction of the snake in degrees.

    0 is up, 90 is right, 180 is down and 270 is left.
    """

def getName() -> str:
    """Returns the name of the snake."""

def getPos() -> tuple[int, int]:
    """Returns the position of the head as `(x, y)`."""

def getSize() -> int:
    """Returns the length of the snake including its head.

    On the board this function returns `None`, because of a bug in version 1.29. The method of
    a `Snake` works there.
    """

def getX() -> int:
    """Returns the column of the head.

    0 to 7 are on the LEDs, from left to right.
    """

def getY() -> int:
    """Returns the row of the head.

    0 to 7 are on the LEDs, from top to bottom.
    """

def growTail() -> None:
    """Makes the tail one part longer.

    `getSize` counts it at once, but it only becomes visible with the next step.
    """

def headInPlayground() -> bool:
    """Returns whether the head is on the LEDs."""

def hidden() -> bool:
    """Returns whether the snake is invisible."""

def hide() -> None:
    """Makes the snake invisible.

    It can still move and leave a trace.
    """

def inPlayground() -> bool:
    """Returns whether any part of the snake is on the LEDs."""

def inTouch(snake1: Snake, snake2: Snake, /) -> bool:
    """Returns whether two snakes overlap.

    It is always `False` if one of them is hidden.
    """

def intersect() -> bool:
    """Returns whether the head is on the tail.

    This is how to notice that the snake bites itself.
    """

@deprecated("The board does not have `isHidden`, use `hidden`.")
def isHidden() -> bool:
    """Returns whether the snake is invisible.

    Only the simulator has this name. `hidden` does the same and also works on the
    board.
    """

@deprecated("The board does not have `isInTouch`, use `inTouch`.")
def isInTouch(snake1: Snake, snake2: Snake, /) -> bool:
    """Returns whether two snakes overlap.

    Only the simulator has this name. `inTouch` does the same and also works on the
    board.
    """

def left(angle: float) -> None:
    """Turns the snake to the left.

    Args:
        angle: The angle in degrees. The snake can only move in 8 directions, so multiples
            of 45 make sense. Other angles add up, and the next step goes in the nearest
            direction.
    """

def makeSnake(
    *,
    name: str = "Monty",
    size: int = 4,
    pos: Sequence[int] = (1, 4),
    headColor: Color | int = (255, 0, 0),
    tailColor: Color | int = (0, 200, 0),
    traceColor: Color | int = (0, 0, 255),
    bgColor: Color | int = (0, 0, 0),
    heading: float = 0.0,
    speed: int = 50,
    hidden: bool = False,
    penDown: bool = False,
    dim: float = 1.0,
) -> None:
    """Creates the snake that the functions of this module control.

    The functions need it, for example `forward`. Without it they raise a `RuntimeError` in the
    simulator, and print a message on the board. Another call creates another snake, and the
    first one stays on the LEDs.

    Args:
        name: The name, only for the program itself.
        size: The number of parts including the head, at least 1.
        pos: The position of the head as `(x, y)`. `(0, 0)` is at the top left.
        headColor: The color of the head.
        tailColor: The color of the tail.
        traceColor: The color of the trace. The documentation calls it `penColor`, which the
            board ignores with a message. All snakes share this color.
        bgColor: The color of the background. All snakes share it.
        heading: The direction in degrees. 0 is up, 90 is right, 180 is down and 270 is left.
        speed: From 1 (one step per second) to 100 (no waiting), see `setSpeed`.
        hidden: Whether the snake starts invisible.
        penDown: Whether the snake leaves a trace from the start.
        dim: Divides the brightness of everything, at least 1. All snakes share it.

    ```python
    makeSnake(size=3, speed=80)
    forward(3)
    right(90)
    forward(3)
    ```
    """

def penDown() -> None:
    """Lets the snake leave a trace from now on.

    It starts at the current position of the head.
    """

def penUp() -> None:
    """Stops the trace of the snake.

    The trace that is already there stays. `clean` removes it.
    """

def repaint() -> None:
    """Shows the current state of all snakes on the LEDs.

    This is only necessary after `enableRepaint(False)`. It takes 0.01 s.
    """

def right(angle: float) -> None:
    """Turns the snake to the right.

    Args:
        angle: The angle in degrees. The snake can only move in 8 directions, so multiples
            of 45 make sense. Other angles add up, and the next step goes in the nearest
            direction.
    """

@overload
def setBgColor(r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of the background.

    All snakes share it.

    Args:
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def setBgColor(r: int, g: int, b: int, /) -> None:
    """Sets the color of the background.

    All snakes share it.

    Args:
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """

@overload
def setHeadColor(r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of the head.

    Args:
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def setHeadColor(r: int, g: int, b: int, /) -> None:
    """Sets the color of the head.

    Args:
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """

def setHeading(dir: float) -> None:
    """Sets the direction of the snake.

    The tail stays where it is.

    Args:
        dir: The direction in degrees. 0 is up, 90 is right, 180 is down and 270 is left.
    """

def setName(name: str) -> None:
    """Gives the snake a name."""

@overload
def setPenColor(r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of new traces.

    All snakes share it.

    Args:
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def setPenColor(r: int, g: int, b: int, /) -> None:
    """Sets the color of new traces.

    All snakes share it.

    Args:
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """

def setPos(x: int | Sequence[int], y: int | None = None, /) -> None:
    """Moves the whole snake to another position, without steps in between.

    Args:
        x: The new column of the head, or a position `(x, y)` as the only argument.
        y: The new row of the head.
    """

def setSpeed(speed: int) -> None:
    """Sets how fast the snake moves.

    Args:
        speed: The snake waits `1 - speed / 100` seconds before each step. So 1 is about one
            step per second, 50 is two and 90 is ten. It does not wait at all from 100.
    """

@overload
def setTailColor(r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of the tail.

    Args:
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def setTailColor(r: int, g: int, b: int, /) -> None:
    """Sets the color of the tail.

    Args:
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """

def setX(x: int) -> None:
    """Moves the whole snake sideways, with the head in a column.

    Args:
        x: The new column of the head. 0 to 7 are on the LEDs, from left to right.
    """

def setY(y: int) -> None:
    """Moves the whole snake up or down, with the head in a row.

    Args:
        y: The new row of the head. 0 to 7 are on the LEDs, from top to bottom.
    """

def shortenTail() -> None:
    """Removes the last part of the tail.

    Nothing happens if only the head is left.
    """

def show() -> None:
    """Makes the snake visible again after `hide`."""

@overload
def spot(r: Color | int, g: None = None, b: None = None, /) -> None:
    """Sets the color of the background below the head.

    It becomes visible when the snake moves away, and stays also after `clean`.

    Args:
        r: A color such as `RED` or `(255, 128, 0)`, or a color number.
    """

@overload
def spot(r: int, g: int, b: int, /) -> None:
    """Sets the color of the background below the head.

    It becomes visible when the snake moves away, and stays also after `clean`.

    Args:
        r: The red part of the color, from 0 to 255.
        g: The green part, from 0 to 255.
        b: The blue part, from 0 to 255.
    """
