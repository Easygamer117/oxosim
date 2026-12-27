use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use super::args::{self, SHORT_PAUSE, sleep};
use crate::device::{self, Input};
use crate::{events, simulator};

/// Reads the 6 buttons of the Oxocard.
///
/// Simulates the module `oxobutton` 2.2 of TigerJython4Kids.
#[pymodule(submodule)]
pub mod oxobutton {
    use super::device::Button as Pins;

    #[pymodule_export]
    use super::Button;

    #[pymodule_export]
    const BUTTON_L1: i32 = Pins::L1.pin();
    #[pymodule_export]
    const BUTTON_L2: i32 = Pins::L2.pin();
    #[pymodule_export]
    const BUTTON_L3: i32 = Pins::L3.pin();
    #[pymodule_export]
    const BUTTON_R1: i32 = Pins::R1.pin();
    #[pymodule_export]
    const BUTTON_R2: i32 = Pins::R2.pin();
    #[pymodule_export]
    const BUTTON_R3: i32 = Pins::R3.pin();
}

/// One of the buttons of the board.
#[pyclass(subclass, dict, module = "oxobutton")]
pub struct Button {
    button: device::Button,
    /// Whether it was pressed since the program asked last. As on the board, only
    /// the last object for a button notices this.
    pressed: Arc<AtomicBool>,
}

#[pymethods]
impl Button {
    /// Subclasses can have other arguments, so only `__init__` looks at them.
    #[new]
    #[pyo3(signature = (*_args, **_kwargs))]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> Self {
        Self {
            button: device::Button::L1,
            pressed: Arc::default(),
        }
    }

    #[pyo3(signature = (pinNumber, buttonClick = None))]
    fn __init__(
        slf: &Bound<'_, Self>,
        pinNumber: i32,
        buttonClick: Option<Py<PyAny>>,
    ) -> PyResult<()> {
        let py = slf.py();
        let button = args::button(pinNumber)?;
        let pressed = simulator::device(py)?.watch(button);
        *slf.borrow_mut() = Self { button, pressed };
        let input = Input::Released(button);
        match buttonClick {
            Some(callback) => events::register(py, input, move |py| {
                callback.call1(py, (pinNumber,)).map(drop)
            }),
            None => {
                events::unregister(input);
                Ok(())
            }
        }
    }

    /// Returns whether the button is down right now.
    fn isPressed(slf: &Bound<'_, Self>) -> PyResult<bool> {
        let py = slf.py();
        sleep(py, SHORT_PAUSE)?;
        let device = simulator::device(py)?;
        Ok(device.snapshot().pressed[slf.borrow().button.index()])
    }

    /// Returns whether the button was pressed since the last call.
    fn wasPressed(slf: &Bound<'_, Self>) -> PyResult<bool> {
        sleep(slf.py(), SHORT_PAUSE)?;
        Ok(slf.borrow().pressed.swap(false, Ordering::SeqCst))
    }
}
