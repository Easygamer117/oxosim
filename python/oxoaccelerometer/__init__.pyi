"""Measures how the Oxocard is tilted, and notices taps.

Simulates the module `oxoaccelerometer` 1.15 of TigerJython4Kids.
"""

from collections.abc import Callable
from typing import ClassVar, final

from typing_extensions import deprecated

__all__ = [
    "Accel",
    "Accelerometer",
]

@final
class Accelerometer:
    """The accelerometer of the board. `Accelerometer.create()` returns it.

    There is only one, so calling the class directly raises an error. In the simulator,
    the arrow keys tilt the board and the space bar taps it.

    ```python
    sensor = Accelerometer.create()
    while True:
        x = 3 + sensor.getRoll() // 10
        clear()
        dot(x, 3, GREEN)
        sleep(0.1)
    ```
    """

    SINGLE_CLICK_X: ClassVar[int]
    """For `click_config`: single taps from the side."""
    DOUBLE_CLICK_X: ClassVar[int]
    """For `click_config`: double taps from the side."""
    SINGLE_CLICK_Y: ClassVar[int]
    """For `click_config`: single taps from the front or the back."""
    DOUBLE_CLICK_Y: ClassVar[int]
    """For `click_config`: double taps from the front or the back."""
    SINGLE_CLICK_Z: ClassVar[int]
    """For `click_config`: single taps from above or below."""
    DOUBLE_CLICK_Z: ClassVar[int]
    """For `click_config`: double taps from above or below."""

    @staticmethod
    def create(
        click_callback: Callable[[], object] | None = None,
        *,
        trigger_level: int = 10,
        rearm_time: float = 0.2,
        click_config: int = 21,
    ) -> Accelerometer:
        """Returns the accelerometer, optionally with a function to call on each tap.

        It is always the same object. Another call replaces the function and the
        settings.

        Args:
            click_callback: A function without parameters.
            trigger_level: How strong a tap has to be, from 1 (very light) to 100. This
                has no effect in the simulator.
            rearm_time: How long further taps are ignored after one, in seconds.
            click_config: The kinds of taps that count, combined with `|`. The default is
                a single tap in any direction. This has no effect in the simulator,
                which only has one kind of tap.

        ```python
        def onTap() -> None:
            print("tapped")

        sensor = Accelerometer.create(onTap)
        ```
        """
    @deprecated("The board does not have `get`, use `getValues`.")
    def get(self) -> tuple[float, float, float]:
        """Returns the acceleration as `(x, y, z)` in m/s².

        Only the documentation of the modules has this name. `getValues` does the same
        and also works on the board.
        """
    def getValues(self) -> tuple[float, float, float]:
        """Returns the acceleration in all three directions in m/s².

        The numbers are `(x, y, z)` with 2 decimal places. A board that lies flat
        measures about `(0, 0, 9.81)`, because gravity counts as well.
        """
    def getX(self) -> float:
        """Returns the acceleration to the side in m/s².

        It is positive when the board is tilted to the right, and up to 9.81 if only
        gravity acts on it.
        """
    def getY(self) -> float:
        """Returns the acceleration to the front or back in m/s².

        It is positive when the board is tilted away from the user, and up to 9.81 if
        only gravity acts on it. This is the opposite sign of `getPitch`.
        """
    def getZ(self) -> float:
        """Returns the acceleration up or down in m/s².

        It is 9.81 when the board lies flat, and 0 when it stands on an edge.
        """
    def getRoll(self) -> int:
        """Returns how far the board is tilted to the side in degrees.

        It is a whole number from -90 to 90: 0 when level, positive to the right and
        negative to the left.
        """
    def getPitch(self) -> int:
        """Returns how far the board is tilted to the front or back in degrees.

        It is a whole number: 0 when level, positive towards the user and negative away
        from the user.
        """
    def wasClicked(self) -> bool:
        """Returns whether the board was tapped since the last call.

        This takes 0.01 s, so that loops without `sleep` do not run too fast.
        """
    def getTemperature(self) -> int:
        """Returns the temperature of the sensor in degrees Celsius.

        It is always 25 in the simulator.
        """
    def dispose(self) -> None:
        """Stops the sensor. The function for taps is not called anymore."""

Accel = Accelerometer
"""Another name for `Accelerometer`.

Only the documentation of the modules has this name. The board needs `Accelerometer`.
"""
