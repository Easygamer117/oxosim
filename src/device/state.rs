use std::sync::{Mutex, MutexGuard};

use super::{Button, Frame};
use crate::sync::lock;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tilt {
    /// Positive when tilted to the right.
    pub roll: f64,
    /// Positive when tilted away from the user.
    pub pitch: f64,
}

/// Something that programs can react to with a callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Pressed(Button),
    Tapped,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub frame: Frame,
    pub pressed: [bool; Button::COUNT],
    /// How often each button was pressed so far.
    pub presses: [u64; Button::COUNT],
    pub taps: u64,
    pub tilt: Tilt,
    /// Frequency in hertz, if the buzzer is on.
    pub tone: Option<f64>,
}

type Listener = fn(Input);

pub struct Device {
    state: Mutex<Snapshot>,
    listener: Mutex<Option<Listener>>,
}

impl Device {
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(Snapshot {
                frame: Frame::black(),
                pressed: [false; Button::COUNT],
                presses: [0; Button::COUNT],
                taps: 0,
                tilt: Tilt {
                    roll: 0.0,
                    pitch: 0.0,
                },
                tone: None,
            }),
            listener: Mutex::new(None),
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
        let mut state = self.state();
        if !std::mem::replace(&mut state.pressed[button.index()], true) {
            state.presses[button.index()] += 1;
            drop(state);
            self.emit(Input::Pressed(button));
        }
    }

    pub fn release(&self, button: Button) {
        self.state().pressed[button.index()] = false;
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
        self.state().frame = frame;
    }

    pub fn set_tone(&self, frequency: Option<f64>) {
        self.state().tone = frequency;
    }

    pub fn set_listener(&self, listener: Listener) {
        *lock(&self.listener) = Some(listener);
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

        device.release(Button::R2);
        device.press(Button::R2);
        device.press(Button::R2);
        device.release(Button::R2);
        device.press(Button::R2);
        device.tap();

        assert_eq!(device.snapshot().presses, [0, 0, 0, 0, 2, 0]);
        assert_eq!(device.snapshot().taps, 1);
        let pressed = Input::Pressed(Button::R2);
        assert_eq!(*lock(&INPUTS), [pressed, pressed, Input::Tapped]);
    }
}
