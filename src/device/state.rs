use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::{Button, Frame};
use crate::sync::lock;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tilt {
    /// Positive when tilted to the right.
    pub roll: f64,
    /// Positive when tilted towards the user.
    pub pitch: f64,
}

/// Something that programs can react to with a callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Released(Button),
    Tapped,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub frame: Frame,
    pub pressed: [bool; Button::COUNT],
    pub taps: u64,
    pub tilt: Tilt,
    /// Frequency in hertz, if the buzzer is on.
    pub tone: Option<f64>,
}

type Listener = fn(Input);

pub struct Device {
    state: Mutex<Snapshot>,
    /// What gets set when a button is pressed
    watchers: Mutex<[Option<Arc<AtomicBool>>; Button::COUNT]>,
    listener: Mutex<Option<Listener>>,
    /// Everything that was shown since the last `take_history`, once this was called
    history: Mutex<Option<Vec<Frame>>>,
}

impl Device {
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(Snapshot {
                frame: Frame::black(),
                pressed: [false; Button::COUNT],
                taps: 0,
                tilt: Tilt {
                    roll: 0.0,
                    pitch: 0.0,
                },
                tone: None,
            }),
            watchers: Mutex::new([const { None }; Button::COUNT]),
            listener: Mutex::new(None),
            history: Mutex::new(None),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.state().clone()
    }

    fn state(&self) -> MutexGuard<'_, Snapshot> {
        lock(&self.state)
    }
}

/// Used by the person holding the board.
impl Device {
    pub fn press(&self, button: Button) {
        let was_pressed = std::mem::replace(&mut self.state().pressed[button.index()], true);
        if !was_pressed && let Some(watcher) = &lock(&self.watchers)[button.index()] {
            watcher.store(true, Ordering::SeqCst);
        }
    }

    pub fn release(&self, button: Button) {
        let was_pressed = std::mem::take(&mut self.state().pressed[button.index()]);
        if was_pressed {
            self.emit(Input::Released(button));
        }
    }

    pub fn set_tilt(&self, tilt: Tilt) {
        self.state().tilt = tilt;
    }

    pub fn tap(&self) {
        self.state().taps += 1;
        self.emit(Input::Tapped);
    }

    fn emit(&self, input: Input) {
        let listener = *lock(&self.listener);
        if let Some(listener) = listener {
            listener(input);
        }
    }
}

/// Used by the program running on the board.
impl Device {
    pub fn show(&self, frame: Frame) {
        if let Some(history) = &mut *lock(&self.history) {
            history.push(frame.clone());
        }
        self.state().frame = frame;
    }

    pub fn set_tone(&self, frequency: Option<f64>) {
        self.state().tone = frequency;
    }

    /// Returns what is set when the button is pressed, instead of the last one.
    pub fn watch(&self, button: Button) -> Arc<AtomicBool> {
        let watcher = Arc::default();
        lock(&self.watchers)[button.index()] = Some(Arc::clone(&watcher));
        watcher
    }

    pub fn set_listener(&self, listener: Listener) {
        *lock(&self.listener) = Some(listener);
    }
}

/// Used by the tests of the modules.
impl Device {
    /// Returns what was shown since the last call. The first one starts recording.
    pub fn take_history(&self) -> Vec<Frame> {
        lock(&self.history).replace(Vec::new()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_a_button_counts_once() {
        static INPUTS: Mutex<Vec<Input>> = Mutex::new(Vec::new());
        let device = Device::new();
        device.set_listener(|input| lock(&INPUTS).push(input));

        let old_watcher = device.watch(Button::R2);
        let watcher = device.watch(Button::R2);
        let was_pressed = || watcher.swap(false, Ordering::SeqCst);

        device.release(Button::R2);
        device.press(Button::R2);
        assert!(was_pressed());
        device.press(Button::R2);
        assert!(!was_pressed());
        device.release(Button::R2);
        device.press(Button::R2);
        device.tap();

        assert!(was_pressed());
        assert!(!old_watcher.load(Ordering::SeqCst));
        assert_eq!(device.snapshot().taps, 1);
        let released = Input::Released(Button::R2);
        assert_eq!(*lock(&INPUTS), [released, Input::Tapped]);
    }
}
