//! Runs callbacks on the main thread, where they interrupt the program.
//!
//! Only a signal can interrupt a program that is sleeping. Python uses SIGINT for
//! Ctrl+C, and this is also the only one that works on Windows.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use pyo3::exceptions::{PyKeyboardInterrupt, PySystemExit};
use pyo3::prelude::*;

use crate::device::{DEVICE, Input};
use crate::sync::lock;

type Handler = dyn Fn(Python<'_>) -> PyResult<()> + Send + Sync;

static HANDLERS: Mutex<Vec<(Input, Arc<Handler>)>> = Mutex::new(Vec::new());
static PENDING: Mutex<VecDeque<Input>> = Mutex::new(VecDeque::new());
/// What reacted to the signal before, usually by raising `KeyboardInterrupt`.
static PREVIOUS: OnceLock<Py<PyAny>> = OnceLock::new();

/// Whether the next signal comes from here. There is never more than one on its
/// way, because the system can merge several into one.
static SIGNALED: AtomicBool = AtomicBool::new(false);
static DISPATCHING: AtomicBool = AtomicBool::new(false);
static QUITTING: AtomicBool = AtomicBool::new(false);
static STOPPED: AtomicBool = AtomicBool::new(false);

/// Takes over the signal. Python only allows this on the main thread.
pub fn install(py: Python<'_>) -> PyResult<()> {
    if PREVIOUS.get().is_some() {
        return Ok(());
    }
    let signal = py.import("signal")?;
    let handler = wrap_pyfunction!(on_signal, py)?;
    let previous = signal.call_method1("signal", (libc::SIGINT, handler))?;
    signals::remember_main_thread();
    let _ = PREVIOUS.set(previous.unbind());
    DEVICE.set_listener(post);
    Ok(())
}

/// Calls `handler` on the main thread for each `input`, instead of the last one.
pub fn register(
    py: Python<'_>,
    input: Input,
    handler: impl Fn(Python<'_>) -> PyResult<()> + Send + Sync + 'static,
) -> PyResult<()> {
    install(py)?;
    unregister(input);
    lock(&HANDLERS).push((input, Arc::new(handler)));
    Ok(())
}

pub fn unregister(input: Input) {
    let old = {
        let mut handlers = lock(&HANDLERS);
        let index = handlers.iter().position(|(other, _)| *other == input);
        index.map(|index| handlers.remove(index))
    };
    // It is dropped after the lock, because this can run Python code.
    drop(old);
}

/// No callback runs anymore after this.
pub fn stop() {
    STOPPED.store(true, Ordering::SeqCst);
    // The callbacks are dropped after the lock, because this can run Python code.
    let handlers = std::mem::take(&mut *lock(&HANDLERS));
    drop(handlers);
    lock(&PENDING).clear();
}

/// Ends the program like `sys.exit(0)`, as soon as Python code runs again.
pub fn quit() {
    if PREVIOUS.get().is_some() {
        QUITTING.store(true, Ordering::SeqCst);
        interrupt();
    }
}

fn post(input: Input) {
    if lock(&HANDLERS)
        .iter()
        .any(|(expected, _)| *expected == input)
    {
        lock(&PENDING).push_back(input);
        interrupt();
    }
}

fn interrupt() {
    if !SIGNALED.swap(true, Ordering::SeqCst) {
        signals::interrupt_main_thread();
    }
}

#[pyfunction]
fn on_signal(py: Python<'_>, signal: Py<PyAny>, frame: Py<PyAny>) -> PyResult<()> {
    if !SIGNALED.swap(false, Ordering::SeqCst) {
        // It really is Ctrl+C.
        return match PREVIOUS.get() {
            Some(previous) if previous.bind(py).is_callable() => {
                previous.call1(py, (signal, frame)).map(drop)
            }
            // The default is that it ends the program, but it can also be ignored.
            Some(previous) if previous.bind(py).eq(libc::SIG_DFL)? => {
                Err(PyKeyboardInterrupt::new_err(()))
            }
            _ => Ok(()),
        };
    }
    if STOPPED.load(Ordering::SeqCst) {
        return Ok(());
    }
    if QUITTING.swap(false, Ordering::SeqCst) {
        return Err(PySystemExit::new_err(0));
    }
    dispatch(py)
}

fn dispatch(py: Python<'_>) -> PyResult<()> {
    struct Dispatching;

    impl Drop for Dispatching {
        fn drop(&mut self) {
            DISPATCHING.store(false, Ordering::SeqCst);
        }
    }

    if DISPATCHING.swap(true, Ordering::SeqCst) {
        // The callback that is running continues with the next input.
        return Ok(());
    }
    let _dispatching = Dispatching;
    loop {
        let Some(input) = lock(&PENDING).pop_front() else {
            return Ok(());
        };
        let handler = lock(&HANDLERS)
            .iter()
            .find(|(expected, _)| *expected == input)
            .map(|(_, handler)| Arc::clone(handler));
        if let Some(handler) = handler {
            handler(py)?;
        }
    }
}

#[cfg(unix)]
#[expect(unsafe_code, reason = "the standard library has no signals")]
mod signals {
    use std::sync::OnceLock;

    static MAIN_THREAD: OnceLock<usize> = OnceLock::new();

    pub fn remember_main_thread() {
        // SAFETY: This has no requirements.
        let thread = unsafe { libc::pthread_self() };
        let _ = MAIN_THREAD.set(thread as usize);
    }

    pub fn interrupt_main_thread() {
        if let Some(&thread) = MAIN_THREAD.get() {
            // SAFETY: The main thread exists as long as the process.
            unsafe { libc::pthread_kill(thread as libc::pthread_t, libc::SIGINT) };
        }
    }
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "the standard library has no signals")]
mod signals {
    /// Signals always reach the main thread on Windows.
    pub fn remember_main_thread() {}

    pub fn interrupt_main_thread() {
        // SAFETY: Python has a handler for this signal, which can run on any thread.
        unsafe { libc::raise(libc::SIGINT) };
    }
}
