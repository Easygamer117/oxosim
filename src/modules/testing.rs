use pyo3::prelude::*;

use super::args::{Color, button};
use crate::device::{DEVICE, Frame, Tilt};

/// Takes the place of the person holding the board, for the tests of oxosim.
#[pymodule(submodule)]
pub mod testing {
    #[pymodule_export]
    use super::{frame, frames, press, release, set_tilt, tap, tone};
}

#[pyfunction]
fn press(pin: i32) -> PyResult<()> {
    DEVICE.press(button(pin)?);
    Ok(())
}

#[pyfunction]
fn release(pin: i32) -> PyResult<()> {
    DEVICE.release(button(pin)?);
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
    rows(&DEVICE.snapshot().frame)
}

/// Returns everything that the LEDs showed since the last call, even if it was only
/// for a moment. The first call starts recording.
#[pyfunction]
fn frames() -> Vec<Vec<Vec<Color>>> {
    DEVICE.take_history().iter().map(rows).collect()
}

fn rows(frame: &Frame) -> Vec<Vec<Color>> {
    let row = |y| (0..Frame::SIZE).map(|x| frame.get(x, y).into()).collect();
    (0..Frame::SIZE).map(row).collect()
}

#[pyfunction]
fn tone() -> Option<f64> {
    DEVICE.snapshot().tone
}
