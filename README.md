# oxosim

Python library that simulates the [Oxocard](https://oxocard.ch) with 8x8 LED
matrix in the terminal. Unofficial, written in Rust, needs Python 3.10 or newer.

```sh
uv init --no-package blink
cd blink
uv add --dev git+https://github.com/Easygamer117/oxosim
```

This needs [Rust](https://rustup.rs), because uv compiles the library. The
[releases](https://github.com/Easygamer117/oxosim/releases) have compiled wheels,
which `uv add --dev ./oxosim-….whl` installs without Rust.

Programs import the same modules as on the board, for example in `main.py`:

```python
from oxobutton import *
from oxocard import *

button = Button(BUTTON_L1)
while not button.wasPressed():
    dot(3, 3, getRandomColor())
    sleep(0.5)
```

```sh
uv run main.py
```

The LEDs and keys appear below everything the program prints, as soon as it uses
the board for the first time. The modules are `music`, `oxoaccelerometer`,
`oxobutton`, `oxocard`, `oxocardext` and `oxosnake`.

## Keys

| Key | Action |
|---|---|
| `q` `a` `s` | Buttons L1, L2, L3 |
| `o` `l` `k` | Buttons R1, R2, R3 |
| Arrows, `0` | Tilt, level |
| Space | Tap |
| Esc | Quit |

## Type checking

The modules have types for editors and type checkers. Pyright warns about
`from oxocard import *`, because it is a library. This turns it off:

```toml
[tool.pyright]
reportWildcardImportFromLibrary = false
```

## Limitations

- Programs run on normal Python, but the board only has MicroPython.
- Fonts, circles and animation speeds are approximations.
- Tones are shown instead of played.
- `tcpcom`, `mqttclient`, `utils` and `machine` are missing.
- `input()` does not work while the LEDs are visible.
- Only what Python prints appears above the LEDs. Other processes, and loggers
  that were set up before the first use of the board, write over them.
- Buttons interrupt the program with SIGINT, so it can't have its own handler.
- Without a terminal, in interactive Python and with `OXOSIM_HEADLESS=1`,
  programs run without showing the LEDs.

## Development

```sh
uv run pytest
cargo test
```
