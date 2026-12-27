# oxosim

Python library that simulates the classic [Oxocard](https://oxocard.ch) with 8x8
LED matrix in the terminal. Unofficial, written in Rust, needs Python 3.10 or
newer.

## Which library it simulates

The Oxocard can be programmed with several libraries. oxosim simulates the
**MicroPython modules of [TigerJython4Kids](https://www.tigerjython4kids.ch)** by
Jarka Arnold and Aegidius Plüss, in the versions of their
[download](https://www.tigerjython4kids.ch/download/oxocardmodules.zip):

| Module | Version | For |
|---|---|---|
| `oxocard` | 1.05 | Pixels, texts and pictures |
| `oxocardext` | 1.04 | The same, plus shapes, frames and transformations |
| `oxosnake` | 1.29 | Snakes, similar to turtle graphics |
| `oxobutton` | 2.2 | Buttons |
| `oxoaccelerometer` | 1.15 | Tilting and tapping |
| `music` | 1.00 | Tones and melodies |

The first lines of the files on a board show its versions. Where the
[documentation](https://www.tigerjython4kids.ch/index.php?inhalt_links=robotik/navigation.inc.php&inhalt_mitte=robotik/oxocard/oxocarddoc.html)
and the modules differ, oxosim does the same as the modules.

It does **not** simulate the official libraries of the Oxocard: neither Blockly
and C++ for the classic board, nor NanoPy for the Oxocard Mini and Connect.

## Installing

```sh
uv init --no-package blink
cd blink
uv add --dev git+https://github.com/Easygamer117/oxosim
```

This needs [Rust](https://rustup.rs), because uv compiles the library. The
[releases](https://github.com/Easygamer117/oxosim/releases) have compiled wheels
for Linux, macOS and Windows, which work without Rust. Their file names must stay
as they are, because uv and pip read from them where a wheel works:

```sh
uv add --dev ./oxosim-….whl
```

## Usage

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
the board for the first time.

| Key | Action |
|---|---|
| `q` `a` `s` | Buttons L1, L2, L3 |
| `o` `l` `k` | Buttons R1, R2, R3 |
| Arrows, `0` | Tilt, level |
| Space | Tap |
| Esc | Quit |

A function that belongs to a `Button` runs when the button is released, not when
it is pressed. This is the same on the board.

## Editors and type checking

All functions have types and documentation, which editors show while typing and
when hovering. Functions that the board does not have are crossed out.

Pyright warns about `from oxocard import *`, because it is a library. This turns
it off:

```toml
[tool.pyright]
reportWildcardImportFromLibrary = false
```

## Differences to the board

Shapes, fonts, brightness, speeds and melodies are the same as in the modules. These
things are different on purpose:

- Drawing takes no time, and neither does asking for buttons and taps. The modules
  wait 0.01 s each time, so loops without `sleep` are slower on the board.
- `clearFrame`, `getSize()` without a `Snake` and `Snake.spot` do what their
  documentation says. On the board they do not work because of bugs.
- The functions of `oxosnake` raise an error if `makeSnake` is missing. On the
  board they only print a message.
- Invalid values raise an error, for example color components above 255.
- The simulator counts every press of a button. The board ignores all buttons for
  0.2 s after each change, so quick clicks can get lost.
- `dispose()` does nothing. On the board, nothing can be drawn afterwards.
- There is only one kind of tap, so `trigger_level` and `click_config` have no
  effect.
- Of the names that the modules only import for themselves, such as `randint`,
  only `sleep` is available.
- `tcpcom`, `mqttclient`, `utils`, `machine` and all other modules are missing.

Other limitations:

- Programs run on normal Python, but the board has MicroPython, which is slower and
  has little memory. `oxosnake` does not fit together with `oxocard` there.
- Tones are shown instead of played.
- Not all terminals report when a key is released. In the others, buttons go up on
  their own shortly after the last key press.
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

`tests/board` has what the original modules show in about 500 small programs, which
oxosim has to do as well. `record.py` in there records it again.

### Releases

The version only comes from the tag of a release, so there is none in the project.
Everything that is not from a release, such as an installation with `git+https`,
has the version 0.0.0. Pushing a tag builds the wheels and creates the release:

```sh
git tag v0.3.0
git push origin v0.3.0
```

## License

oxosim has the [MIT license](LICENSE). It is an independent project and not
affiliated with TigerJython4Kids, the TJ Group or Oxon AG. Oxocard is a registered
trademark of Oxon AG.

The original modules are by Jarka Arnold and Aegidius Plüss (TJ Group) and not part
of oxosim. It has the same functions, small font, notes and melodies, so that
programs work on both. Most melodies are also in
[MicroPython for the micro:bit](https://github.com/bbcmicrobit/micropython) (MIT
license, © 2015 Damien P. George and Nicholas H. Tollervey). The large font is
[font8x8](https://github.com/dhepper/font8x8) (public domain).
