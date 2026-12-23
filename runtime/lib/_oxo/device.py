"""The connection to the simulator.

Messages are lines of text. Without a display, only the input is connected, so
that the program ends together with the simulator.
"""

from __future__ import annotations

import os
import signal
import threading
from time import sleep

from _oxo import events

__all__ = [
    "connect",
    "is_pressed",
    "press_count",
    "set_tone",
    "show",
    "sleep",
    "tap_count",
    "tilt",
]

_pressed = [False] * 6
_presses = [0] * 6
_taps = 0
_tilt = (0.0, 0.0)
_output: int | None = None


def connect(display: bool) -> None:
    """Takes over stdin, and with a display also stdout. Prints go to stderr then."""
    global _output
    source = os.dup(0)
    null = os.open(os.devnull, os.O_RDONLY)
    os.dup2(null, 0)
    os.close(null)
    if display:
        _output = os.dup(1)
        os.dup2(2, 1)
        signal.signal(signal.SIGINT, lambda _signal, _frame: events.dispatch())
    threading.Thread(target=_receive, args=(source,), daemon=True).start()


def _receive(source: int) -> None:
    buffer = b""
    while data := os.read(source, 4096):
        *lines, buffer = (buffer + data).split(b"\n")
        for line in lines:
            _handle(line.decode().split())
    # The simulator is gone.
    os._exit(1)


def _handle(message: list[str]) -> None:
    global _taps, _tilt
    kind, *values = message
    if kind == "press":
        button = int(values[0])
        _pressed[button] = True
        _presses[button] += 1
        events.post(button)
    elif kind == "release":
        _pressed[int(values[0])] = False
    elif kind == "tap":
        _taps += 1
        events.post(events.TAP)
    elif kind == "tilt":
        _tilt = (float(values[0]), float(values[1]))


def _send(message: str) -> None:
    if _output is not None:
        os.write(_output, message.encode())


def show(frame: bytes) -> None:
    _send(f"frame {frame.hex()}\n")


def set_tone(frequency: float) -> None:
    _send(f"tone {float(frequency)}\n")


def is_pressed(button: int) -> bool:
    return _pressed[button]


def press_count(button: int) -> int:
    return _presses[button]


def tap_count() -> int:
    return _taps


def tilt() -> tuple[float, float]:
    return _tilt
