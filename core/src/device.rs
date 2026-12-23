use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{Button, Frame};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tilt {
    /// Positive when tilted to the right.
    pub roll: f64,
    /// Positive when tilted away from the user.
    pub pitch: f64,
}

/// Something the person holding the board did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    Pressed(Button),
    Released(Button),
    Tapped,
    Tilted(Tilt),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub frame: Frame,
    pub pressed: [bool; Button::COUNT],
    pub tilt: Tilt,
    /// Frequency in hertz, if the buzzer is on.
    pub tone: Option<f64>,
}

type Listener = Box<dyn Fn(Input) + Send>;

#[derive(Default)]
pub struct Device {
    state: Mutex<Snapshot>,
    listener: Mutex<Option<Listener>>,
}

impl Device {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> Snapshot {
        self.state().clone()
    }

    fn state(&self) -> MutexGuard<'_, Snapshot> {
        // The state stays valid even if a thread panics while holding the lock.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Used by the person holding the board.
impl Device {
    pub fn press(&self, button: Button) {
        self.set_pressed(button, true);
    }

    pub fn release(&self, button: Button) {
        self.set_pressed(button, false);
    }

    fn set_pressed(&self, button: Button, pressed: bool) {
        let before = std::mem::replace(&mut self.state().pressed[button.index()], pressed);
        if before != pressed {
            self.emit(if pressed {
                Input::Pressed(button)
            } else {
                Input::Released(button)
            });
        }
    }

    pub fn set_tilt(&self, tilt: Tilt) {
        let before = std::mem::replace(&mut self.state().tilt, tilt);
        if before != tilt {
            self.emit(Input::Tilted(tilt));
        }
    }

    pub fn tap(&self) {
        self.emit(Input::Tapped);
    }

    fn emit(&self, input: Input) {
        let listener = self.listener.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(listen) = listener.as_ref() {
            listen(input);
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

    pub fn set_listener(&self, listener: impl Fn(Input) + Send + 'static) {
        *self.listener.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(listener));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn only_changes_are_reported() {
        let device = Device::new();
        let (sender, inputs) = mpsc::channel();
        device.set_listener(move |input| sender.send(input).unwrap());
        let tilt = Tilt {
            roll: 5.0,
            pitch: 0.0,
        };

        device.release(Button::R2);
        device.press(Button::R2);
        device.press(Button::R2);
        device.release(Button::R2);
        device.set_tilt(tilt);
        device.set_tilt(tilt);
        device.tap();
        device.tap();

        let expected = [
            Input::Pressed(Button::R2),
            Input::Released(Button::R2),
            Input::Tilted(tilt),
            Input::Tapped,
            Input::Tapped,
        ];
        assert_eq!(inputs.try_iter().collect::<Vec<_>>(), expected);
    }
}
