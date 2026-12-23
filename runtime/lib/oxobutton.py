from collections.abc import Callable

import _oxosim
from _oxo import events

__all__ = [
    "BUTTON_L1",
    "BUTTON_L2",
    "BUTTON_L3",
    "BUTTON_R1",
    "BUTTON_R2",
    "BUTTON_R3",
    "Button",
]

BUTTON_L1 = 0
BUTTON_L2 = 1
BUTTON_L3 = 2
BUTTON_R1 = 3
BUTTON_R2 = 4
BUTTON_R3 = 5


class Button:
    def __init__(
        self,
        buttonID: int,
        callback: Callable[[int], object] | None = None,
    ) -> None:
        self._id = buttonID
        self._seen = _oxosim.press_count(buttonID)
        if callback is not None:
            handler = callback
            events.register(buttonID, lambda: handler(buttonID))

    def isPressed(self) -> bool:
        return _oxosim.is_pressed(self._id)

    def wasPressed(self) -> bool:
        """Returns whether the button was pressed since the last call."""
        count = _oxosim.press_count(self._id)
        pressed = count != self._seen
        self._seen = count
        return pressed
