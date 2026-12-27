use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::args::sleep;
use crate::{note, simulator};

/// Most of them are also in MicroPython for the micro:bit, which has the MIT license,
/// Copyright (c) 2015 Damien P. George and Nicholas H. Tollervey.
const SONGS: [(&str, &str); 12] = [
    (
        "BIRTHDAY",
        "c:3 c d:4 c:4 f:4 e:8 c:3 c d:4 c:4 g:4 f:8 c:3 c:1 c2:4 a:4 f:4 e:4 d:4 a#:3 \
         a#:1 a:4 f:4 g:4 f:8",
    ),
    (
        "BOOGYWOODY",
        "c e g a a# a g e c e g a a# a g e f a c2 d2 d2# d2 c2 a c e g a a# a g e g h d2 \
         e2 f2 e2 d2 h c e g a a# a g e c:2",
    ),
    ("DADADADUM", "r:2 g g g d#:8 r:2 f f f d:8"),
    (
        "ENTERTAINER",
        "d d# e c2:2 e c2:3 e c2:3 c2 d2 d2# e2 c2 d2 e2:2 h d2:2 c2:4",
    ),
    ("JUMP_DOWN", "g2 f2 e2 d2 c2"),
    ("JUMP_UP", "c2 d2 e2 f2 g2"),
    ("POWER_DOWN", "g2 d# c g:2 h c2:3"),
    ("POWER_UP", "g c2 e g:2 e g:3"),
    (
        "PRELUDE",
        "c e g c2 e2 g c2 e2 c e g c2 e2 g c2 e2 c d g d2 f2 g d2 f2 c d g d2 f2 g d2 f2 \
         H d g d2 f g d2 f2 H d g d2 f2 g d2 f2 c e g c2 e2 g c2 e2 c e g c2 e2 g c2 e2",
    ),
    ("PUNCHLINE", "c2:3 g f# g g#:3 g r h:2 c2"),
    ("RINGTONE", "c d e:2 g d e f:2 a e f g:2 h c2:4"),
    (
        "WEDDING",
        "c:4 f:3 f f:8 c:4 g:3 e f:8 c:4 f:3 a c2:4 a:3 f f:4 e:3 f g:8",
    ),
];

/// Whether the loudspeaker was turned off, which can't be undone.
static SILENT: AtomicBool = AtomicBool::new(false);

/// Plays tones and melodies.
///
/// Simulates the module `music` 1.00 of TigerJython4Kids, but shows the tones instead of
/// playing them.
#[pymodule(submodule)]
pub mod music {
    use super::*;

    #[pymodule_export]
    use super::{beep, playSong, playTone, switchOff};

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        for (name, notes) in SONGS {
            let notes: Vec<_> = notes.split(' ').collect();
            module.add(name, PyTuple::new(module.py(), notes)?)?;
        }
        Ok(())
    }
}

#[derive(FromPyObject)]
enum Tone {
    Note(String),
    Frequency(f64),
}

/// Plays a single tone.
#[pyfunction]
fn playTone(py: Python<'_>, freq: Tone, duration: f64) -> PyResult<()> {
    let (frequency, duration) = match freq {
        Tone::Frequency(frequency) => (frequency, duration),
        Tone::Note(text) => {
            let unknown = || PyValueError::new_err(format!("unknown note {text:?}"));
            let (note, factor) = match text.split_once(':') {
                Some((note, factor)) => (note, factor.trim().parse().map_err(|_| unknown())?),
                None => (text.as_str(), 1),
            };
            let frequency = note::frequency(note).ok_or_else(unknown)?;
            (frequency, duration * f64::from(factor))
        }
    };
    let device = simulator::device(py)?;
    let audible = frequency > 0.0 && !SILENT.load(Ordering::SeqCst);
    device.set_tone(audible.then_some(frequency));
    let result = sleep(py, duration / 1000.0);
    device.set_tone(None);
    result
}

/// Plays several tones one after another.
#[pyfunction]
#[pyo3(signature = (song, duration = 150.0))]
fn playSong(py: Python<'_>, song: &Bound<'_, PyAny>, duration: f64) -> PyResult<()> {
    for tone in song.try_iter()? {
        playTone(py, tone?.extract()?, duration)?;
    }
    Ok(())
}

/// Beeps one or several times.
#[pyfunction]
#[pyo3(signature = (n, freq = 1000.0))]
fn beep(py: Python<'_>, n: i32, freq: f64) -> PyResult<()> {
    for _ in 0..n {
        playTone(py, Tone::Frequency(freq), 100.0)?;
        sleep(py, 0.1)?;
    }
    Ok(())
}

/// Turns the loudspeaker off.
#[pyfunction]
fn switchOff() {
    SILENT.store(true, Ordering::SeqCst);
}
