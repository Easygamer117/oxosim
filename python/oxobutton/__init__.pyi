"""Reads the buttons of the Oxocard."""

from collections.abc import Callable
from typing import Final

__all__ = [
    "BUTTON_L1",
    "BUTTON_L2",
    "BUTTON_L3",
    "BUTTON_R1",
    "BUTTON_R2",
    "BUTTON_R3",
    "Button",
]

BUTTON_L1: Final = 0
BUTTON_L2: Final = 1
BUTTON_L3: Final = 2
BUTTON_R1: Final = 3
BUTTON_R2: Final = 4
BUTTON_R3: Final = 5

class Button:
    """One of the buttons, optionally with a function to call when it is pressed."""

    def __init__(self, buttonID: int, callback: Callable[[int], object] | None = None) -> None: ...
    def isPressed(self) -> bool: ...
    def wasPressed(self) -> bool:
        """Returns whether the button was pressed since the last call."""
