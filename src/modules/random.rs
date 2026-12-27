use std::sync::Mutex;

use pyo3::prelude::*;

use crate::sync::lock;

/// Returns random values. All are used before one repeats.
pub struct Bag<T: 'static> {
    values: fn() -> Vec<T>,
    left: Mutex<Vec<T>>,
}

impl<T> Bag<T> {
    pub const fn new(values: fn() -> Vec<T>) -> Self {
        Self {
            values,
            left: Mutex::new(Vec::new()),
        }
    }

    /// Uses the generator of Python, so that `random.seed` has an effect.
    pub fn take(&self, py: Python<'_>) -> PyResult<T> {
        let random: f64 = py.import("random")?.call_method0("random")?.extract()?;
        let mut left = lock(&self.left);
        if left.is_empty() {
            *left = (self.values)();
        }
        let index = (random * left.len() as f64) as usize;
        Ok(left.swap_remove(index))
    }
}
