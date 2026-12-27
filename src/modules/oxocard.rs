use std::sync::Mutex;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyList, PyString, PyTuple};

use super::args::{
    BASE_COLORS, Color, ColorArg, DimFactor, SHORT_PAUSE, Truth, add_colors, index, point, sleep,
};
use super::random::Bag;
use crate::canvas::{Canvas, FRAMES, SMALL_TOP, frame_origin, scroll_steps};
use crate::device::{Frame, Rgb};
use crate::sync::lock;
use crate::{font, simulator};

const BLACK: ColorArg = ColorArg(Rgb::BLACK);
const WHITE: ColorArg = ColorArg(Rgb::WHITE);

static CANVAS: Mutex<Canvas> = Mutex::new(Canvas::new());
static COLORS: Bag<Rgb> = Bag::new(|| BASE_COLORS.to_vec());
static POSITIONS: Bag<(usize, usize)> = Bag::new(|| {
    let size = Frame::SIZE;
    (0..size * size).map(|i| (i % size, i / size)).collect()
});

/// Changes the canvas, and shows it if this should happen automatically.
fn draw(py: Python<'_>, change: impl FnOnce(&mut Canvas)) -> PyResult<()> {
    let mut canvas = lock(&CANVAS);
    change(&mut canvas);
    let auto_repaint = canvas.auto_repaint;
    drop(canvas);
    if auto_repaint { repaint(py) } else { Ok(()) }
}

/// Draws on the 8x8 LEDs of the Oxocard.
///
/// Simulates the module `oxocard` 1.05 of TigerJython4Kids.
#[pymodule(submodule)]
pub mod oxocard {
    use super::*;

    #[pymodule_export]
    use super::{
        bigTextScroll, clear, dim, display, dispose, dot, enableRepaint, getArray, getColor,
        getColorInt, getOrigin, getRandomColor, getRandomPos, image, insertBigChar, intToRGB,
        reduce, reduceBrightness, repaint, rgbToInt, setOrigin, smallTextScroll,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module)
    }
}

/// Everything in `oxocard`, plus shapes, frames and transformations.
///
/// Simulates the module `oxocardext` 1.04 of TigerJython4Kids.
#[pymodule(submodule)]
pub mod oxocardext {
    use super::*;

    #[pymodule_export]
    use super::{
        arrow, bigTextScroll, circle, clear, clearFrame, clearWindow, dim, display, dispose, dot,
        enableRepaint, fillCircle, fillRectangle, getArray, getColor, getColorInt, getOrigin,
        getRandomColor, getRandomPos, image, insertBigChar, intToRGB, line, rectangle, reduce,
        reduceBrightness, repaint, rgbToInt, rotate, setFrame, setOrigin, smallTextScroll,
        translate,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module)
    }
}

/// Converts `(red, green, blue)` to a color number.
#[pyfunction]
pub fn rgbToInt(c: ColorArg) -> u32 {
    c.0.number()
}

/// Converts a color number to `(red, green, blue)`.
#[pyfunction]
pub fn intToRGB(c: ColorArg) -> Color {
    c.0.into()
}

/// Returns a darker version of a color.
#[pyfunction]
pub fn reduceBrightness(color: ColorArg, divider: f64) -> PyResult<Color> {
    if divider > 0.0 {
        Ok(color.0.reduced(divider).into())
    } else {
        Err(PyValueError::new_err("the divider must be positive"))
    }
}

/// Divides the brightness of a color.
#[pyfunction]
fn reduce(color: ColorArg, r: f64) -> PyResult<Color> {
    reduceBrightness(color, r)
}

/// Returns a random position on the LEDs as `(x, y)`.
#[pyfunction]
pub fn getRandomPos(py: Python<'_>) -> PyResult<(usize, usize)> {
    POSITIONS.take(py)
}

/// Returns a random color from `BASE_COLORS`.
#[pyfunction]
pub fn getRandomColor(py: Python<'_>) -> PyResult<Color> {
    COLORS.take(py).map(Color::from)
}

/// Fills the whole canvas with a color, or turns everything off.
#[pyfunction]
#[pyo3(signature = (color = BLACK, /), text_signature = "(color=(0, 0, 0), /)")]
fn clear(py: Python<'_>, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.clear(color.0))
}

/// Fills the visible part of the canvas, or turns it off.
#[pyfunction]
#[pyo3(signature = (color = BLACK, /), text_signature = "(color=(0, 0, 0), /)")]
fn clearWindow(py: Python<'_>, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.clear_window(color.0))
}

/// Fills one of the 9 frames of the canvas, or turns it off.
#[pyfunction]
#[pyo3(
    signature = (frameNumber, color = BLACK, /),
    text_signature = "(frameNumber, color=(0, 0, 0), /)"
)]
fn clearFrame(py: Python<'_>, frameNumber: i32, color: ColorArg) -> PyResult<()> {
    let origin = checked_frame_origin(frameNumber)?;
    draw(py, |canvas| canvas.clear_frame(origin, color.0))
}

/// Moves the window, the part of the canvas that the LEDs show.
#[pyfunction]
#[pyo3(signature = (x, y = None, /))]
fn setOrigin(py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
    let origin = point(x, y)?;
    draw(py, |canvas| canvas.origin = origin)
}

/// Returns the position of the window on the canvas.
#[pyfunction]
fn getOrigin() -> (i32, i32) {
    lock(&CANVAS).origin
}

/// Shows one of the 9 frames of the canvas.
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

/// Turns on or off that every drawing function updates the LEDs.
#[pyfunction]
fn enableRepaint(enable: Truth) {
    lock(&CANVAS).auto_repaint = enable.0;
}

/// Shows the current drawing on the LEDs.
#[pyfunction]
fn repaint(py: Python<'_>) -> PyResult<()> {
    // The LEDs show what a callback draws during the pause.
    sleep(py, SHORT_PAUSE)?;
    let frame = lock(&CANVAS).frame();
    simulator::device(py)?.show(frame);
    Ok(())
}

/// Sets the color of a single pixel.
#[pyfunction]
fn dot(py: Python<'_>, x: i32, y: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.set(x.into(), y.into(), color.0))
}

/// Draws a line in one of 8 directions.
#[pyfunction]
fn line(py: Python<'_>, x: i32, y: i32, dir: i32, length: i32, color: ColorArg) -> PyResult<()> {
    if length <= 0 {
        return Ok(());
    }
    let dir = dir.rem_euclid(8) as usize;
    draw(py, |canvas| canvas.line(x, y, dir, length, color.0))
}

/// Draws an arrow.
#[pyfunction]
fn arrow(py: Python<'_>, x: i32, y: i32, dir: i32, length: i32, color: ColorArg) -> PyResult<()> {
    let Ok(dir) = usize::try_from(dir) else {
        return Ok(());
    };
    if length <= 0 {
        return Ok(());
    }
    draw(py, |canvas| canvas.arrow(x, y, dir, length, color.0))
}

/// Draws the outline of a rectangle.
#[pyfunction]
fn rectangle(py: Python<'_>, ulx: i32, uly: i32, w: i32, h: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.rectangle(ulx, uly, w, h, color.0))
}

/// Draws a filled rectangle.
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

/// Draws the outline of a circle.
#[pyfunction]
fn circle(py: Python<'_>, xcenter: i32, ycenter: i32, r: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| canvas.circle(xcenter, ycenter, r, color.0))
}

/// Draws a filled circle.
#[pyfunction]
fn fillCircle(py: Python<'_>, xcenter: i32, ycenter: i32, r: i32, color: ColorArg) -> PyResult<()> {
    draw(py, |canvas| {
        canvas.fill_circle(xcenter, ycenter, r, color.0)
    })
}

/// Returns the color of a pixel.
#[pyfunction]
#[pyo3(signature = (x, y, /))]
fn getColor(x: i32, y: i32) -> Color {
    lock(&CANVAS).get(x.into(), y.into()).into()
}

/// Returns the color of a pixel as a number.
#[pyfunction]
#[pyo3(signature = (x, y, /))]
fn getColorInt(x: i32, y: i32) -> u32 {
    lock(&CANVAS).get(x.into(), y.into()).number()
}

/// Draws a picture from rows of colors.
#[pyfunction]
fn image(py: Python<'_>, matrix: &Bound<'_, PyAny>) -> PyResult<()> {
    let color = |color: PyResult<Bound<'_, PyAny>>| Ok(color?.extract::<ColorArg>()?.0);
    let rows = matrix
        .try_iter()?
        .map(|row| row?.try_iter()?.map(color).collect())
        .collect::<PyResult<Vec<Vec<Rgb>>>>()?;
    draw(py, |canvas| canvas.image(&rows))
}

/// Returns the color numbers of the whole canvas.
#[pyfunction]
fn getArray<'py>(py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
    let pixels = *lock(&CANVAS).pixels();
    let rows = pixels
        .iter()
        .map(|row| PyList::new(py, row.map(Rgb::number)))
        .collect::<PyResult<Vec<_>>>()?;
    PyTuple::new(py, rows)
}

/// Moves everything on the canvas.
#[pyfunction]
fn translate(py: Python<'_>, vector: &Bound<'_, PyAny>) -> PyResult<()> {
    let (dx, dy) = point(vector, None)?;
    draw(py, |canvas| canvas.translate(dx, dy))
}

/// Rotates everything on the canvas clockwise.
#[pyfunction]
fn rotate(py: Python<'_>, centerx: f64, centery: f64, angle: f64) -> PyResult<()> {
    draw(py, |canvas| canvas.rotate(centerx, centery, angle))
}

/// Shows a single character with the large font.
#[pyfunction]
#[pyo3(
    signature = (char, charColor = WHITE, bgColor = BLACK),
    text_signature = "(char, charColor=(255, 255, 255), bgColor=(0, 0, 0))"
)]
fn insertBigChar(
    py: Python<'_>,
    char: &Bound<'_, PyAny>,
    charColor: ColorArg,
    bgColor: ColorArg,
) -> PyResult<()> {
    if !char.is_instance_of::<PyString>() && !char.is_instance_of::<PyInt>() {
        return Err(PyTypeError::new_err("expected a character or a digit"));
    }
    let text = char.str()?;
    let text = text.to_string_lossy();
    if text.chars().count() != 1 {
        let message = format!("expected a single character, got {text:?}");
        return Err(PyValueError::new_err(message));
    }
    let columns = big_columns(&text)?;
    draw(py, |canvas| {
        canvas.text(&columns, 0, charColor.0, bgColor.0)
    })
}

/// Shows a number or a text with up to two characters.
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
    // Only numbers have a sign below the digits, and decimals are cut off.
    let number = match chars.cast::<PyFloat>() {
        Ok(number) => py.get_type::<PyInt>().call1((number,))?,
        Err(_) => chars.clone(),
    };
    let negative = number.is_instance_of::<PyInt>() && number.lt(0)?;
    let text = if negative { number.neg()? } else { number };
    let text: String = text.str()?.to_string_lossy().chars().take(2).collect();
    let columns = font::small_columns(&text);
    draw(py, |canvas| {
        canvas.small_text(&columns, negative, charColor.0, bgColor.0);
    })
}

/// Scrolls a text to the left with the large font.
#[pyfunction]
#[pyo3(
    signature = (text, textColor = WHITE, bgColor = BLACK, speed = 10),
    text_signature = "(text, textColor=(255, 255, 255), bgColor=(0, 0, 0), speed=10)"
)]
fn bigTextScroll(
    py: Python<'_>,
    text: &str,
    textColor: ColorArg,
    bgColor: ColorArg,
    speed: i32,
) -> PyResult<()> {
    let columns = big_columns(text)?;
    scroll(py, &columns, 0, textColor.0, bgColor.0, speed)
}

/// Scrolls a text to the left with the small font.
#[pyfunction]
#[pyo3(
    signature = (text, textColor = WHITE, bgColor = BLACK, speed = 5),
    text_signature = "(text, textColor=(255, 255, 255), bgColor=(0, 0, 0), speed=5)"
)]
fn smallTextScroll(
    py: Python<'_>,
    text: &str,
    textColor: ColorArg,
    bgColor: ColorArg,
    speed: i32,
) -> PyResult<()> {
    let mut columns = font::small_columns(text);
    // The text moves in pairs of characters, a single one is on the left.
    let count = text.chars().count();
    if count > 2 && count % 2 == 1 {
        columns = [font::small_columns(" "), columns].concat();
    }
    scroll(py, &columns, SMALL_TOP, textColor.0, bgColor.0, speed)
}

/// Releases the memory of the module.
#[pyfunction]
pub fn dispose() {}

fn big_columns(text: &str) -> PyResult<Vec<u8>> {
    font::big_columns(text).map_err(|char| {
        PyValueError::new_err(format!("the large font of the board has no {char:?}"))
    })
}

/// Also shows the text if automatic rendering is off.
fn scroll(
    py: Python<'_>,
    columns: &[u8],
    y: i64,
    color: Rgb,
    background: Rgb,
    speed: i32,
) -> PyResult<()> {
    if columns.is_empty() {
        return Ok(());
    }
    if columns.len() <= Frame::SIZE {
        lock(&CANVAS).text(columns, y, color, background);
        return repaint(py);
    }
    let speed = f64::from(speed.clamp(1, 12));
    let pause = 10_f64.powf((14.0 - speed) / 4.0) / 1000.0;
    for step in scroll_steps(columns) {
        lock(&CANVAS).text(step, y, color, background);
        repaint(py)?;
        sleep(py, pause)?;
    }
    Ok(())
}

fn checked_frame_origin(frame: i32) -> PyResult<(i32, i32)> {
    index("frame number", frame, FRAMES)?;
    Ok(frame_origin(frame))
}
