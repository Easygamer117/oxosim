use std::sync::Mutex;
use std::time::{Duration, Instant};

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;

use super::args::{SHORT_PAUSE, sleep};
use crate::device::Input;
use crate::sync::lock;
use crate::{events, simulator};

const GRAVITY: f64 = 9.81;

/// Measures how the Oxocard is tilted, and notices taps.
///
/// Simulates the module `oxoaccelerometer` 1.15 of TigerJython4Kids.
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

/// There is only one, like on the board.
static INSTANCE: PyOnceLock<Py<Accelerometer>> = PyOnceLock::new();

/// The accelerometer of the board. `Accelerometer.create()` returns it.
#[pyclass(frozen, module = "oxoaccelerometer")]
pub struct Accelerometer(Mutex<State>);

#[derive(Default)]
struct State {
    callback: Option<Py<PyAny>>,
    rearm_time: Duration,
    /// When the sensor reacts to the next tap.
    ready: Option<Instant>,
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

    #[new]
    fn new() -> PyResult<Self> {
        Err(PyTypeError::new_err(
            "use Accelerometer.create() to get the accelerometer",
        ))
    }

    /// Returns the accelerometer, optionally with a function to call on each tap.
    #[staticmethod]
    #[pyo3(signature = (
        click_callback = None,
        *,
        trigger_level = 10,
        rearm_time = 0.2,
        click_config = 21,
    ))]
    fn create(
        py: Python<'_>,
        click_callback: Option<Py<PyAny>>,
        trigger_level: i32,
        rearm_time: f64,
        click_config: i32,
    ) -> PyResult<Py<Self>> {
        // There is only one kind of tap here.
        let _ = (trigger_level, click_config);
        let rearm_time = Duration::try_from_secs_f64(rearm_time)
            .map_err(|_| PyValueError::new_err("the rearm time must not be negative"))?;
        let has_callback = click_callback.is_some();
        let state = State {
            callback: click_callback,
            rearm_time,
            ready: None,
            seen: simulator::device(py)?.snapshot().taps,
        };
        let sensor = INSTANCE.get_or_try_init(py, || Py::new(py, Self(Mutex::default())))?;
        // The old callback is dropped after the lock.
        let old = std::mem::replace(&mut *lock(&sensor.get().0), state);
        drop(old);
        if has_callback {
            let handler = sensor.clone_ref(py);
            events::register(py, Input::Tapped, move |py| handler.get().on_tap(py))?;
        }
        Ok(sensor.clone_ref(py))
    }

    /// Returns the acceleration in all three directions in m/s².
    fn getValues(&self, py: Python<'_>) -> PyResult<(f64, f64, f64)> {
        let round = |value: f64| (value * GRAVITY * 100.0).round() / 100.0;
        let (x, y, z) = direction(py)?;
        Ok((round(x), round(y), round(z)))
    }

    /// Returns the acceleration as `(x, y, z)` in m/s².
    fn get(&self, py: Python<'_>) -> PyResult<(f64, f64, f64)> {
        self.getValues(py)
    }

    /// Returns the acceleration to the side in m/s².
    fn getX(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.getValues(py)?.0)
    }

    /// Returns the acceleration to the front or back in m/s².
    fn getY(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.getValues(py)?.1)
    }

    /// Returns the acceleration up or down in m/s².
    fn getZ(&self, py: Python<'_>) -> PyResult<f64> {
        Ok(self.getValues(py)?.2)
    }

    /// Returns how far the board is tilted to the side in degrees.
    fn getRoll(&self, py: Python<'_>) -> PyResult<i32> {
        let (x, _, _) = direction(py)?;
        Ok(whole_degrees(x.clamp(-1.0, 1.0).asin()))
    }

    /// Returns how far the board is tilted to the front or back in degrees.
    fn getPitch(&self, py: Python<'_>) -> PyResult<i32> {
        let (_, y, z) = direction(py)?;
        Ok(-whole_degrees(y.atan2(z)))
    }

    /// Returns whether the board was tapped since the last call.
    fn wasClicked(&self, py: Python<'_>) -> PyResult<bool> {
        sleep(py, SHORT_PAUSE)?;
        let taps = simulator::device(py)?.snapshot().taps;
        Ok(std::mem::replace(&mut lock(&self.0).seen, taps) != taps)
    }

    /// Returns the temperature of the sensor in degrees Celsius.
    fn getTemperature(&self) -> i32 {
        25
    }

    /// Stops the sensor. The function for taps is not called anymore.
    fn dispose(&self) {
        // The callback is dropped after the lock.
        let callback = lock(&self.0).callback.take();
        drop(callback);
    }
}

impl Accelerometer {
    /// The sensor ignores all taps until some time after the callback.
    fn on_tap(&self, py: Python<'_>) -> PyResult<()> {
        let callback = {
            let state = lock(&self.0);
            if state.ready.is_some_and(|ready| Instant::now() < ready) {
                return Ok(());
            }
            let callback = state.callback.as_ref();
            callback.map(|callback| callback.clone_ref(py))
        };
        let result = match callback {
            Some(callback) => callback.call0(py).map(drop),
            None => Ok(()),
        };
        let mut state = lock(&self.0);
        state.ready = Instant::now().checked_add(state.rearm_time);
        result
    }
}

/// The direction of gravity as x, y and z, which together have a length of 1.
fn direction(py: Python<'_>) -> PyResult<(f64, f64, f64)> {
    let tilt = simulator::device(py)?.snapshot().tilt;
    let (roll, pitch) = (tilt.roll.to_radians(), tilt.pitch.to_radians());
    // Adding 0 turns -0 into 0.
    Ok((
        roll.sin() * pitch.cos() + 0.0,
        -pitch.sin() + 0.0,
        roll.cos() * pitch.cos() + 0.0,
    ))
}

/// Cuts off the decimals, but 9.999999999 is still 10.
fn whole_degrees(angle: f64) -> i32 {
    let degrees = angle.to_degrees();
    (degrees + degrees.signum() * 1e-9) as i32
}
