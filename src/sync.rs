use std::sync::{Mutex, MutexGuard, PoisonError};

/// Everything that is locked stays valid, even if a thread panics meanwhile.
///
/// Python code must not run before the guard is dropped: It could be a callback
/// that needs the same lock.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
