use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use super::args::index;
use crate::device::{self, Input};
use crate::{events, simulator};

/// Reads the buttons of the Oxocard.
#[pymodule(submodule)]
pub mod oxobutton {
    #[pymodule_export]
    use super::Button;

    #[pymodule_export]
    const BUTTON_L1: usize = 0;
    #[pymodule_export]
    const BUTTON_L2: usize = 1;
    #[pymodule_export]
    const BUTTON_L3: usize = 2;
    #[pymodule_export]
    const BUTTON_R1: usize = 3;
    #[pymodule_export]
    const BUTTON_R2: usize = 4;
    #[pymodule_export]
    const BUTTON_R3: usize = 5;
}

/// One of the buttons, optionally with a function to call when it is pressed.
#[pyclass(subclass, dict, module = "oxobutton")]
pub struct Button {
    button: device::Button,
    /// How often it was pressed when the program asked last.
    seen: u64,
}

#[pymethods]
impl Button {
    /// Subclasses can have other arguments, so only `__init__` looks at them.
    #[new]
    #[pyo3(signature = (*_args, **_kwargs))]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> Self {
        Self {
            button: device::Button::L1,
            seen: 0,
        }
    }

    #[pyo3(signature = (buttonID, callback = None))]
    fn __init__(slf: &Bound<'_, Self>, buttonID: i32, callback: Option<Py<PyAny>>) -> PyResult<()> {
        let py = slf.py();
        let button = device::Button::ALL[index("button", buttonID, 6)?];
        let device = simulator::device(py)?;
        {
            let mut this = slf.borrow_mut();
            this.button = button;
            this.seen = device.snapshot().presses[button.index()];
        }
        if let Some(callback) = callback {
            events::register(py, Input::Pressed(button), move |py| {
                callback.call1(py, (buttonID,)).map(drop)
            })?;
        }
        Ok(())
    }

    fn isPressed(&self, py: Python<'_>) -> PyResult<bool> {
        let device = simulator::device(py)?;
        Ok(device.snapshot().pressed[self.button.index()])
    }

    /// Returns whether the button was pressed since the last call.
    fn wasPressed(&mut self, py: Python<'_>) -> PyResult<bool> {
        let presses = simulator::device(py)?.snapshot().presses[self.button.index()];
        Ok(std::mem::replace(&mut self.seen, presses) != presses)
    }
}
