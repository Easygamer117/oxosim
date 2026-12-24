use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

use oxosim_core::{Button, Device, Frame, Rgb, Tilt};
use oxosim_runtime::{Program, Python, RunningProgram, library, start};
use tempfile::TempDir;

struct Run {
    device: Arc<Device>,
    printed: Arc<Mutex<Vec<u8>>>,
    program: RunningProgram,
    _dir: TempDir,
}

impl Run {
    fn start(source: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("lib");
        library::install(&library).unwrap();
        let main = dir.path().join("main.py");
        fs::write(&main, source).unwrap();

        let device = Arc::new(Device::new());
        let printed = Arc::new(Mutex::new(Vec::new()));
        let output = Arc::clone(&printed);
        let program = Program {
            python: Python::find(Path::new("."), None).unwrap().executable,
            library,
            main,
        };
        let write = move |text: &[u8]| output.lock().unwrap().extend(text);
        let program = start(&program, Arc::clone(&device), Box::new(write)).unwrap();
        Self {
            device,
            printed,
            program,
            _dir: dir,
        }
    }

    fn printed(&self) -> String {
        let printed = String::from_utf8(self.printed.lock().unwrap().clone()).unwrap();
        printed.replace("\r\n", "\n")
    }

    /// Waits for the end of the line too, because Python prints it separately.
    #[track_caller]
    fn wait_for(&self, line: &str) {
        let start = Instant::now();
        while !self.printed().contains(&format!("{line}\n")) {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "never printed {line:?}, only {:?}",
                self.printed()
            );
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[track_caller]
    fn exit_code(&mut self) -> i32 {
        let start = Instant::now();
        loop {
            if let Some(code) = self.program.try_wait().unwrap() {
                return code;
            }
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "never ended, printed {:?}",
                self.printed()
            );
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[track_caller]
    fn finish(mut self) -> (String, Frame) {
        assert_eq!(self.exit_code(), 0, "{}", self.printed());
        (self.printed(), self.device.snapshot().frame)
    }
}

#[track_caller]
fn output_of(source: &str) -> String {
    Run::start(source).finish().0
}

#[track_caller]
fn drawing(source: &str) -> String {
    let (_, frame) = Run::start(&format!("from oxocardext import *\n{source}\n")).finish();
    let row = |y| -> String {
        let lit = |x| {
            if frame.get(x, y) == Rgb::default() {
                '.'
            } else {
                '#'
            }
        };
        (0..Frame::SIZE).map(lit).collect()
    };
    (0..Frame::SIZE).map(row).collect::<Vec<_>>().join("\n")
}

#[test]
fn draws_shapes() {
    let expected = "\
######..
#....#..
#....#..
######..
........
.....###
.....###
........";
    assert_eq!(
        drawing("rectangle(0, 0, 6, 4, RED)\nfillRectangle(5, 5, 3, 2, BLUE)"),
        expected
    );

    let expected = "\
........
..###...
.#...#..
.#...#..
.#...#..
..###...
........
........";
    assert_eq!(drawing("circle(3, 3, 2, CYAN)"), expected);

    let expected = "\
........
.....#..
......#.
...#####
......#.
.....#..
........
........";
    assert_eq!(drawing("arrow(3, 3, 0, 5, RED)"), expected);
}

#[test]
fn draws_diagonal_lines_beyond_the_edge() {
    let expected = "\
......#.
.....#..
....#...
...#....
........
........
........
........";
    assert_eq!(drawing("line(3, 3, 1, 50, RED)"), expected);
}

#[test]
fn shows_two_digits_and_the_sign_below() {
    let expected = "\
........
..#..###
.##..#.#
..#..#.#
..#..#.#
.###.###
........
.###....";
    assert_eq!(drawing("display(-10)"), expected);
}

#[test]
fn big_characters_are_not_mirrored() {
    let expected = "\
####....
.##.....
.##.....
.##.....
.##...#.
.##..##.
#######.
........";
    assert_eq!(drawing("insertBigChar('L')"), expected);
}

#[test]
fn window_and_frames_share_a_canvas() {
    let source = "from oxocardext import *
setFrame(0)
dot(1, 2, RED)
print(getOrigin(), getColor(1, 2))
setOrigin(8, 8)
print(getColor(1, 2), getColor(-7, -6), getColor(100, 0), getColorInt(-7, -6))
translate((8, 8))
print(getColor(1, 2), len(getArray()), len(getArray()[0]))
clearFrame(4)
print(getColor(1, 2))
";
    assert_eq!(
        output_of(source),
        "(0, 0) (250, 0, 0)
(0, 0, 0) (250, 0, 0) (0, 0, 0) 16384000
(250, 0, 0) 24 24
(0, 0, 0)
"
    );
}

#[test]
fn rotates_clockwise() {
    let expected = "\
........
........
........
...#....
...#....
...#....
........
........";
    assert_eq!(drawing("line(3, 3, 0, 3, RED)\nrotate(3, 3, 90)"), expected);
}

#[test]
fn image_accepts_numbers_and_tuples() {
    let source = "from oxocard import *\nimage(((0x0a0b0c, (1, 2, 3)),))\n";
    let (_, frame) = Run::start(source).finish();
    assert_eq!(frame.get(0, 0), Rgb(10, 11, 12));
    assert_eq!(frame.get(1, 0), Rgb(1, 2, 3));
}

#[test]
fn dimming_keeps_colors_visible() {
    let source = "from oxocard import *\ndim(20)\ndot(0, 0, (200, 5, 0))\nprint(getColor(0, 0))\n";
    let (printed, frame) = Run::start(source).finish();
    assert_eq!(frame.get(0, 0), Rgb(10, 1, 0));
    assert_eq!(printed, "(200, 5, 0)\n");
}

#[test]
fn drawing_waits_for_repaint_if_requested() {
    let source = "from oxocard import *
enableRepaint(False)
dot(0, 0, RED)
print('drawn')
sleep(0.2)
repaint()
";
    let run = Run::start(source);
    run.wait_for("drawn");
    assert_eq!(run.device.snapshot().frame, Frame::default());
    assert_eq!(run.finish().1.get(0, 0), Rgb(250, 0, 0));
}

#[test]
fn text_scrolls_out_of_the_display() {
    let source = "from oxocard import *\nbigTextScroll('A', RED, BLACK, 12)\nsmallTextScroll('A', speed=12)\n";
    assert_eq!(Run::start(source).finish().1, Frame::default());
}

#[test]
fn random_positions_and_colors_do_not_repeat_early() {
    let source = "from oxocard import *
print(len({getRandomPos() for _ in range(64)}), len({getRandomColor() for _ in range(7)}))
";
    assert_eq!(output_of(source), "64 7\n");
}

#[test]
fn snake_moves_turns_and_grows() {
    let source = "from oxosnake import *
makeSnake(speed=110, pos=(1, 4))
penDown()
forward(2)
right(90)
forward()
print(getPos(), getHeading(), getSize())
growTail()
forward(3)
print(getPos(), getSize(), intersect(), headInPlayground())
forward(5)
print(headInPlayground(), inPlayground())
hide()
";
    let (printed, frame) = Run::start(source).finish();
    assert_eq!(printed, "(2, 2) 90 4\n(5, 2) 5 False True\nFalse True\n");
    assert_eq!(frame.get(1, 4), Rgb(0, 0, 255));
    assert_eq!(frame.get(1, 2), Rgb(0, 0, 255));
    assert_eq!(frame.get(0, 0), Rgb::default());
}

#[test]
fn several_snakes_can_be_extended() {
    let source = "from oxosnake import *


class Py(Snake):
    def __init__(self, color: Color) -> None:
        Snake.__init__(self, headColor=color, tailColor=reduceBrightness(color, 2), speed=110)

    def step(self) -> None:
        self.forward()
        self.right(45)


a = Py(RED)
b = Py(YELLOW)
print(isInTouch(a, b))
a.step()
a.setPos(7, 7)
print(a.getPos(), b.getPos(), isInTouch(a, b))
";
    let (printed, frame) = Run::start(source).finish();
    assert_eq!(printed, "True\n(7, 7) (1, 4) False\n");
    assert_eq!(frame.get(7, 7), Rgb(255, 0, 0));
    assert_eq!(frame.get(1, 5), Rgb(127, 127, 0));
}

#[test]
fn buttons_can_be_polled() {
    let source = "from oxobutton import *
from oxocard import sleep
button = Button(BUTTON_R2)
print('ready')
while not button.wasPressed():
    sleep(0.001)
print(button.isPressed(), button.wasPressed(), Button(BUTTON_L1).wasPressed())
";
    let run = Run::start(source);
    run.wait_for("ready");
    run.device.press(Button::R2);
    assert_eq!(run.finish().0, "ready\nTrue False False\n");
}

/// Callbacks have to run in a busy loop and in both kinds of `sleep`.
#[test]
fn callbacks_interrupt_the_program() {
    for wait in ["pass", "sleep(60)", "time.sleep(60)"] {
        let source = format!(
            "import time
from oxobutton import *
from oxocard import sleep


def on_click(pin: int) -> None:
    print('clicked', pin == BUTTON_L3)
    raise SystemExit


Button(BUTTON_L3, on_click)
print('ready')
while True:
    {wait}
"
        );
        let run = Run::start(&source);
        run.wait_for("ready");
        run.device.press(Button::L1);
        run.device.press(Button::L3);
        assert_eq!(run.finish().0, "ready\nclicked True\n", "{wait}");
    }
}

/// A callback that waits must not be interrupted by the next one.
#[test]
fn callbacks_run_one_after_another() {
    let source = "from oxobutton import *
from oxocard import sleep

count = 0


def on_click(pin: int) -> None:
    global count
    print('start')
    sleep(0.05)
    print('end')
    count += 1


Button(BUTTON_L1, on_click)
print('ready')
while count < 2:
    sleep(0.01)
";
    let run = Run::start(source);
    run.wait_for("ready");
    run.device.press(Button::L1);
    run.device.release(Button::L1);
    run.device.press(Button::L1);
    assert_eq!(run.finish().0, "ready\nstart\nend\nstart\nend\n");
}

#[test]
fn accelerometer_follows_the_board() {
    let source = "from oxoaccelerometer import *
from oxocard import sleep


def on_tap() -> None:
    print('tap', sensor.wasClicked())
    x, y, z = sensor.get()
    print(round(x, 1), round(y, 1), round(z, 1), sensor.getRoll(), sensor.getPitch())
    raise SystemExit


sensor = Accelerometer.create(on_tap)
print(sensor.get())
while True:
    sleep(1)
";
    let run = Run::start(source);
    run.wait_for("(0.0, 0.0, 9.81)");
    run.device.set_tilt(Tilt {
        roll: 30.0,
        pitch: 0.0,
    });
    run.device.tap();
    let printed = run.finish().0;
    assert_eq!(
        printed,
        "(0.0, 0.0, 9.81)\ntap True\n4.9 0.0 8.5 30.0 0.0\n"
    );
}

#[test]
fn tones_take_time_and_notes_have_frequencies() {
    let source = "from music import *
from music import _frequency
from time import monotonic
print([round(_frequency(n)) for n in ('C', 'c', 'a', 'c2', 'c2#', 'h2', 'c3', 'r')])
start = monotonic()
playTone('c:3', 20)
playSong([440, 'g', ' c#'], 10)
beep(1)
print(monotonic() - start >= 0.29)
for song in (BIRTHDAY, BOOGYWOODY, DADADADUM, ENTERTAINER, JUMP_DOWN, JUMP_UP, POWER_DOWN,
             POWER_UP, PRELUDE, PUNCHLINE, RINGTONE, WEDDING):
    playSong(song, 0)
";
    let run = Run::start(source);
    let device = Arc::clone(&run.device);
    assert_eq!(
        run.finish().0,
        "[131, 262, 440, 523, 554, 988, 1047, 0]\nTrue\n"
    );
    assert_eq!(device.snapshot().tone, None);
}

#[test]
fn reports_exceptions_and_exit_codes() {
    let mut run = Run::start("def f() -> None:\n    1 / 0\n\n\nf()\n");
    assert_eq!(run.exit_code(), 1);
    let traceback = run.printed();
    assert!(traceback.contains("main.py\", line 2, in f"), "{traceback}");
    assert!(traceback.contains("ZeroDivisionError"), "{traceback}");
    assert!(!traceback.contains("_oxo"), "{traceback}");

    assert_eq!(Run::start("import sys\nsys.exit(3)\n").exit_code(), 3);
}

#[test]
fn rejects_invalid_arguments() {
    for call in [
        "dot(0, 0, (256, 0, 0))",
        "setFrame(9)",
        "line(0, 0, 8, 1, RED)",
        "sleep(-1)",
    ] {
        let mut run = Run::start(&format!("from oxocardext import *\n{call}\n"));
        assert_eq!(run.exit_code(), 1, "{call}");
        assert!(run.printed().contains("ValueError"), "{}", run.printed());
    }
}

#[test]
fn behaves_like_a_program_started_by_python() {
    let source = "import sys
from pathlib import Path

print(__name__, Path(__file__).name, len(sys.argv), 'ä')
try:
    input()
except EOFError:
    print('no input')
";
    assert_eq!(output_of(source), "__main__ main.py 1 ä\nno input\n");
}

#[test]
fn dropping_stops_the_program() {
    let run = Run::start(
        "import time
print('ready')
while True:
    open(__file__ + '.alive', 'w').close()
    time.sleep(0.01)
",
    );
    run.wait_for("ready");
    let Run { program, _dir, .. } = run;
    drop(program);
    thread::sleep(Duration::from_millis(100));
    let alive = _dir.path().join("main.py.alive");
    let _ = fs::remove_file(&alive);
    thread::sleep(Duration::from_millis(300));
    assert!(!alive.exists());
}
