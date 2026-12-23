# oxosim

Checks and runs Python programs for the [Oxocard](https://oxocard.ch) with 8x8
LED matrix in the terminal. Unofficial, and works without a Python installation.

```sh
cargo install --path cli --locked

oxosim new blink
oxosim run blink
```

`oxosim check` only checks the types, `oxosim init` sets up an existing
directory. See `oxosim help` for more.

## Keys

| Key | Action |
|---|---|
| `q` `a` `s` | Buttons L1, L2, L3 |
| `o` `l` `k` | Buttons R1, R2, R3 |
| Arrows, `0` | Tilt, level |
| Space | Tap |
| Esc | Quit |

## Configuration

A project needs a `pyproject.toml` with a name. The main program is
`src/main.py` or `main.py`, unless specified:

```toml
[project]
name = "blink"

[tool.oxosim]
main = "game.py"
```

All functions need type annotations.

## Limitations

- Programs run on Python 3.14, but the board only has MicroPython.
- Fonts, circles and animation speeds are approximations.
- Tones are shown instead of played.
- `tcpcom`, `mqttclient`, `utils` and `machine` are missing.
