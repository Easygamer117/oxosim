import io
import sys
import time

import _oxosim


class _Console(io.TextIOBase):
    def write(self, text: str, /) -> int:
        _oxosim.write(text)
        return len(text)

    def writable(self) -> bool:
        return True


def prepare() -> None:
    sys.stdout = sys.stderr = _Console()
    # Unlike the original, this one lets button callbacks run while waiting.
    setattr(time, "sleep", _oxosim.sleep)
