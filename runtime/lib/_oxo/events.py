from collections.abc import Callable

TAP = -1

_handlers: dict[int, list[Callable[[], object]]] = {}


def register(event: int, handler: Callable[[], object]) -> None:
    _handlers.setdefault(event, []).append(handler)


def dispatch(event: int) -> None:
    for handler in _handlers.get(event, ()):
        handler()
