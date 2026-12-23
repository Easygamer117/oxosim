"""Plays tones. The simulator shows them instead of making a sound."""

from __future__ import annotations

from collections.abc import Sequence

from _oxo import device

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

Song = tuple[str, ...]

# Shortened versions, the songs on the board may differ.
BIRTHDAY: Song = ("c:2", "c", "d:3", "c:3", "f:3", "e:6", "c:2", "c", "d:3", "c:3", "g:3", "f:6")
BOOGYWOODY: Song = ("C:2", "E:2", "G:2", "A:2", "A#:2", "A:2", "G:2", "E:2")
DADADADUM: Song = ("r:2", "g", "g", "g", "d#:8", "r:2", "f", "f", "f", "d:8")
ENTERTAINER: Song = ("d", "d#", "e", "c2:2", "e", "c2:2", "e", "c2:6")
JUMP_DOWN: Song = ("g", "f", "e", "d", "c")
JUMP_UP: Song = ("c", "d", "e", "f", "g")
POWER_DOWN: Song = ("g:2", "d#:2", "c:2", "G:4")
POWER_UP: Song = ("G:2", "c:2", "e:2", "g:4")
PRELUDE: Song = ("c", "e", "g", "c2", "e2", "g", "c2", "e2")
PUNCHLINE: Song = ("c", "G", "F#", "G", "G#:3", "G", "r", "H", "c")
RINGTONE: Song = ("c", "d", "e:2", "g", "d", "e", "f:2", "a", "e", "f", "g:2", "h", "c2:4")
WEDDING: Song = ("c:4", "f:3", "f", "f:8", "c:4", "g:3", "e", "f:8")

_SEMITONES = {"c": 0, "d": 2, "e": 4, "f": 5, "g": 7, "a": 9, "h": 11}
_C = 261.626  # Hz


def _frequency(note: str) -> float:
    """Converts a note such as `C#`, `c` or `c2#` to hertz. A rest is 0."""
    if note == "r":
        return 0.0
    name = note[:1]
    semitone = _SEMITONES.get(name.lower())
    suffix = note[1:]
    sharp = suffix.endswith("#")
    if sharp:
        suffix = suffix[:-1]
    octaves = {"": 0, "2": 1, "3": 2}
    if semitone is None or suffix not in octaves:
        raise ValueError(f"unknown note {note!r}")
    octave = -1 if name.isupper() else octaves[suffix]
    return _C * 2 ** (octave + (semitone + sharp) / 12)


def playTone(frequency: float | str, duration: float) -> None:
    """Plays a frequency in hertz or a note, and waits `duration` milliseconds."""
    if isinstance(frequency, str):
        note, _, factor = frequency.strip().partition(":")
        frequency = _frequency(note)
        if factor:
            duration *= int(factor)
    device.set_tone(frequency)
    try:
        device.sleep(duration / 1000)
    finally:
        device.set_tone(0)


def playSong(song: Sequence[float | str], duration: float = 150) -> None:
    for tone in song:
        playTone(tone, duration)


def beep(n: int, frequency: float = 1000) -> None:
    for _ in range(n):
        playTone(frequency, 100)
        device.sleep(0.1)
