"""Reads the accelerometer of the Oxocard."""

from collections.abc import Callable
from typing import ClassVar

__all__ = [
    "Accel",
    "Accelerometer",
]

class Accelerometer:
    """The accelerometer. Use `Accelerometer.create()` to get one."""

    SINGLE_CLICK_X: ClassVar[int]
    DOUBLE_CLICK_X: ClassVar[int]
    SINGLE_CLICK_Y: ClassVar[int]
    DOUBLE_CLICK_Y: ClassVar[int]
    SINGLE_CLICK_Z: ClassVar[int]
    DOUBLE_CLICK_Z: ClassVar[int]

    def __init__(
        self, callback: Callable[[], object] | None = None, rearm_time: float = 0.2
    ) -> None: ...
    @staticmethod
    def create(
        callback: Callable[[], object] | None = None,
        trigger_level: int = 10,
        rearm_time: float = 0.2,
        click_config: int = 21,
    ) -> Accelerometer:
        """Creates a sensor, optionally with a function to call on each tap.

        The simulator has a single kind of tap, so `trigger_level` and
        `click_config` have no effect.
        """
    def get(self) -> tuple[float, float, float]:
        """Returns the acceleration in x, y and z direction in m/s^2."""
    def getValues(self) -> tuple[float, float, float]: ...
    def getX(self) -> float:
        """Returns the acceleration in x direction in m/s^2."""
    def getY(self) -> float:
        """Returns the acceleration in y direction in m/s^2."""
    def getZ(self) -> float:
        """Returns the acceleration in z direction in m/s^2."""
    def getRoll(self) -> float:
        """Returns the sideways tilt in degrees, positive to the right."""
    def getPitch(self) -> float:
        """Returns the forward tilt in degrees, positive away from the user."""
    def wasClicked(self) -> bool:
        """Returns whether the board was tapped since the last call."""
    def getTemperature(self) -> float:
        """Returns the temperature in degrees Celsius, always 25 here."""
    def dispose(self) -> None: ...

Accel = Accelerometer
