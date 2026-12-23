"""The canvas and all drawing functions of `oxocard` and `oxocardext`."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from math import cos, floor, radians, sin

from _oxo import device
from _oxo.color import (
    BLACK,
    CYAN,
    MAGENTA,
    WHITE,
    YELLOW,
    Color,
    RandomColors,
    reduce,
    rgbToInt,
    to_rgb,
)
from _oxo.text import SMALL_HEIGHT, SMALL_WIDTH, big_glyph, small_glyph

RED: Color = (250, 0, 0)
GREEN: Color = (0, 250, 0)
BLUE: Color = (0, 0, 250)
BASE_COLORS: tuple[Color, ...] = (RED, GREEN, BLUE, WHITE, YELLOW, CYAN, MAGENTA)

getRandomColor = RandomColors(BASE_COLORS)

_CANVAS = 24
_WINDOW = 8
_FRAMES = 9

# East, north-east, north, ... as (x, y) steps.
_DIRECTIONS = ((1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1))


class _Grid:
    def __init__(self) -> None:
        self.canvas = [[BLACK] * _CANVAS for _ in range(_CANVAS)]
        self.origin: tuple[int, int] = (_WINDOW, _WINDOW)
        self.dim = 1.0
        self.auto_repaint = True

    def set(self, x: int, y: int, color: Color) -> None:
        """Sets a pixel in window coordinates, if it is on the canvas."""
        x += self.origin[0]
        y += self.origin[1]
        if 0 <= x < _CANVAS and 0 <= y < _CANVAS:
            self.canvas[y][x] = color

    def get(self, x: int, y: int) -> Color:
        x += self.origin[0]
        y += self.origin[1]
        if 0 <= x < _CANVAS and 0 <= y < _CANVAS:
            return self.canvas[y][x]
        return BLACK

    def transform(self, source: Callable[[int, int], tuple[int, int]]) -> None:
        """Moves pixels. `source` maps each canvas position to its origin."""
        old = self.canvas

        def moved(x: int, y: int) -> Color:
            from_x, from_y = source(x, y)
            if 0 <= from_x < _CANVAS and 0 <= from_y < _CANVAS:
                return old[from_y][from_x]
            return BLACK

        self.canvas = [[moved(x, y) for x in range(_CANVAS)] for y in range(_CANVAS)]

    def render(self) -> None:
        frame = bytearray()
        for y in range(_WINDOW):
            for x in range(_WINDOW):
                color = self.get(x, y)
                frame.extend(color if self.dim == 1 else reduce(color, self.dim))
        device.show(bytes(frame))

    def changed(self) -> None:
        if self.auto_repaint:
            self.render()


_grid = _Grid()


def _fill(left: int, top: int, size: int, color: Color) -> None:
    for y in range(top, top + size):
        for x in range(left, left + size):
            if 0 <= x < _CANVAS and 0 <= y < _CANVAS:
                _grid.canvas[y][x] = color
    _grid.changed()


def _frame_origin(frameNumber: int) -> tuple[int, int]:
    if not 0 <= frameNumber < _FRAMES:
        raise ValueError(f"frame number must be in 0..{_FRAMES - 1}, got {frameNumber}")
    return (frameNumber % 3 * _WINDOW, frameNumber // 3 * _WINDOW)


def _direction(dir: int) -> tuple[int, int]:
    if not 0 <= dir < len(_DIRECTIONS):
        raise ValueError(f"direction must be in 0..7, got {dir}")
    return _DIRECTIONS[dir]


def clear(color: Color | int = BLACK) -> None:
    _fill(0, 0, _CANVAS, to_rgb(color))


def clearWindow(color: Color | int = BLACK) -> None:
    """Fills the visible part of the canvas."""
    _fill(*_grid.origin, _WINDOW, to_rgb(color))


def clearFrame(frameNumber: int, color: Color | int = BLACK) -> None:
    """Fills one of the 9 frames of the canvas."""
    _fill(*_frame_origin(frameNumber), _WINDOW, to_rgb(color))


def setOrigin(x: int | Sequence[int], y: int | None = None) -> None:
    """Moves the window to a canvas position, given as `x, y` or as a point."""
    if isinstance(x, int):
        if y is None:
            raise TypeError("setOrigin() needs x and y, or a point")
        _grid.origin = (x, y)
    else:
        _grid.origin = (x[0], x[1])
    _grid.changed()


def getOrigin() -> tuple[int, int]:
    return _grid.origin


def setFrame(frameNumber: int) -> None:
    """Moves the window to one of the 9 frames of the canvas."""
    setOrigin(_frame_origin(frameNumber))


def dim(dimFactor: float) -> None:
    """Divides the brightness of everything that is shown."""
    if dimFactor < 1:
        raise ValueError("the dim factor must be at least 1")
    _grid.dim = dimFactor
    _grid.changed()


def enableRepaint(enable: bool) -> None:
    """Turns automatic rendering after each drawing operation on or off."""
    _grid.auto_repaint = enable


def repaint() -> None:
    _grid.render()


def dot(x: int, y: int, color: Color | int) -> None:
    _grid.set(x, y, to_rgb(color))
    _grid.changed()


def line(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws a line. `dir` is 0 for east, 1 for north-east, up to 7."""
    rgb = to_rgb(color)
    dx, dy = _direction(dir)
    for i in range(length):
        _grid.set(x + i * dx, y + i * dy, rgb)
    _grid.changed()


def arrow(x: int, y: int, dir: int, length: int, color: Color | int) -> None:
    """Draws an arrow that starts at a position. For `dir`, see `line`."""
    rgb = to_rgb(color)
    dx, dy = _direction(dir)
    for i in range(length):
        _grid.set(x + i * dx, y + i * dy, rgb)
    tip_x = x + (length - 1) * dx
    tip_y = y + (length - 1) * dy
    for side in (3, 5):
        dx, dy = _DIRECTIONS[(dir + side) % 8]
        for i in range(1, min(length, 3)):
            _grid.set(tip_x + i * dx, tip_y + i * dy, rgb)
    _grid.changed()


def rectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None:
    rgb = to_rgb(color)
    for y in range(h):
        for x in range(w):
            if x in (0, w - 1) or y in (0, h - 1):
                _grid.set(ulx + x, uly + y, rgb)
    _grid.changed()


def fillRectangle(ulx: int, uly: int, w: int, h: int, color: Color | int) -> None:
    rgb = to_rgb(color)
    for y in range(h):
        for x in range(w):
            _grid.set(ulx + x, uly + y, rgb)
    _grid.changed()


def _circle_points(r: int) -> list[tuple[int, int]]:
    """Returns one eighth of a circle around (0, 0)."""
    points: list[tuple[int, int]] = []
    x = r
    y = 0
    error = 1 - r
    while y <= x:
        points.append((x, y))
        y += 1
        if error < 0:
            error += 2 * y + 1
        else:
            x -= 1
            error += 2 * (y - x) + 1
    return points


def circle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None:
    rgb = to_rgb(color)
    for a, b in _circle_points(r):
        for x, y in ((a, b), (b, a)):
            for sx in (x, -x):
                for sy in (y, -y):
                    _grid.set(xcenter + sx, ycenter + sy, rgb)
    _grid.changed()


def fillCircle(xcenter: int, ycenter: int, r: int, color: Color | int) -> None:
    rgb = to_rgb(color)
    for a, b in _circle_points(r):
        for width, height in ((a, b), (b, a)):
            for x in range(-width, width + 1):
                _grid.set(xcenter + x, ycenter + height, rgb)
                _grid.set(xcenter + x, ycenter - height, rgb)
    _grid.changed()


def getColor(x: int, y: int) -> Color:
    """Returns the color of a pixel. Outside of the canvas it is black."""
    return _grid.get(x, y)


def getColorInt(x: int, y: int) -> int:
    """Returns the color number of a pixel. Outside of the canvas it is 0."""
    return rgbToInt(_grid.get(x, y))


def image(matrix: Sequence[Sequence[Color | int]]) -> None:
    """Draws rows of colors, starting at the top left of the window."""
    for y, row in enumerate(matrix):
        for x, color in enumerate(row):
            _grid.set(x, y, to_rgb(color))
    _grid.changed()


def getArray() -> tuple[tuple[Color, ...], ...]:
    return tuple(tuple(row) for row in _grid.canvas)


def translate(vector: Sequence[int]) -> None:
    dx, dy = vector
    _grid.transform(lambda x, y: (x - dx, y - dy))
    _grid.changed()


def rotate(centerx: int, centery: int, angle: float) -> None:
    """Rotates the canvas clockwise around a position, in degrees."""
    center_x = centerx + _grid.origin[0]
    center_y = centery + _grid.origin[1]
    c = cos(radians(angle))
    s = sin(radians(angle))

    def source(x: int, y: int) -> tuple[int, int]:
        dx = x - center_x
        dy = y - center_y
        return (
            floor(center_x + c * dx + s * dy + 0.5),
            floor(center_y - s * dx + c * dy + 0.5),
        )

    _grid.transform(source)
    _grid.changed()


def _big_columns(text: str) -> list[int]:
    """Returns the columns of a text as bit masks, with the top row in bit 0."""
    columns: list[int] = []
    for char in text:
        rows = big_glyph(char)
        for x in range(8):
            columns.append(sum((rows[y] >> x & 1) << y for y in range(8)))
    return columns


def _small_columns(text: str) -> list[int]:
    columns: list[int] = []
    for char in text:
        rows = small_glyph(char)
        for x in range(SMALL_WIDTH):
            columns.append(sum((rows[y][x] == "#") << y for y in range(SMALL_HEIGHT)))
        columns.append(0)
    return columns


def _draw_columns(x: int, y: int, columns: list[int], color: Color) -> None:
    for i, column in enumerate(columns):
        for row in range(8):
            if column >> row & 1:
                _grid.set(x + i, y + row, color)


def _clear_text(color: Color) -> None:
    for y in range(_WINDOW):
        for x in range(_WINDOW):
            _grid.set(x, y, color)


def insertBigChar(
    char: str,
    charColor: Color | int = WHITE,
    bgColor: Color | int = BLACK,
) -> None:
    _clear_text(to_rgb(bgColor))
    _draw_columns(0, 0, _big_columns(char[:1]), to_rgb(charColor))
    _grid.changed()


def display(
    chars: str | float,
    charColor: Color | int = WHITE,
    bgColor: Color | int = BLACK,
) -> None:
    """Shows up to two characters. The sign of a number is below its digits."""
    rgb = to_rgb(charColor)
    text = str(chars)
    negative = not isinstance(chars, str) and chars < 0
    if negative:
        text = text[1:]
    _clear_text(to_rgb(bgColor))
    _draw_columns(1, 1, _small_columns(text[:2].rjust(2)), rgb)
    if negative:
        for x in range(1, 1 + SMALL_WIDTH):
            _grid.set(x, 7, rgb)
    _grid.changed()


def _scroll(columns: list[int], y: int, color: Color, bg: Color, speed: int) -> None:
    if not 1 <= speed <= 12:
        raise ValueError(f"speed must be in 1..12, got {speed}")
    padded = [0] * _WINDOW + columns + [0] * _WINDOW
    for start in range(len(padded) - _WINDOW + 1):
        _clear_text(bg)
        _draw_columns(0, y, padded[start : start + _WINDOW], color)
        _grid.render()
        device.sleep(0.3 / speed)


def bigTextScroll(
    text: str,
    textColor: Color | int = WHITE,
    bgColor: Color | int = BLACK,
    speed: int = 6,
) -> None:
    """Scrolls a text with the large font. `speed` is in 1..12."""
    _scroll(_big_columns(text), 0, to_rgb(textColor), to_rgb(bgColor), speed)


def smallTextScroll(
    text: str,
    textColor: Color | int = (150, 150, 150),
    bgColor: Color | int = BLACK,
    speed: int = 5,
) -> None:
    """Scrolls a text with the small font. `speed` is in 1..12."""
    _scroll(_small_columns(text), 1, to_rgb(textColor), to_rgb(bgColor), speed)


def dispose() -> None:
    """Releases all resources. There is nothing to release in the simulator."""
