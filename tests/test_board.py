"""Compares oxosim with what `board/record.py` recorded from the original modules."""

import json
from collections.abc import Callable
from itertools import zip_longest
from pathlib import Path

BOARD = Path(__file__).parent / "board"
MOST_DETAILS = 5

# The original modules wait this long whenever they show something, or when a program asks
# for a button or a tap. oxosim doesn't.
SHORT_PAUSE = "0.01"

Case = dict[str, object]


def test_does_the_same_as_the_board(output: Callable[[str], str]) -> None:
    expected: dict[str, Case] = json.loads((BOARD / "expected.json").read_text(encoding="utf-8"))
    actual: dict[str, Case] = json.loads(output((BOARD / "cases.py").read_text(encoding="utf-8")))
    assert list(actual) == list(expected), "record the cases again, see board/record.py"
    for case in [*expected.values(), *actual.values()]:
        case["steps"] = without_short_pauses(case.get("steps", []))
    different = [name for name in expected if not same(expected[name], actual[name])]
    details = [explain(name, expected[name], actual[name]) for name in different[:MOST_DETAILS]]
    message = f"{len(different)} of {len(expected)} cases differ: {', '.join(different)}"
    assert not different, "\n\n".join([message, *details])


def without_short_pauses(steps: list[str]) -> list[str]:
    """Separates pauses from what the LEDs show, which stays even if it was short."""
    result = []
    for step in steps:
        pause, *frame = step.rsplit(" ", 8) if step.count(" ") >= 8 else (step,)
        if frame:
            result.append(" ".join(frame))
        if pause not in ("0", "end", SHORT_PAUSE):
            result.append(pause)
    return result


def same(expected: Case, actual: Case) -> bool:
    tolerance = expected.get("tolerance")
    if tolerance is None or "raises" in actual:
        return expected == actual
    pairs = zip(expected["returns"], actual["returns"], strict=True)
    return all(abs(a - b) <= tolerance for a, b in pairs)


def explain(name: str, expected: Case, actual: Case) -> str:
    """Shows the first difference of each kind, with the board on the left."""
    if "raises" in actual:
        return f"{name}\n  raises {actual['raises']}"
    text = [name]
    for key in ("returns", "prints", "colors", "canvas", "steps"):
        left, right = expected.get(key), actual.get(key)
        if left == right:
            continue
        if key == "steps":
            pairs = list(zip_longest(left or [], right or []))
            number = next(i for i, (a, b) in enumerate(pairs) if a != b)
            key = f"step {number + 1} of {len(left or [])} and {len(right or [])}"
            left, right = (rows(step) for step in pairs[number])
        if isinstance(left, list) or isinstance(right, list):
            text += [f"  {key}", *side_by_side(left or [], right or [])]
        else:
            text += [f"  {key}", f"    board:  {left}", f"    oxosim: {right}"]
    return "\n".join(text)


def rows(step: str | None) -> list[str]:
    """Puts the rows of LEDs below each other."""
    if step is None:
        return ["nothing"]
    return step.split(" ") if step.count(" ") >= 7 else [f"pause {step}"]


def side_by_side(left: list[str], right: list[str]) -> list[str]:
    pairs = zip_longest(left, right, fillvalue="")
    return [f"    {a:<26}{'  ' if a == b else '| '}{b}" for a, b in pairs]
