use pyo3::prelude::*;

use super::args::{Color, index};
use crate::device::{Button, DEVICE, Frame, Tilt};

/// Takes the place of the person holding the board, for the tests of oxosim.
#[pymodule(submodule)]
pub mod testing {
    #[pymodule_export]
    use super::{frame, press, release, set_tilt, tap, tone};
}

#[pyfunction]
fn press(button: i32) -> PyResult<()> {
    DEVICE.press(Button::ALL[index("button", button, 6)?]);
    Ok(())
}

#[pyfunction]
fn release(button: i32) -> PyResult<()> {
    DEVICE.release(Button::ALL[index("button", button, 6)?]);
    Ok(())
}

#[pyfunction]
fn tap() {
    DEVICE.tap();
}

#[pyfunction]
fn set_tilt(roll: f64, pitch: f64) {
    DEVICE.set_tilt(Tilt { roll, pitch });
}

/// Returns the rows of what the LEDs show.
#[pyfunction]
fn frame() -> Vec<Vec<Color>> {
    let frame = DEVICE.snapshot().frame;
    let row = |y| (0..Frame::SIZE).map(|x| frame.get(x, y).into()).collect();
    (0..Frame::SIZE).map(row).collect()
}

#[pyfunction]
fn tone() -> Option<f64> {
    DEVICE.snapshot().tone
}
