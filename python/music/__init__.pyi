"""Plays tones and melodies.

Simulates the module `music` 1.00 of TigerJython4Kids, but shows the tones instead of
playing them.
"""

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
    "switchOff",
]

BIRTHDAY: tuple[str, ...]
"""The melody of "Happy Birthday". Play it with `playSong(BIRTHDAY)`."""
BOOGYWOODY: tuple[str, ...]
"""A boogie-woogie bass line. Play it with `playSong(BOOGYWOODY)`."""
DADADADUM: tuple[str, ...]
"""The start of the 5th symphony by Beethoven. Play it with `playSong(DADADADUM)`."""
ENTERTAINER: tuple[str, ...]
"""The start of "The Entertainer" by Scott Joplin. Play it with `playSong(ENTERTAINER)`."""
JUMP_DOWN: tuple[str, ...]
"""Five falling tones, for example for a landing. Play it with `playSong(JUMP_DOWN)`."""
JUMP_UP: tuple[str, ...]
"""Five rising tones, for example for a jump. Play it with `playSong(JUMP_UP)`."""
POWER_DOWN: tuple[str, ...]
"""A short melody for a defeat. Play it with `playSong(POWER_DOWN)`."""
POWER_UP: tuple[str, ...]
"""A short melody for a success. Play it with `playSong(POWER_UP)`."""
PRELUDE: tuple[str, ...]
"""The start of the prelude in C major by Bach. Play it with `playSong(PRELUDE)`."""
PUNCHLINE: tuple[str, ...]
"""A short melody for the end of a joke. Play it with `playSong(PUNCHLINE)`."""
RINGTONE: tuple[str, ...]
"""A melody like the one of a phone. Play it with `playSong(RINGTONE)`."""
WEDDING: tuple[str, ...]
"""The start of the bridal chorus by Wagner. Play it with `playSong(WEDDING)`."""

def beep(n: int, freq: float = 1000.0) -> None:
    """Beeps one or several times.

    Each beep takes 0.1 s, and so does the break after it. The program waits meanwhile.

    Args:
        n: The number of beeps.
        freq: The pitch in hertz.
    """

def playSong(song: Sequence[float | str], duration: float = 150.0) -> None:
    """Plays several tones one after another.

    The program waits until the end.

    Args:
        song: Notes or frequencies as for `playTone`, or one of the melodies of this
            module.
        duration: How long a simple note takes, in milliseconds. A note such as `"c:2"`
            takes twice as long.

    ```python
    playSong(ENTERTAINER)
    playSong(["c", "e", "g", "c2:4"], 200)
    ```
    """

def playTone(freq: float | str, duration: float) -> None:
    """Plays a single tone.

    The program waits until it ends.

    Args:
        freq: The pitch in hertz, or a note. `"c"` to `"h"` is the octave with 440 Hz
            for `"a"`, `"C"` to `"H"` the one below, `"c2"` to `"h2"` the one above, and
            `"c3"` the highest note. `#` raises it, as in `"f#"` or `"c2#"`. `"r"` or 0 is
            a rest. A number after `:` multiplies the duration, as in `"c:2"`.
        duration: How long it takes, in milliseconds.

    ```python
    playTone(440, 1000)  # one second
    playTone("c2", 200)
    ```
    """

def switchOff() -> None:
    """Turns the loudspeaker off.

    All later tones are silent, but still take as long as before.
    """
