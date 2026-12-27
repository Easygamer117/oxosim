use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;

use super::args::sleep;
use crate::{note, simulator};

/// Shortened versions, the songs on the board may differ.
const SONGS: [(&str, &str); 12] = [
    ("BIRTHDAY", "c:2 c d:3 c:3 f:3 e:6 c:2 c d:3 c:3 g:3 f:6"),
    ("BOOGYWOODY", "C:2 E:2 G:2 A:2 A#:2 A:2 G:2 E:2"),
    ("DADADADUM", "r:2 g g g d#:8 r:2 f f f d:8"),
    ("ENTERTAINER", "d d# e c2:2 e c2:2 e c2:6"),
    ("JUMP_DOWN", "g f e d c"),
    ("JUMP_UP", "c d e f g"),
    ("POWER_DOWN", "g:2 d#:2 c:2 G:4"),
    ("POWER_UP", "G:2 c:2 e:2 g:4"),
    ("PRELUDE", "c e g c2 e2 g c2 e2"),
    ("PUNCHLINE", "c G F# G G#:3 G r H c"),
    ("RINGTONE", "c d e:2 g d e f:2 a e f g:2 h c2:4"),
    ("WEDDING", "c:4 f:3 f f:8 c:4 g:3 e f:8"),
];

/// Plays tones. The simulator shows them instead of making a sound.
#[pymodule(submodule)]
pub mod music {
    use super::*;

    #[pymodule_export]
    use super::{beep, playSong, playTone};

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

/// Plays a frequency in hertz or a note, and waits `duration` milliseconds.
#[pyfunction]
fn playTone(py: Python<'_>, frequency: Tone, duration: f64) -> PyResult<()> {
    let (frequency, duration) = match frequency {
        Tone::Frequency(frequency) => (frequency, duration),
        Tone::Note(text) => {
            let unknown = || PyValueError::new_err(format!("unknown note {text:?}"));
            let (note, factor) = match text.trim().split_once(':') {
                Some((note, factor)) => (note, factor.trim().parse().map_err(|_| unknown())?),
                None => (text.trim(), 1),
            };
            let frequency = note::frequency(note).ok_or_else(unknown)?;
            (frequency, duration * f64::from(factor))
        }
    };
    let device = simulator::device(py)?;
    device.set_tone((frequency > 0.0).then_some(frequency));
    let result = sleep(py, duration / 1000.0);
    device.set_tone(None);
    result
}

/// Plays frequencies or notes, `duration` is the length of one in milliseconds.
#[pyfunction]
#[pyo3(signature = (song, duration = 150.0))]
fn playSong(py: Python<'_>, song: &Bound<'_, PyAny>, duration: f64) -> PyResult<()> {
    for tone in song.try_iter()? {
        playTone(py, tone?.extract()?, duration)?;
    }
    Ok(())
}

#[pyfunction]
#[pyo3(signature = (n, frequency = 1000.0))]
fn beep(py: Python<'_>, n: i32, frequency: f64) -> PyResult<()> {
    for _ in 0..n {
        playTone(py, Tone::Frequency(frequency), 100.0)?;
        sleep(py, 0.1)?;
    }
    Ok(())
}
