"""Runs callbacks on the main thread, where they interrupt the program."""

from __future__ import annotations

import signal
import sys
import threading
from collections.abc import Callable
from queue import SimpleQueue

TAP = -1

_handlers: dict[int, list[Callable[[], object]]] = {}
_pending: SimpleQueue[int] = SimpleQueue()
_dispatching = False


def register(event: int, handler: Callable[[], object]) -> None:
    _handlers.setdefault(event, []).append(handler)


def post(event: int) -> None:
    """Interrupts the main thread with a signal, even while it is sleeping."""
    if event not in _handlers:
        return
    _pending.put(event)
    if sys.platform == "win32":
        signal.raise_signal(signal.SIGINT)
    else:
        signal.pthread_kill(threading.main_thread().ident or 0, signal.SIGINT)


def dispatch() -> None:
    global _dispatching
    if _dispatching:
        # The callback that is running continues with the next event.
        return
    while not _pending.empty():
        _dispatching = True
        try:
            for handler in _handlers[_pending.get()]:
                handler()
        finally:
            _dispatching = False
