from __future__ import annotations

from random import shuffle

Color = tuple[int, int, int]

BLACK: Color = (0, 0, 0)
WHITE: Color = (255, 255, 255)
YELLOW: Color = (255, 255, 0)
CYAN: Color = (0, 255, 255)
MAGENTA: Color = (255, 0, 255)

_positions: list[tuple[int, int]] = []


def rgbToInt(color: Color) -> int:
    """Converts an RGB tuple to a color number."""
    r, g, b = color
    return r << 16 | g << 8 | b


def intToRGB(color: int) -> Color:
    """Converts a color number to an RGB tuple."""
    return (color >> 16 & 255, color >> 8 & 255, color & 255)


def to_rgb(color: Color | int) -> Color:
    if isinstance(color, int):
        return intToRGB(color)
    r, g, b = color
    if not (0 <= r <= 255 and 0 <= g <= 255 and 0 <= b <= 255):
        raise ValueError(f"color components must be in 0..255, got {color}")
    return (r, g, b)


def reduce(color: Color, r: float) -> Color:
    """Divides all components by `r`, keeping those above 0 at least at 1."""
    if r <= 0:
        raise ValueError("the reduction must be positive")
    red, green, blue = (max(1, int(c / r)) if c > 0 else 0 for c in color)
    return (red, green, blue)


def getRandomPos() -> tuple[int, int]:
    """Returns a random position. All 64 are used before one repeats."""
    if not _positions:
        _positions.extend((x, y) for x in range(8) for y in range(8))
        shuffle(_positions)
    return _positions.pop()


class RandomColors:
    """Returns random colors. All are used before one repeats."""

    def __init__(self, colors: tuple[Color, ...]) -> None:
        self._colors = colors
        self._left: list[Color] = []

    def __call__(self) -> Color:
        if not self._left:
            self._left.extend(self._colors)
            shuffle(self._left)
        return self._left.pop()
