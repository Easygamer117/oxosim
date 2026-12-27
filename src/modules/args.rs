//! Arguments and constants that several modules have in common.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use crate::device::{Button, Rgb};

/// Colors are tuples in Python.
pub type Color = (u8, u8, u8);

impl From<Rgb> for Color {
    fn from(Rgb(r, g, b): Rgb) -> Self {
        (r, g, b)
    }
}

/// An RGB tuple or a color number
pub struct ColorArg(pub Rgb);

impl<'py> FromPyObject<'_, 'py> for ColorArg {
    type Error = PyErr;

    fn extract(color: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        if let Ok(number) = color.extract() {
            return Ok(Self(Rgb::from_number(number)));
        }
        let components = color
            .try_iter()?
            .map(|component| component?.extract())
            .collect::<PyResult<Vec<i64>>>()?;
        let &[r, g, b] = components.as_slice() else {
            let count = components.len();
            let message = format!("a color needs 3 components, got {count}");
            return Err(PyValueError::new_err(message));
        };
        rgb(r, g, b).map(Self)
    }
}

fn rgb(r: i64, g: i64, b: i64) -> PyResult<Rgb> {
    match (r.try_into(), g.try_into(), b.try_into()) {
        (Ok(r), Ok(g), Ok(b)) => Ok(Rgb(r, g, b)),
        _ => Err(PyValueError::new_err(format!(
            "color components must be in 0..255, got ({r}, {g}, {b})"
        ))),
    }
}

/// Accepts a color, or its components as three arguments.
pub fn color(r: &Bound<'_, PyAny>, g: Option<i64>, b: Option<i64>) -> PyResult<Rgb> {
    match (g, b) {
        (Some(g), Some(b)) => rgb(r.extract()?, g, b),
        (None, None) => r.extract::<ColorArg>().map(|color| color.0),
        _ => Err(PyTypeError::new_err("a color needs r, g and b")),
    }
}

/// Accepts two arguments, or a sequence with both.
pub fn point(x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<(i32, i32)> {
    if let Some(y) = y {
        return Ok((x.extract()?, y));
    }
    if x.extract::<i64>().is_ok() {
        return Err(PyTypeError::new_err("expected x and y, or a point"));
    }
    let coordinates = x
        .try_iter()?
        .map(|coordinate| coordinate?.extract())
        .collect::<PyResult<Vec<i32>>>()?;
    match coordinates[..] {
        [x, y] => Ok((x, y)),
        _ => Err(PyValueError::new_err("a point needs 2 coordinates")),
    }
}

/// Anything that Python treats as true or false
pub struct Truth(pub bool);

impl<'py> FromPyObject<'_, 'py> for Truth {
    type Error = PyErr;

    fn extract(value: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        value.is_truthy().map(Self)
    }
}

/// A divisor for the brightness
pub struct DimFactor(pub f64);

impl<'py> FromPyObject<'_, 'py> for DimFactor {
    type Error = PyErr;

    fn extract(factor: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        let factor = factor.extract()?;
        if factor >= 1.0 {
            Ok(Self(factor))
        } else {
            Err(PyValueError::new_err("the dim factor must be at least 1"))
        }
    }
}

/// Returns the button that is connected to a pin.
pub fn button(pin: i32) -> PyResult<Button> {
    let button = Button::ALL.into_iter().find(|button| button.pin() == pin);
    button.ok_or_else(|| {
        let message = format!("{pin} is not a button, use a constant such as BUTTON_L1");
        PyValueError::new_err(message)
    })
}

/// Returns `value` if it is in 0..`end`.
pub fn index(name: &str, value: i32, end: i32) -> PyResult<usize> {
    match usize::try_from(value) {
        Ok(index) if value < end => Ok(index),
        _ => Err(PyValueError::new_err(format!(
            "{name} must be in 0..{}, got {value}",
            end - 1
        ))),
    }
}

/// The board needs this many seconds to show something. It also waits so long
/// when a program asks for an input, because most programs do this in a loop.
pub const SHORT_PAUSE: f64 = 0.01;

/// Waits like `time.sleep`, which callbacks can interrupt.
pub fn sleep(py: Python<'_>, seconds: f64) -> PyResult<()> {
    // An input can arrive just before the sleep, which then doesn't notice it.
    py.check_signals()?;
    py.import("time")?.call_method1("sleep", (seconds,))?;
    Ok(())
}

const RED: Rgb = Rgb(255, 0, 0);
const GREEN: Rgb = Rgb(0, 255, 0);
const BLUE: Rgb = Rgb(0, 0, 255);
const YELLOW: Rgb = Rgb(255, 255, 0);
const CYAN: Rgb = Rgb(0, 255, 255);
const MAGENTA: Rgb = Rgb(255, 0, 255);
pub const BASE_COLORS: [Rgb; 7] = [RED, GREEN, BLUE, Rgb::WHITE, YELLOW, CYAN, MAGENTA];

/// Adds what all modules that draw have in common.
pub fn add_colors(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let colors = BASE_COLORS.map(Color::from);
    let names = ["RED", "GREEN", "BLUE", "WHITE", "YELLOW", "CYAN", "MAGENTA"];
    for (name, color) in names.into_iter().zip(colors) {
        module.add(name, color)?;
    }
    module.add("BLACK", Color::from(Rgb::BLACK))?;
    module.add("BASE_COLORS", PyTuple::new(py, colors)?)?;
    let int = py.get_type::<pyo3::types::PyInt>();
    let color = py
        .get_type::<PyTuple>()
        .as_any()
        .get_item((&int, &int, &int))?;
    module.add("Color", color)?;
    module.add("sleep", py.import("time")?.getattr("sleep")?)
}
