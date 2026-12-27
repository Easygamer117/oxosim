"""Records what the original modules do on the board, for `test_board.py`.

    .venv/bin/python -I tests/board/record.py path/to/modules

The modules are in https://www.tigerjython4kids.ch/download/oxocardmodules.zip. They are not
part of oxosim, only the results are. Their hardware is replaced here, and they run
on normal Python instead of MicroPython.
"""

import builtins
import json
import math
import sys
import time
from collections.abc import Callable
from importlib.abc import MetaPathFinder
from importlib.machinery import ModuleSpec, SourceFileLoader
from importlib.util import spec_from_file_location
from pathlib import Path
from types import CodeType, ModuleType, SimpleNamespace
from typing import ClassVar

HERE = Path(__file__).parent
MODULES = """
    globals music oxoaccelerometer oxobutton oxocard oxocardext oxosnake pixfont utils
""".split()

BUTTON_L1 = 0
AMPLIFIER = 2
SENSOR = 35


class Idle(BaseException):
    """Leaves the endless loop of the sensor, once nothing is left to do."""


class Pin:
    IN = OUT = PULL_UP = PULL_DOWN = 0
    IRQ_FALLING = 1
    IRQ_RISING = 2

    # The button L1 connects its pin with the ground, all others with the supply.
    levels: ClassVar[dict[int, int]] = {BUTTON_L1: 1}
    handlers: ClassVar[dict[int, Callable[[], None]]] = {}

    def __init__(self, number: int, *_: object) -> None:
        self.number = number

    def value(self, level: int | None = None) -> int:
        if level is not None:
            self.levels[self.number] = level
        level = self.levels.get(self.number, 0)
        if self.number == SENSOR and not level:
            raise Idle
        return level

    def irq(self, trigger: int, handler: Callable[["Pin"], None]) -> None:
        """A pin has a single handler, the last one."""
        self.handlers[self.number] = lambda: handler(self)


class I2C:
    CLICK_SOURCE = 0x39
    TEMPERATURE = 0x0D
    ACCELERATIONS = 0x28 | 0x80
    acceleration: ClassVar[bytes] = bytes(6)

    def __init__(self, **_: object) -> None: ...

    def readfrom_mem(self, _: int, register: int, count: int) -> bytes:
        if register == self.ACCELERATIONS:
            return self.acceleration
        if register == self.CLICK_SOURCE:
            Pin.levels[SENSOR] = 0
        return bytes([5 if register == self.TEMPERATURE else 0]) * count

    def writeto_mem(self, *_: object) -> None: ...


class NeoPixel:
    leds: ClassVar[list[tuple[int, int, int]]] = [(0, 0, 0)] * 64

    def __init__(self, *_: object, **__: object) -> None:
        self.next = list(self.leds)

    def __setitem__(self, index: int, color: tuple[int, int, int]) -> None:
        self.next[index] = color

    def write(self) -> None:
        self.leds[:] = self.next


class Hardware:
    clock = 0
    watch_sensor: Callable[[], None]

    def frame(self) -> list[list[tuple[int, int, int]]]:
        return [NeoPixel.leds[row : row + 8] for row in range(0, 64, 8)]

    def frames(self) -> list[list[list[tuple[int, int, int]]]]:
        """There is a pause before each change, so `frame` never misses anything."""
        return []

    def tone(self) -> None:
        """Tones are not a pause here, but a loop that `play` replaces."""

    def press(self, pin: int) -> None:
        self.change(pin, int(pin != BUTTON_L1))

    def release(self, pin: int) -> None:
        self.change(pin, int(pin == BUTTON_L1))

    def change(self, pin: int, level: int) -> None:
        # Changes that follow each other too fast have no effect.
        self.clock += 1_000_000
        Pin.levels[pin] = level
        if pin in Pin.handlers:
            Pin.handlers[pin]()

    def tap(self) -> None:
        Pin.levels[SENSOR] = 1
        recorder = sys.modules["cases"].case
        # This thread sleeps while the program continues.
        recorder.recording = False
        try:
            self.watch_sensor()
        except Idle:
            recorder.recording = True

    def set_tilt(self, roll: float, pitch: float) -> None:
        roll, pitch = math.radians(roll), math.radians(pitch)
        x = math.sin(roll) * math.cos(pitch)
        y = -math.sin(pitch)
        z = math.cos(roll) * math.cos(pitch)
        steps = [round(value * 17800) for value in (x, y, z)]
        I2C.acceleration = b"".join(step.to_bytes(2, "little", signed=True) for step in steps)


class Loader(SourceFileLoader):
    def get_code(self, fullname: str) -> CodeType:
        # In classes, normal Python would look for another name.
        source = self.get_data(self.path).replace(b"__np", b"_np_")
        return self.source_to_code(source, self.path)


class Finder(MetaPathFinder):
    def __init__(self, directory: Path) -> None:
        self.directory = directory

    def find_spec(self, name: str, *_: object) -> ModuleSpec | None:
        if name not in MODULES:
            return None
        path = str(self.directory / f"{name}.py")
        return spec_from_file_location(name, path, loader=Loader(name, path))


def module(name: str, **content: object) -> ModuleType:
    result = ModuleType(name)
    vars(result).update(content)
    sys.modules[name] = result
    return result


def connect(hardware: Hardware) -> None:
    """Provides what only MicroPython has."""

    def start_new_thread(function: Callable[[], None], _: tuple[()]) -> None:
        hardware.watch_sensor = function

    vars(builtins)["const"] = lambda value: value
    vars(time)["sleep_us"] = lambda _: None
    dac = SimpleNamespace(write=lambda _: None)
    module("machine", Pin=Pin, I2C=I2C, DAC=lambda _: dac)
    module("neopixel", NeoPixel=NeoPixel)
    module("utime", ticks_us=lambda: hardware.clock)
    module("_thread", start_new_thread=start_new_thread)


def listen(music: ModuleType, pause: Callable[[float, float | None], None]) -> None:
    """Writes down the tones instead of playing them."""

    def delay(frequency: float) -> int:
        duration = sys._getframe(1).f_locals["duration"]
        pause(duration, frequency if Pin.levels[AMPLIFIER] else None)
        return original(frequency)

    original = music._d
    vars(music)["_d"] = delay


def main() -> None:
    hardware = Hardware()
    connect(hardware)
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(HERE))
    sys.meta_path.insert(0, Finder(Path(sys.argv[1])))

    import cases

    listen(cases.music, cases.case.pause)
    results = cases.run(hardware)
    failed = {name: result["raises"] for name, result in results.items() if "raises" in result}
    if failed:
        sys.exit(f"The original modules can't do this: {failed}")
    text = json.dumps(results, indent=1, ensure_ascii=False)
    (HERE / "expected.json").write_text(text + "\n", encoding="utf-8")
    print(f"recorded {len(results)} cases")


if __name__ == "__main__":
    main()
