"""Moves snakes over the 8x8 LED matrix, similar to turtle graphics."""

from __future__ import annotations

from collections.abc import Sequence
from typing import overload

from _oxo import device
from _oxo.color import (
    BLACK,
    CYAN,
    MAGENTA,
    WHITE,
    YELLOW,
    Color,
    RandomColors,
    getRandomPos,
    intToRGB,
    reduce,
    rgbToInt,
    to_rgb,
)
from _oxo.device import sleep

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

RED: Color = (255, 0, 0)
GREEN: Color = (0, 255, 0)
BLUE: Color = (0, 0, 255)
BASE_COLORS: tuple[Color, ...] = (RED, GREEN, BLUE, WHITE, YELLOW, CYAN, MAGENTA)

getRandomColor = RandomColors(BASE_COLORS)
reduceBrightness = reduce

_SIZE = 8

# (x, y) steps for headings of 0, 45, 90, ... degrees clockwise from north.
_STEPS = ((0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1))


class _Playground:
    def __init__(self) -> None:
        self.background: Color = BLACK
        self.traces: dict[tuple[int, int], Color] = {}
        self.snakes: list[Snake] = []
        self.dim = 1.0
        self.auto_repaint = True

    def render(self) -> None:
        pixels = dict(self.traces)
        for snake in self.snakes:
            if not snake._hidden:
                for segment in reversed(snake._segments[1:]):
                    pixels[segment] = snake._tail_color
                pixels[snake._segments[0]] = snake._head_color
        frame = bytearray()
        for y in range(_SIZE):
            for x in range(_SIZE):
                color = pixels.get((x, y), self.background)
                frame.extend(color if self.dim == 1 else reduce(color, self.dim))
        device.show(bytes(frame))

    def changed(self) -> None:
        if self.auto_repaint:
            self.render()


_playground = _Playground()


def _color(r: Color | int, g: int | None, b: int | None) -> Color:
    if isinstance(r, int) and g is not None and b is not None:
        return to_rgb((r, g, b))
    return to_rgb(r)


def _heading_index(angle: float) -> int:
    return round(angle / 45) % 8


class Snake:
    def __init__(
        self,
        name: str = "Monty",
        size: int = 4,
        pos: tuple[int, int] = (1, 4),
        headColor: Color = (100, 0, 5),
        tailColor: Color = (0, 70, 5),
        penColor: Color = (0, 0, 30),
        bgColor: Color = BLACK,
        heading: float = 0,
        speed: int = 50,
        hidden: bool = False,
        penDown: bool = False,
        dim: float = 1,
    ) -> None:
        if size < 1:
            raise ValueError("a snake needs at least a head")
        self._name = name
        self._heading = _heading_index(heading)
        dx, dy = _STEPS[self._heading]
        x, y = pos
        self._segments = [(x - i * dx, y - i * dy) for i in range(size)]
        self._head_color = to_rgb(headColor)
        self._tail_color = to_rgb(tailColor)
        self._pen_color = to_rgb(penColor)
        self._speed = speed
        self._hidden = hidden
        self._pen_down = penDown
        self._growth = 0
        _playground.background = to_rgb(bgColor)
        _playground.dim = dim
        _playground.snakes.append(self)
        _playground.changed()

    def forward(self, steps: int = 1) -> None:
        # The snake that moved last is on top.
        _playground.snakes.remove(self)
        _playground.snakes.append(self)
        for _ in range(steps):
            x, y = self._segments[0]
            if self._pen_down:
                _playground.traces[x, y] = self._pen_color
            dx, dy = _STEPS[self._heading]
            self._segments.insert(0, (x + dx, y + dy))
            if self._growth > 0:
                self._growth -= 1
            else:
                self._segments.pop()
            if _playground.auto_repaint:
                self._show_step()
        if not _playground.auto_repaint:
            self._pause()

    def _show_step(self) -> None:
        _playground.render()
        self._pause()

    def _pause(self) -> None:
        # A speed of 50 is about 3 steps per second, 100 is about 20.
        device.sleep(max(0, 110 - self._speed) * 0.005)

    def left(self, angle: float) -> None:
        """Turns counterclockwise, in steps of 45 degrees."""
        self._heading = (self._heading - _heading_index(angle)) % 8

    def right(self, angle: float) -> None:
        """Turns clockwise, in steps of 45 degrees."""
        self._heading = (self._heading + _heading_index(angle)) % 8

    def getHeading(self) -> int:
        """Returns the direction in degrees clockwise from north."""
        return self._heading * 45

    def setHeading(self, dir: float) -> None:
        """Sets the direction in degrees clockwise from north."""
        self._heading = _heading_index(dir)

    def getName(self) -> str:
        return self._name

    def setName(self, name: str) -> None:
        self._name = name

    def setSpeed(self, speed: int) -> None:
        self._speed = speed

    def getX(self) -> int:
        return self._segments[0][0]

    def getY(self) -> int:
        return self._segments[0][1]

    def getPos(self) -> tuple[int, int]:
        return self._segments[0]

    def setPos(self, x: int | Sequence[int], y: int | None = None) -> None:
        """Moves the whole snake, with the head at `x, y` or at a point."""
        if not isinstance(x, int):
            new_x, new_y = x
        elif y is not None:
            new_x, new_y = x, y
        else:
            raise TypeError("setPos() needs x and y, or a point")
        old_x, old_y = self._segments[0]
        dx = new_x - old_x
        dy = new_y - old_y
        self._segments = [(x + dx, y + dy) for x, y in self._segments]
        _playground.changed()

    def penDown(self) -> None:
        self._pen_down = True

    def penUp(self) -> None:
        self._pen_down = False

    def show(self) -> None:
        self._hidden = False
        _playground.changed()

    def hide(self) -> None:
        """Makes the snake invisible. It can still move and leave a trace."""
        self._hidden = True
        _playground.changed()

    def isHidden(self) -> bool:
        return self._hidden

    def getSize(self) -> int:
        """Returns the length including the head."""
        return len(self._segments)

    @overload
    def setHeadColor(self, r: Color | int) -> None: ...
    @overload
    def setHeadColor(self, r: int, g: int, b: int) -> None: ...
    def setHeadColor(self, r: Color | int, g: int | None = None, b: int | None = None) -> None:
        self._head_color = _color(r, g, b)
        _playground.changed()

    @overload
    def setTailColor(self, r: Color | int) -> None: ...
    @overload
    def setTailColor(self, r: int, g: int, b: int) -> None: ...
    def setTailColor(self, r: Color | int, g: int | None = None, b: int | None = None) -> None:
        self._tail_color = _color(r, g, b)
        _playground.changed()

    @overload
    def setPenColor(self, r: Color | int) -> None: ...
    @overload
    def setPenColor(self, r: int, g: int, b: int) -> None: ...
    def setPenColor(self, r: Color | int, g: int | None = None, b: int | None = None) -> None:
        self._pen_color = _color(r, g, b)

    def shortenTail(self) -> None:
        """Removes the last segment, but never the head."""
        if len(self._segments) > 1:
            self._segments.pop()
            _playground.changed()

    def growTail(self) -> None:
        """Adds a segment, which appears with the next step."""
        self._growth += 1

    def intersect(self) -> bool:
        """Returns whether the head is on the tail."""
        return self._segments[0] in self._segments[1:]

    def inPlayground(self) -> bool:
        return any(_is_visible(segment) for segment in self._segments)

    def headInPlayground(self) -> bool:
        return _is_visible(self._segments[0])

    @overload
    def spot(self, r: Color | int) -> None: ...
    @overload
    def spot(self, r: int, g: int, b: int) -> None: ...
    def spot(self, r: Color | int, g: int | None = None, b: int | None = None) -> None:
        """Colors the background below the head."""
        _playground.traces[self._segments[0]] = _color(r, g, b)
        _playground.changed()

    def dispose(self) -> None:
        if self in _playground.snakes:
            _playground.snakes.remove(self)


def _is_visible(position: tuple[int, int]) -> bool:
    x, y = position
    return 0 <= x < _SIZE and 0 <= y < _SIZE


@overload
def setBgColor(r: Color | int) -> None: ...
@overload
def setBgColor(r: int, g: int, b: int) -> None: ...
def setBgColor(r: Color | int, g: int | None = None, b: int | None = None) -> None:
    _playground.background = _color(r, g, b)
    _playground.changed()


@overload
def dot(x: int, y: int, r: Color | int) -> None: ...
@overload
def dot(x: int, y: int, r: int, g: int, b: int) -> None: ...
def dot(x: int, y: int, r: Color | int, g: int | None = None, b: int | None = None) -> None:
    """Colors a pixel of the background."""
    _playground.traces[x, y] = _color(r, g, b)
    _playground.changed()


def clean() -> None:
    """Removes all traces, but not the snakes."""
    _playground.traces.clear()
    _playground.changed()


def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown."""
    if dimFactor < 1:
        raise ValueError("the dim factor must be at least 1")
    _playground.dim = dimFactor
    _playground.changed()


def enableRepaint(enable: bool) -> None:
    """Turns automatic rendering after each step on or off."""
    _playground.auto_repaint = enable


def repaint() -> None:
    _playground.render()


def isInTouch(snake1: Snake, snake2: Snake) -> bool:
    return any(segment in snake2._segments for segment in snake1._segments)


_snake: Snake | None = None


def _current() -> Snake:
    if _snake is None:
        raise RuntimeError("there is no snake yet, call makeSnake() first")
    return _snake


def makeSnake(
    name: str = "Monty",
    size: int = 4,
    pos: tuple[int, int] = (1, 4),
    headColor: Color = (255, 0, 0),
    tailColor: Color = (0, 200, 0),
    penColor: Color = (0, 0, 255),
    bgColor: Color = BLACK,
    heading: float = 0,
    speed: int = 50,
    hidden: bool = False,
    penDown: bool = False,
    dim: float = 1,
) -> None:
    """Creates the snake that all functions of this module refer to."""
    global _snake
    if _snake is not None:
        _snake.dispose()
    _snake = Snake(
        name,
        size,
        pos,
        headColor,
        tailColor,
        penColor,
        bgColor,
        heading,
        speed,
        hidden,
        penDown,
        dim,
    )


def forward(steps: int = 1) -> None:
    _current().forward(steps)


def left(angle: float) -> None:
    _current().left(angle)


def right(angle: float) -> None:
    _current().right(angle)


def getHeading() -> int:
    return _current().getHeading()


def setHeading(dir: float) -> None:
    _current().setHeading(dir)


def getName() -> str:
    return _current().getName()


def setName(name: str) -> None:
    _current().setName(name)


def setSpeed(speed: int) -> None:
    _current().setSpeed(speed)


def getX() -> int:
    return _current().getX()


def getY() -> int:
    return _current().getY()


def getPos() -> tuple[int, int]:
    return _current().getPos()


def setPos(x: int | Sequence[int], y: int | None = None) -> None:
    _current().setPos(x, y)


def penDown() -> None:
    _current().penDown()


def penUp() -> None:
    _current().penUp()


def show() -> None:
    _current().show()


def hide() -> None:
    _current().hide()


def isHidden() -> bool:
    return _current().isHidden()


def getSize() -> int:
    return _current().getSize()


@overload
def setHeadColor(r: Color | int) -> None: ...
@overload
def setHeadColor(r: int, g: int, b: int) -> None: ...
def setHeadColor(r: Color | int, g: int | None = None, b: int | None = None) -> None:
    _current().setHeadColor(_color(r, g, b))


@overload
def setTailColor(r: Color | int) -> None: ...
@overload
def setTailColor(r: int, g: int, b: int) -> None: ...
def setTailColor(r: Color | int, g: int | None = None, b: int | None = None) -> None:
    _current().setTailColor(_color(r, g, b))


@overload
def setPenColor(r: Color | int) -> None: ...
@overload
def setPenColor(r: int, g: int, b: int) -> None: ...
def setPenColor(r: Color | int, g: int | None = None, b: int | None = None) -> None:
    _current().setPenColor(_color(r, g, b))


def shortenTail() -> None:
    _current().shortenTail()


def growTail() -> None:
    _current().growTail()


def intersect() -> bool:
    return _current().intersect()


def inPlayground() -> bool:
    return _current().inPlayground()


def headInPlayground() -> bool:
    return _current().headInPlayground()


@overload
def spot(r: Color | int) -> None: ...
@overload
def spot(r: int, g: int, b: int) -> None: ...
def spot(r: Color | int, g: int | None = None, b: int | None = None) -> None:
    _current().spot(_color(r, g, b))


def dispose() -> None:
    _current().dispose()
