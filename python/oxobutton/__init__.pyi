"""Reads the 6 buttons of the Oxocard.

Simulates the module `oxobutton` 2.2 of TigerJython4Kids.
"""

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
"""The top button on the left, the key `q` in the simulator."""
BUTTON_L2: Final = 32
"""The outer one of the two lower buttons on the left, the key `a` in the simulator."""
BUTTON_L3: Final = 33
"""The inner one of the two lower buttons on the left, the key `s` in the simulator."""
BUTTON_R1: Final = 14
"""The top button on the right, the key `o` in the simulator."""
BUTTON_R2: Final = 13
"""The outer one of the two lower buttons on the right, the key `l` in the simulator."""
BUTTON_R3: Final = 27
"""The inner one of the two lower buttons on the right, the key `k` in the simulator."""

class Button:
    """One of the buttons of the board.

    There are two ways to use it: ask with `isPressed` or `wasPressed` in a loop, or
    pass a function that runs on each click.

    Create only one object for each button. A second one for the same button takes over
    from the first one, whose `wasPressed` and `buttonClick` then stop working.

    Args:
        pinNumber: Which button it is, for example `BUTTON_L1`.
        buttonClick: A function to call when the button is released. It gets the number
            of the button, so one function can serve several buttons.

    ```python
    button = Button(BUTTON_L1)
    while not button.wasPressed():
        dot(3, 3, getRandomColor())
        sleep(0.5)
    ```

    ```python
    def onClick(pin: int) -> None:
        print("clicked", pin)

    Button(BUTTON_R1, onClick)
    while True:
        sleep(1)
    ```
    """

    def __init__(self, pinNumber: int, buttonClick: Callable[[int], object] | None = None) -> None:
        """Connects to one of the buttons.

        Args:
            pinNumber: Which button it is, for example `BUTTON_L1`.
            buttonClick: A function to call when the button is released. It gets the
                number of the button, and interrupts the program while it runs. The
                board ignores all buttons for 0.2 s after each change, so a very quick
                click may not call it there.

        Create only one object for each button, because a second one takes over from it.

        ```python
        button = Button(BUTTON_L1)
        while not button.wasPressed():
            dot(3, 3, getRandomColor())
            sleep(0.5)
        ```
        """
    def isPressed(self) -> bool:
        """Returns whether the button is down right now.

        This takes 0.01 s, so that loops without `sleep` do not run too fast.
        """
    def wasPressed(self) -> bool:
        """Returns whether the button was pressed since the last call.

        This also notices clicks that are over already. It takes 0.01 s, so that loops
        without `sleep` do not run too fast.
        """
