"""Plays tones. The simulator shows them instead of making a sound."""

from collections.abc import Sequence

__all__ = [
    "BIRTHDAY",
    "BOOGYWOODY",
    "DADADADUM",
    "ENTERTAINER",
    "JUMP_DOWN",
    "JUMP_UP",
    "POWER_DOWN",
    "POWER_UP",
    "PRELUDE",
    "PUNCHLINE",
    "RINGTONE",
    "WEDDING",
    "beep",
    "playSong",
    "playTone",
]

BIRTHDAY: tuple[str, ...]
BOOGYWOODY: tuple[str, ...]
DADADADUM: tuple[str, ...]
ENTERTAINER: tuple[str, ...]
JUMP_DOWN: tuple[str, ...]
JUMP_UP: tuple[str, ...]
POWER_DOWN: tuple[str, ...]
POWER_UP: tuple[str, ...]
PRELUDE: tuple[str, ...]
PUNCHLINE: tuple[str, ...]
RINGTONE: tuple[str, ...]
WEDDING: tuple[str, ...]

def beep(n: int, frequency: float = 1000.0) -> None: ...
def playSong(song: Sequence[float | str], duration: float = 150.0) -> None: ...
def playTone(frequency: float | str, duration: float) -> None:
    """Plays a frequency in hertz or a note, and waits `duration` milliseconds."""
