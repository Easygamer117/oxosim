//! The simulated hardware: LEDs, buttons, accelerometer and buzzer.

mod button;
mod frame;
mod state;

pub use button::Button;
pub use frame::{Frame, Rgb};
pub use state::{Device, Input, Snapshot, Tilt};

/// The board that all modules use.
pub static DEVICE: Device = Device::new();
