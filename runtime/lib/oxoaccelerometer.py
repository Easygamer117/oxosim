from __future__ import annotations

from collections.abc import Callable
from math import cos, radians, sin
from time import monotonic

from _oxo import device, events

__all__ = ["Accel", "Accelerometer"]

_GRAVITY = 9.81


class Accelerometer:
    """The accelerometer. Use `Accelerometer.create()` to get one."""

    SINGLE_CLICK_X = 1
    DOUBLE_CLICK_X = 2
    SINGLE_CLICK_Y = 4
    DOUBLE_CLICK_Y = 8
    SINGLE_CLICK_Z = 16
    DOUBLE_CLICK_Z = 32

    def __init__(self, callback: Callable[[], object] | None, rearm_time: float) -> None:
        self._callback = callback
        self._rearm_time = rearm_time
        self._armed_at = 0.0
        self._seen = device.tap_count()
        if callback is not None:
            events.register(events.TAP, self._on_tap)

    @staticmethod
    def create(
        callback: Callable[[], object] | None = None,
        trigger_level: int = 10,
        rearm_time: float = 0.2,
        click_config: int = SINGLE_CLICK_X | SINGLE_CLICK_Y | SINGLE_CLICK_Z,
    ) -> "Accelerometer":
        """Creates a sensor, optionally with a function to call on each tap.

        The simulator has a single kind of tap, so `trigger_level` and
        `click_config` have no effect.
        """
        return Accelerometer(callback, rearm_time)

    def _on_tap(self) -> None:
        now = monotonic()
        if self._callback is not None and now >= self._armed_at:
            self._armed_at = now + self._rearm_time
            self._callback()

    def get(self) -> tuple[float, float, float]:
        """Returns the acceleration in x, y and z direction in m/s^2."""
        roll, pitch = (radians(angle) for angle in device.tilt())
        return (
            _GRAVITY * sin(roll) * cos(pitch),
            _GRAVITY * sin(pitch),
            _GRAVITY * cos(roll) * cos(pitch),
        )

    def getValues(self) -> tuple[float, float, float]:
        return self.get()

    def getX(self) -> float:
        """Returns the acceleration in x direction in m/s^2."""
        return self.get()[0]

    def getY(self) -> float:
        """Returns the acceleration in y direction in m/s^2."""
        return self.get()[1]

    def getZ(self) -> float:
        """Returns the acceleration in z direction in m/s^2."""
        return self.get()[2]

    def getRoll(self) -> float:
        """Returns the sideways tilt in degrees, positive to the right."""
        return device.tilt()[0]

    def getPitch(self) -> float:
        """Returns the forward tilt in degrees, positive away from the user."""
        return device.tilt()[1]

    def wasClicked(self) -> bool:
        """Returns whether the board was tapped since the last call."""
        count = device.tap_count()
        clicked = count != self._seen
        self._seen = count
        return clicked

    def getTemperature(self) -> float:
        """Returns the temperature in degrees Celsius, always 25 here."""
        return 25.0

    def dispose(self) -> None:
        self._callback = None


Accel = Accelerometer
