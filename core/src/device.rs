use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::{Button, Frame};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tilt {
    /// Positive when tilted to the right.
    pub roll: f64,
    /// Positive when tilted away from the user.
    pub pitch: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Pressed(Button),
    Tapped,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub frame: Frame,
    pub pressed: [bool; Button::COUNT],
    pub tilt: Tilt,
    /// Frequency in hertz, if the buzzer is on.
    pub tone: Option<f64>,
}

type Waker = Box<dyn Fn() + Send + Sync>;

#[derive(Default)]
pub struct Device {
    state: Mutex<State>,
    event_arrived: Condvar,
    waker: Mutex<Option<Waker>>,
}

#[derive(Default)]
struct State {
    visible: Snapshot,
    presses: [u64; Button::COUNT],
    taps: u64,
    pending: VecDeque<Event>,
    events: u64,
}

impl Device {
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // The state stays valid even if a thread panics while holding the lock.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Used by the person holding the board.
impl Device {
    pub fn snapshot(&self) -> Snapshot {
        self.state().visible.clone()
    }

    pub fn press(&self, button: Button) {
        let mut state = self.state();
        if !state.visible.pressed[button.index()] {
            state.visible.pressed[button.index()] = true;
            state.presses[button.index()] += 1;
            self.emit(state, Event::Pressed(button));
        }
    }

    pub fn release(&self, button: Button) {
        self.state().visible.pressed[button.index()] = false;
    }

    pub fn set_tilt(&self, tilt: Tilt) {
        self.state().visible.tilt = tilt;
    }

    pub fn tap(&self) {
        let mut state = self.state();
        state.taps += 1;
        self.emit(state, Event::Tapped);
    }

    fn emit(&self, mut state: MutexGuard<'_, State>, event: Event) {
        state.pending.push_back(event);
        state.events += 1;
        drop(state);
        self.event_arrived.notify_all();
        let waker = self.waker.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(wake) = waker.as_ref() {
            wake();
        }
    }
}

/// Used by the program running on the board.
impl Device {
    pub fn show(&self, frame: Frame) {
        self.state().visible.frame = frame;
    }

    pub fn set_tone(&self, frequency: Option<f64>) {
        self.state().visible.tone = frequency;
    }

    pub fn is_pressed(&self, button: Button) -> bool {
        self.state().visible.pressed[button.index()]
    }

    pub fn press_count(&self, button: Button) -> u64 {
        self.state().presses[button.index()]
    }

    pub fn tap_count(&self) -> u64 {
        self.state().taps
    }

    pub fn tilt(&self) -> Tilt {
        self.state().visible.tilt
    }

    pub fn set_waker(&self, waker: impl Fn() + Send + Sync + 'static) {
        *self.waker.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(waker));
    }

    pub fn next_event(&self) -> Option<Event> {
        self.state().pending.pop_front()
    }

    pub fn event_count(&self) -> u64 {
        self.state().events
    }

    /// Blocks until `deadline`, or until there are more than `seen` events.
    pub fn wait(&self, seen: u64, deadline: Instant) {
        let timeout = deadline.saturating_duration_since(Instant::now());
        let _ = self
            .event_arrived
            .wait_timeout_while(self.state(), timeout, |state| state.events == seen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn holding_a_button_counts_as_one_press() {
        let device = Device::new();
        device.press(Button::R2);
        device.press(Button::R2);
        assert!(device.is_pressed(Button::R2));
        assert_eq!(device.press_count(Button::R2), 1);

        device.release(Button::R2);
        device.press(Button::R2);
        assert_eq!(device.press_count(Button::R2), 2);
        assert_eq!(device.press_count(Button::L1), 0);
    }

    #[test]
    fn events_wake_the_program_in_order() {
        let device = Device::new();
        let wakes = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&wakes);
        device.set_waker(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });

        device.press(Button::L1);
        device.tap();
        assert_eq!(wakes.load(Ordering::Relaxed), 2);
        assert_eq!(device.next_event(), Some(Event::Pressed(Button::L1)));
        assert_eq!(device.next_event(), Some(Event::Tapped));
        assert_eq!(device.next_event(), None);
    }

    #[test]
    fn wait_returns_early_for_unseen_events() {
        let device = Device::new();
        let seen = device.event_count();
        device.tap();
        let start = Instant::now();
        device.wait(seen, start + Duration::from_secs(30));
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
