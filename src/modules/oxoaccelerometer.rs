use std::sync::Mutex;
use std::time::{Duration, Instant};

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use crate::device::{Input, Tilt};
use crate::sync::lock;
use crate::{events, simulator};

const GRAVITY: f64 = 9.81;

/// Reads the accelerometer of the Oxocard.
#[pymodule(submodule)]
pub mod oxoaccelerometer {
    use super::*;

    #[pymodule_export]
    use super::Accelerometer;

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add("Accel", module.py().get_type::<Accelerometer>())
    }
}

/// The accelerometer. Use `Accelerometer.create()` to get one.
#[pyclass(frozen, subclass, dict, module = "oxoaccelerometer")]
pub struct Accelerometer(Mutex<State>);

#[derive(Default)]
struct State {
    callback: Option<Py<PyAny>>,
    rearm_time: Duration,
    called: Option<Instant>,
    /// How often the board was tapped when the program asked last.
    seen: u64,
}

#[pymethods]
impl Accelerometer {
    #[classattr]
    const SINGLE_CLICK_X: i32 = 1;
    #[classattr]
    const DOUBLE_CLICK_X: i32 = 2;
    #[classattr]
    const SINGLE_CLICK_Y: i32 = 4;
    #[classattr]
    const DOUBLE_CLICK_Y: i32 = 8;
    #[classattr]
    const SINGLE_CLICK_Z: i32 = 16;
    #[classattr]
    const DOUBLE_CLICK_Z: i32 = 32;

    /// Subclasses can have other arguments, so only `__init__` looks at them.
    #[new]
    #[pyo3(signature = (*_args, **_kwargs))]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> Self {
        Self(Mutex::default())
    }

    #[pyo3(signature = (callback = None, rearm_time = 0.2))]
    fn __init__(
        slf: &Bound<'_, Self>,
        callback: Option<Py<PyAny>>,
        rearm_time: f64,
    ) -> PyResult<()> {
        let py = slf.py();
        let rearm_time = Duration::try_from_secs_f64(rearm_time)
            .map_err(|_| PyValueError::new_err("the rearm time must not be negative"))?;
        let has_callback = callback.is_some();
        let state = State {
            callback,
            rearm_time,
            called: None,
            seen: simulator::device(py)?.snapshot().taps,
        };
        // The old callback is dropped after the lock.
        let old = std::mem::replace(&mut *lock(&slf.get().0), state);
        drop(old);
        if has_callback {
            let sensor = slf.clone().unbind();
            events::register(py, Input::Tapped, move |py| sensor.get().on_tap(py))?;
        }
        Ok(())
    }

    /// Creates a sensor, optionally with a function to call on each tap.
    ///
    /// The simulator has a single kind of tap, so `trigger_level` and
    /// `click_config` have no effect.
    #[staticmethod]
    #[pyo3(signature = (callback = None, trigger_level = 10, rearm_time = 0.2, click_config = 21))]
    fn create(
        py: Python<'_>,
        callback: Option<Py<PyAny>>,
        trigger_level: i32,
        rearm_time: f64,
        click_config: i32,
    ) -> PyResult<Bound<'_, PyAny>> {
        let _ = (trigger_level, click_config);
        py.get_type::<Self>().call1((callback, rearm_time))
    }

    /// Returns the acceleration in x, y and z direction in m/s^2.
    fn get(&self, py: Python<'_>) -> PyResult<(f64, f64, f64)> {
        let tilt = tilt(py)?;
        let (roll, pitch) = (tilt.roll.to_radians(), tilt.pitch.to_radians());
        Ok((
            GRAVITY * roll.sin() * pitch.cos(),
            GRAVITY * pitch.sin(),
            GRAVITY * roll.cos() * pitch.cos(),
        ))
    }

    /// The same as `get`.
    fn getValues(&self, py: Python<'_>) -> PyResult<(f64, f64, f64)> {
        self.get(py)
    }

    /// Returns the acceleration in x direction in m/s^2.
    fn getX(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.get(py)?.0)
    }

    /// Returns the acceleration in y direction in m/s^2.
    fn getY(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.get(py)?.1)
    }

    /// Returns the acceleration in z direction in m/s^2.
    fn getZ(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.get(py)?.2)
    }

    /// Returns the sideways tilt in degrees, positive to the right.
    fn getRoll(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(tilt(py)?.roll)
    }

    /// Returns the forward tilt in degrees, positive away from the user.
    fn getPitch(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(tilt(py)?.pitch)
    }

    /// Returns whether the board was tapped since the last call.
    fn wasClicked(&self, py: Python<'_>) -> PyResult<bool> {
        let taps = simulator::device(py)?.snapshot().taps;
        Ok(std::mem::replace(&mut lock(&self.0).seen, taps) != taps)
    }

    /// Returns the temperature in degrees Celsius, always 25 here.
    fn getTemperature(&self) -> f64 {
        25.0
    }

    fn dispose(&self) {
        // The callback is dropped after the lock.
        let callback = lock(&self.0).callback.take();
        drop(callback);
    }
}

impl Accelerometer {
    fn on_tap(&self, py: Python<'_>) -> PyResult<()> {
        let callback = {
            let mut state = lock(&self.0);
            if state
                .called
                .is_some_and(|called| called.elapsed() < state.rearm_time)
            {
                return Ok(());
            }
            state.called = Some(Instant::now());
            state
                .callback
                .as_ref()
                .map(|callback| callback.clone_ref(py))
        };
        match callback {
            Some(callback) => callback.call0(py).map(drop),
            None => Ok(()),
        }
    }
}

fn tilt(py: Python<'_>) -> PyResult<Tilt> {
    Ok(simulator::device(py)?.snapshot().tilt)
}
