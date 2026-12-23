//! The simulated hardware: LEDs, buttons, accelerometer and buzzer.

mod button;
mod device;
mod frame;

pub use button::Button;
pub use device::{Device, Input, Snapshot, Tilt};
pub use frame::{Frame, Rgb};
