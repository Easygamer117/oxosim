use std::sync::Mutex;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyString, PyTuple};

use super::args::{
    Color, ColorArg, DimFactor, Truth, add_colors, base_colors, index, point, sleep,
};
use super::random::Bag;
use crate::canvas::{Canvas, FRAMES, frame_origin, scroll_steps};
use crate::device::{Frame, Rgb};
use crate::sync::lock;
use crate::{font, simulator};

const RED: Rgb = Rgb(250, 0, 0);
const GREEN: Rgb = Rgb(0, 250, 0);
const BLUE: Rgb = Rgb(0, 0, 250);

const BLACK: ColorArg = ColorArg(Rgb::BLACK);
const WHITE: ColorArg = ColorArg(Rgb::WHITE);

static CANVAS: Mutex<Canvas> = Mutex::new(Canvas::new());
static COLORS: Bag<Rgb> = Bag::new(|| base_colors(RED, GREEN, BLUE).to_vec());
static POSITIONS: Bag<(usize, usize)> = Bag::new(|| {
    let size = Frame::SIZE;
    (0..size * size).map(|i| (i % size, i / size)).collect()
});

/// Changes the canvas, and shows it if this should happen automatically.
fn draw(py: Python<'_>, change: impl FnOnce(&mut Canvas)) -> PyResult<()> {
    let mut canvas = lock(&CANVAS);
    change(&mut canvas);
    let frame = canvas.auto_repaint.then(|| canvas.frame());
    drop(canvas);
    if let Some(frame) = frame {
        simulator::device(py)?.show(frame);
    }
    Ok(())
}

/// Draws on the 8x8 LED matrix of the Oxocard.
#[pymodule(submodule)]
pub mod oxocard {
    use super::*;

    #[pymodule_export]
    use super::{
        arrow, bigTextScroll, clear, dim, display, dispose, dot, enableRepaint, getArray, getColor,
        getColorInt, getOrigin, getRandomColor, getRandomPos, image, insertBigChar, intToRGB,
        reduce, repaint, rgbToInt, setOrigin, smallTextScroll,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module, RED, GREEN, BLUE)
    }
}

/// Everything in `oxocard`, plus shapes, frames and transformations.
#[pymodule(submodule)]
pub mod oxocardext {
    use super::*;

    #[pymodule_export]
    use super::{
        arrow, bigTextScroll, circle, clear, clearFrame, clearWindow, dim, display, dispose, dot,
        enableRepaint, fillCircle, fillRectangle, getArray, getColor, getColorInt, getOrigin,
        getRandomColor, getRandomPos, image, insertBigChar, intToRGB, line, rectangle, reduce,
        repaint, rgbToInt, rotate, setFrame, setOrigin, smallTextScroll, translate,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module, RED, GREEN, BLUE)
    }
}

/// Converts an RGB tuple to a color number.
#[pyfunction]
pub fn rgbToInt(color: ColorArg) -> u32 {
    color.0.number()
}

/// Converts a color number to an RGB tuple.
#[pyfunction]
pub fn intToRGB(color: i64) -> Color {
    Rgb::from_number(color).into()
}

/// Divides all components by `r`, keeping those above 0 at least at 1.
#[pyfunction]
pub fn reduce(color: ColorArg, r: f64) -> PyResult<Color> {
    if r > 0.0 {
        Ok(color.0.reduced(r).into())
    } else {
        Err(PyValueError::new_err("the reduction must be positive"))
    }
}

/// Returns a random position. All 64 are used before one repeats.
#[pyfunction]
pub fn getRandomPos(py: Python<'_>) -> PyResult<(usize, usize)> {
    POSITIONS.take(py)
}

/// Returns a random color. All are used before one repeats.
#[pyfunction]
fn getRandomColor(py: Python<'_>) -> PyResult<Color> {
    COLORS.take(py).map(Color::from)
}

/// Fills the whole canvas.
#[pyfunction]
#[pyo3(signature = (color = BLACK), text_signature = "(color=(0, 0, 0))")]
fn clear(py: Python<'_>, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.clear(color.0))
}

/// Fills the visible part of the canvas.
#[pyfunction]
#[pyo3(signature = (color = BLACK), text_signature = "(color=(0, 0, 0))")]
fn clearWindow(py: Python<'_>, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.clear_window(color.0))
}

/// Fills one of the 9 frames of the canvas.
#[pyfunction]
#[pyo3(
    signature = (frameNumber, color = BLACK),
    text_signature = "(frameNumber, color=(0, 0, 0))"
)]
fn clearFrame(py: Python<'_>, frameNumber: i32, color: ColorArg) -> PyResult<()> {
    let origin = checked_frame_origin(frameNumber)?;
    draw(py, |canvas| canvas.clear_frame(origin, color.0))
}

/// Moves the window to a canvas position, given as `x, y` or as a point.
#[pyfunction]
#[pyo3(signature = (x, y = None))]
fn setOrigin(py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
    let origin = point(x, y)?;
    draw(py, |canvas| canvas.origin = origin)
}

#[pyfunction]
fn getOrigin() -> (i32, i32) {
    lock(&CANVAS).origin
}

/// Moves the window to one of the 9 frames of the canvas.
#[pyfunction]
fn setFrame(py: Python<'_>, frameNumber: i32) -> PyResult<()> {
    let origin = checked_frame_origin(frameNumber)?;
    draw(py, |canvas| canvas.origin = origin)
}

/// Divides the brightness of everything that is shown.
#[pyfunction]
fn dim(py: Python<'_>, dimFactor: DimFactor) -> PyResult<()> {
    draw(py, |canvas| canvas.dim = dimFactor.0)
}

/// Turns automatic rendering after each drawing operation on or off.
#[pyfunction]
fn enableRepaint(enable: Truth) {
    lock(&CANVAS).auto_repaint = enable.0;
}

#[pyfunction]
fn repaint(py: Python<'_>) -> PyResult<()> {
    let frame = lock(&CANVAS).frame();
    simulator::device(py)?.show(frame);
    Ok(())
}

#[pyfunction]
fn dot(py: Python<'_>, x: i32, y: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.set(x.into(), y.into(), color.0))
}

/// Draws a line. `dir` is 0 for east, 1 for north-east, up to 7.
#[pyfunction]
fn line(py: Python<'_>, x: i32, y: i32, dir: i32, length: i32, color: ColorArg) -> PyResult<()> {
    let dir = index("direction", dir, 8)?;
    draw(py, |canvas| canvas.line(x, y, dir, length, color.0))
}

/// Draws an arrow that starts at a position. For `dir`, see `line`.
#[pyfunction]
fn arrow(py: Python<'_>, x: i32, y: i32, dir: i32, length: i32, color: ColorArg) -> PyResult<()> {
    let dir = index("direction", dir, 8)?;
    draw(py, |canvas| canvas.arrow(x, y, dir, length, color.0))
}

#[pyfunction]
fn rectangle(py: Python<'_>, ulx: i32, uly: i32, w: i32, h: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.rectangle(ulx, uly, w, h, color.0))
}

#[pyfunction]
fn fillRectangle(
    py: Python<'_>,
    ulx: i32,
    uly: i32,
    w: i32,
    h: i32,
    color: ColorArg,
) -> PyResult<()> {
    draw(py, |canvas| canvas.fill_rectangle(ulx, uly, w, h, color.0))
}

#[pyfunction]
fn circle(py: Python<'_>, xcenter: i32, ycenter: i32, r: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.circle(xcenter, ycenter, r, color.0))
}

#[pyfunction]
fn fillCircle(py: Python<'_>, xcenter: i32, ycenter: i32, r: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| {
        canvas.fill_circle(xcenter, ycenter, r, color.0)
    })
}

/// Returns the color of a pixel. Outside of the canvas it is black.
#[pyfunction]
fn getColor(x: i32, y: i32) -> Color {
    lock(&CANVAS).get(x.into(), y.into()).into()
}

/// Returns the color number of a pixel. Outside of the canvas it is 0.
#[pyfunction]
fn getColorInt(x: i32, y: i32) -> u32 {
    lock(&CANVAS).get(x.into(), y.into()).number()
}

/// Draws rows of colors, starting at the top left of the window.
#[pyfunction]
fn image(py: Python<'_>, matrix: &Bound<'_, PyAny>) -> PyResult<()> {
    let color = |color: PyResult<Bound<'_, PyAny>>| Ok(color?.extract::<ColorArg>()?.0);
    let rows = matrix
        .try_iter()?
        .map(|row| row?.try_iter()?.map(color).collect())
        .collect::<PyResult<Vec<Vec<Rgb>>>>()?;
    draw(py, |canvas| canvas.image(&rows))
}

/// Returns the colors of the whole canvas as rows.
#[pyfunction]
fn getArray<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
    let pixels = *lock(&CANVAS).pixels();
    let rows = pixels
        .iter()
        .map(|row| PyTuple::new(py, row.map(Color::from)))
        .collect::<PyResult<Vec<_>>>()?;
    PyTuple::new(py, rows)
}

/// Moves everything on the canvas.
#[pyfunction]
fn translate(py: Python<'_>, vector: &Bound<'_, PyAny>) -> PyResult<()> {
    let (dx, dy) = point(vector, None)?;
    draw(py, |canvas| canvas.translate(dx, dy))
}

/// Rotates the canvas clockwise around a position, in degrees.
#[pyfunction]
fn rotate(py: Python<'_>, centerx: f64, centery: f64, angle: f64) -> PyResult<()> {
    draw(py, |canvas| canvas.rotate(centerx, centery, angle))
}

/// Shows a character with the large font.
#[pyfunction]
#[pyo3(
    signature = (char, charColor = WHITE, bgColor = BLACK),
    text_signature = "(char, charColor=(255, 255, 255), bgColor=(0, 0, 0))"
)]
fn insertBigChar(
    py: Python<'_>,
    char: &str,
    charColor: ColorArg,
    bgColor: ColorArg,
) -> PyResult<()> {
    let end = char.chars().next().map_or(0, char::len_utf8);
    draw(py, |canvas| {
        canvas.big_char(&char[..end], charColor.0, bgColor.0)
    })
}

/// Shows up to two characters. The sign of a number is below its digits.
#[pyfunction]
#[pyo3(
    signature = (chars, charColor = WHITE, bgColor = BLACK),
    text_signature = "(chars, charColor=(255, 255, 255), bgColor=(0, 0, 0))"
)]
fn display(
    py: Python<'_>,
    chars: &Bound<'_, PyAny>,
    charColor: ColorArg,
    bgColor: ColorArg,
) -> PyResult<()> {
    let negative = !chars.is_instance_of::<PyString>() && chars.lt(0)?;
    let text = chars.str()?;
    let text = text.to_string_lossy();
    let text = if negative {
        text.get(1..).unwrap_or_default()
    } else {
        &text
    };
    draw(py, |canvas| {
        canvas.small_text(text, negative, charColor.0, bgColor.0);
    })
}

/// Scrolls a text with the large font. `speed` is in 1..12.
#[pyfunction]
#[pyo3(
    signature = (text, textColor = WHITE, bgColor = BLACK, speed = 6),
    text_signature = "(text, textColor=(255, 255, 255), bgColor=(0, 0, 0), speed=6)"
)]
fn bigTextScroll(
    py: Python<'_>,
    text: &str,
    textColor: ColorArg,
    bgColor: ColorArg,
    speed: i32,
) -> PyResult<()> {
    scroll(
        py,
        &font::big_columns(text),
        0,
        textColor.0,
        bgColor.0,
        speed,
    )
}

/// Scrolls a text with the small font. `speed` is in 1..12.
#[pyfunction]
#[pyo3(
    signature = (text, textColor = ColorArg(Rgb(150, 150, 150)), bgColor = BLACK, speed = 5),
    text_signature = "(text, textColor=(150, 150, 150), bgColor=(0, 0, 0), speed=5)"
)]
fn smallTextScroll(
    py: Python<'_>,
    text: &str,
    textColor: ColorArg,
    bgColor: ColorArg,
    speed: i32,
) -> PyResult<()> {
    scroll(
        py,
        &font::small_columns(text),
        1,
        textColor.0,
        bgColor.0,
        speed,
    )
}

/// Releases all resources. There is nothing to release in the simulator.
#[pyfunction]
fn dispose() {}

fn scroll(
    py: Python<'_>,
    columns: &[u8],
    y: i64,
    color: Rgb,
    background: Rgb,
    speed: i32,
) -> PyResult<()> {
    if !(1..=12).contains(&speed) {
        let message = format!("speed must be in 1..12, got {speed}");
        return Err(PyValueError::new_err(message));
    }
    for step in scroll_steps(columns) {
        lock(&CANVAS).text(&step, 0, y, color, background);
        repaint(py)?;
        sleep(py, 0.3 / f64::from(speed))?;
    }
    Ok(())
}

fn checked_frame_origin(frame: i32) -> PyResult<(i32, i32)> {
    index("frame number", frame, FRAMES)?;
    Ok(frame_origin(frame))
}
