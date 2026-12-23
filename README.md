# oxosim

Runs Python programs for the [Oxocard](https://oxocard.ch) with 8x8 LED matrix
in the terminal. Unofficial, needs Python 3.9 or newer.

```sh
cargo install --path cli --locked

oxosim new blink
oxosim run blink
```

The terminal shows the LEDs and keys below everything the program prints.
`oxosim check` only checks the types, `oxosim init` sets up an existing
directory. See `oxosim help` for more.

## Type checking

`oxosim check` uses the first of these that is installed:
[pyrefly](https://pyrefly.org), [ty](https://docs.astral.sh/ty/),
[pyright](https://microsoft.github.io/pyright/), [mypy](https://mypy-lang.org).
Its own configuration decides on the rules.

With `type-check` turned on, `oxosim run` checks first and refuses programs with
errors. If the type checker is not installed, the program just runs.

## Keys

| Key | Action |
|---|---|
| `q` `a` `s` | Buttons L1, L2, L3 |
| `o` `l` `k` | Buttons R1, R2, R3 |
| Arrows, `0` | Tilt, level |
| Space | Tap |
| Esc | Quit |

## Configuration

A project needs a `pyproject.toml` with a name, the rest is optional:

```toml
[project]
name = "blink"

[tool.oxosim]
main = "game.py"        # default: src/main.py or main.py
python = "python3.13"   # default: .venv, the active environment, then PATH
type-check = "auto"     # or pyrefly, ty, pyright, mypy, default: off
```

## Limitations

- Programs run on normal Python, but the board only has MicroPython.
- Fonts, circles and animation speeds are approximations.
- Tones are shown instead of played.
- `tcpcom`, `mqttclient`, `utils` and `machine` are missing.
