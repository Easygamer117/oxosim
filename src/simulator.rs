//! Connects the program with the display.
//!
//! The display opens when the program uses the device for the first time, so that
//! only importing the modules has no effect.

use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyMemoryView, PyType};

use crate::device::{DEVICE, Device};
use crate::display::output::LineSender;
use crate::display::{Display, Outcome};
use crate::events;
use crate::sync::lock;

/// Turns the display off if it is set.
const HEADLESS: &str = "OXOSIM_HEADLESS";

static STARTED: AtomicBool = AtomicBool::new(false);
static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

struct Running {
    display: Display,
    output: Output,
    streams: Vec<Stream>,
}

/// What the program prints, or `None` after the display was closed.
type Output = Arc<Mutex<Option<LineSender>>>;

/// `sys.stdin`, `sys.stdout` or `sys.stderr`
struct Stream {
    name: &'static str,
    original: Py<PyAny>,
    replacement: Py<PyAny>,
}

impl Stream {
    fn restore(&self, py: Python<'_>) -> PyResult<()> {
        let sys = py.import("sys")?;
        if sys.getattr(self.name)?.is(&self.replacement) {
            sys.setattr(self.name, &self.original)?;
        }
        Ok(())
    }
}

/// Returns the device, and opens the display if this is the first time.
pub fn device(py: Python<'_>) -> PyResult<&'static Device> {
    if !STARTED.swap(true, Ordering::SeqCst) && can_show(py)? {
        start(py)?;
    }
    Ok(&DEVICE)
}

fn can_show(py: Python<'_>) -> PyResult<bool> {
    let headless = std::env::var_os(HEADLESS).is_some_and(|value| !value.is_empty());
    if headless || !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Ok(false);
    }
    let sys = py.import("sys")?;
    // The terminal belongs to the program that started this one.
    if let Ok(multiprocessing) = sys.getattr("modules")?.get_item("multiprocessing")
        && !multiprocessing.call_method0("parent_process")?.is_none()
    {
        return Ok(false);
    }
    // The display and the interactive mode of Python both need the keyboard.
    let interactive =
        sys.hasattr("ps1")? || sys.getattr("flags")?.getattr("interactive")?.is_truthy()?;
    Ok(!interactive && is_terminal(&sys.getattr("stdout")?))
}

fn is_terminal(stream: &Bound<'_, PyAny>) -> bool {
    let result = stream.call_method0("isatty");
    result
        .and_then(|result| result.is_truthy())
        .unwrap_or(false)
}

fn start(py: Python<'_>) -> PyResult<()> {
    let sys = py.import("sys")?;
    let threading = py.import("threading")?;
    let main_thread = threading.call_method0("main_thread")?;
    if threading.call_method0("current_thread")?.is(&main_thread) {
        events::install(py)?;
    }
    let mut outputs = Vec::new();
    for name in ["stdout", "stderr"] {
        let stream = sys.getattr(name)?;
        if is_terminal(&stream) {
            stream.call_method0("flush")?;
            outputs.push(name);
        }
    }
    let finish = wrap_pyfunction!(finish, py)?;
    py.import("atexit")?.call_method1("register", (finish,))?;
    let os = py.import("os")?;
    if os.hasattr("register_at_fork")? {
        let options = PyDict::new(py);
        options.set_item("after_in_child", wrap_pyfunction!(forget, py)?)?;
        os.call_method("register_at_fork", (), Some(&options))?;
    }

    let (display, lines) = py
        .detach(Display::open)
        .map_err(|error| PyRuntimeError::new_err(format!("could not open the display: {error}")))?;
    let output = Arc::new(Mutex::new(Some(LineSender::new(lines))));
    *lock(&RUNNING) = Some(Running {
        display,
        output: Arc::clone(&output),
        streams: Vec::new(),
    });

    // The display needs the keyboard, so there is no input for the program.
    let devnull = os.getattr("devnull")?;
    let no_input = py.import("builtins")?.call_method1("open", (devnull,))?;
    replace(py, "stdin", &no_input)?;
    for name in outputs {
        replace(py, name, &text_stream(py, name, Arc::clone(&output))?)?;
    }
    Ok(())
}

fn replace(py: Python<'_>, name: &'static str, replacement: &Bound<'_, PyAny>) -> PyResult<()> {
    let sys = py.import("sys")?;
    let stream = Stream {
        name,
        original: sys.getattr(name)?.unbind(),
        replacement: replacement.clone().unbind(),
    };
    sys.setattr(name, replacement)?;
    if let Some(running) = &mut *lock(&RUNNING) {
        running.streams.push(stream);
    }
    Ok(())
}

/// Closes the display at the end of the program.
#[pyfunction]
fn finish(py: Python<'_>) -> PyResult<()> {
    events::stop();
    let Some(running) = lock(&RUNNING).take() else {
        return Ok(());
    };
    for stream in &running.streams {
        let _ = stream.replacement.call_method0(py, "flush");
        stream.restore(py)?;
        if stream.name == "stdin" {
            let _ = stream.replacement.call_method0(py, "close");
        }
    }
    // Python remembers an exception that ended the program.
    let failed = py.import("sys")?.hasattr("last_value")?;
    let outcome = if failed {
        Outcome::Failed
    } else {
        Outcome::Finished
    };
    py.detach(|| {
        // The last line can be incomplete.
        let output = lock(&running.output).take();
        drop(output);
        running.display.close(outcome);
    });
    Ok(())
}

/// Forked processes don't have the thread of the display, only the original does.
#[pyfunction]
fn forget(py: Python<'_>) -> PyResult<()> {
    let Some(running) = lock(&RUNNING).take() else {
        return Ok(());
    };
    for stream in &running.streams {
        stream.restore(py)?;
    }
    // Another thread that does not exist here can have the lock.
    if let Ok(mut output) = running.output.try_lock() {
        std::mem::forget(output.take());
    }
    std::mem::forget(running);
    Ok(())
}

/// Creates a text stream like the ones of Python, but for the display. It has no
/// buffer, because callbacks can't print while the buffer is being written.
fn text_stream<'py>(
    py: Python<'py>,
    name: &'static str,
    output: Output,
) -> PyResult<Bound<'py, PyAny>> {
    let io = py.import("io")?;
    let raw = RawOutput {
        name,
        output,
        closed: AtomicBool::new(false),
    };
    let options = PyDict::new(py);
    options.set_item("encoding", "utf-8")?;
    options.set_item("errors", "backslashreplace")?;
    options.set_item("write_through", true)?;
    let stream = io.call_method("TextIOWrapper", (Py::new(py, raw)?,), Some(&options))?;
    stream.setattr("mode", "w")?;
    Ok(stream)
}

/// Implements what `io.TextIOWrapper` expects from a binary stream.
#[pyclass(frozen, module = "oxosim._native")]
struct RawOutput {
    name: &'static str,
    output: Output,
    closed: AtomicBool,
}

#[pymethods]
impl RawOutput {
    fn write(&self, py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<usize> {
        let data = PyMemoryView::from(data)?.call_method0("tobytes")?;
        let data = data.cast_into::<PyBytes>()?;
        let data = data.as_bytes();
        // This waits if the display can't keep up.
        py.detach(|| match &mut *lock(&self.output) {
            Some(output) => {
                output.write(data);
                Ok(())
            }
            None if self.name == "stderr" => io::stderr().write_all(data),
            None => io::stdout().write_all(data),
        })?;
        Ok(data.len())
    }

    fn fileno(&self, py: Python<'_>) -> PyResult<i32> {
        let error = py.import("io")?.getattr("UnsupportedOperation")?;
        Err(PyErr::from_type(error.cast_into::<PyType>()?, "fileno"))
    }

    fn flush(&self) {}

    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    #[getter]
    fn closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    #[getter]
    fn name(&self) -> String {
        format!("<{}>", self.name)
    }

    fn readable(&self) -> bool {
        false
    }

    fn writable(&self) -> bool {
        true
    }

    fn seekable(&self) -> bool {
        false
    }

    fn isatty(&self) -> bool {
        false
    }
}
