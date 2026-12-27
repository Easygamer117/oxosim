use std::time::{Duration, Instant};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::device::{Button, Device, Tilt};

const TILT_STEP: f64 = 10.0;
const MAX_TILT: f64 = 90.0;

/// How long a button stays down if the terminal can't report key releases.
/// Holding the key repeats it, which keeps the button down.
const HOLD_TIME: Duration = Duration::from_millis(150);

/// Keys that arrive faster than this are repeated because the key is held. macOS
/// repeats them every 90 ms by default, and nobody types much faster than that.
const REPEAT_TIME: Duration = Duration::from_millis(110);

/// The key for each button, arranged on the keyboard as on the board.
pub const fn key_for(button: Button) -> char {
    match button {
        Button::L1 => 'q',
        Button::L2 => 'a',
        Button::L3 => 's',
        Button::R1 => 'o',
        Button::R2 => 'l',
        Button::R3 => 'k',
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    Continue,
    Quit,
}

pub struct Controls<'a> {
    device: &'a Device,
    reports_release: bool,
    /// When the key of each button that is down arrived last, without releases
    last_key: [Option<Instant>; Button::COUNT],
}

impl<'a> Controls<'a> {
    pub fn new(device: &'a Device, reports_release: bool) -> Self {
        Self {
            device,
            reports_release,
            last_key: [None; Button::COUNT],
        }
    }

    pub fn handle(&mut self, key: KeyEvent, now: Instant) -> Reaction {
        let down = key.kind != KeyEventKind::Release;
        if let KeyCode::Char(c) = key.code
            && !key.modifiers.contains(KeyModifiers::CONTROL)
            && let Some(button) = button_for(c)
        {
            self.set_button(button, down, now);
            return Reaction::Continue;
        }
        if !down {
            return Reaction::Continue;
        }
        match key.code {
            KeyCode::Esc => return Reaction::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Reaction::Quit;
            }
            KeyCode::Left => self.tilt(-TILT_STEP, 0.0),
            KeyCode::Right => self.tilt(TILT_STEP, 0.0),
            KeyCode::Up => self.tilt(0.0, -TILT_STEP),
            KeyCode::Down => self.tilt(0.0, TILT_STEP),
            KeyCode::Char('0') => self.device.set_tilt(Tilt::default()),
            KeyCode::Char(' ') if key.kind == KeyEventKind::Press => self.device.tap(),
            _ => {}
        }
        Reaction::Continue
    }

    pub fn update(&mut self, now: Instant) {
        for button in Button::ALL {
            let last_key = &mut self.last_key[button.index()];
            if last_key.take_if(|time| now - *time >= HOLD_TIME).is_some() {
                self.device.release(button);
            }
        }
    }

    fn set_button(&mut self, button: Button, down: bool, now: Instant) {
        if !down {
            self.device.release(button);
            return;
        }
        if !self.reports_release {
            let last_key = self.last_key[button.index()].replace(now);
            if last_key.is_some_and(|time| now - time > REPEAT_TIME) {
                self.device.release(button);
            }
        }
        self.device.press(button);
    }

    fn tilt(&self, roll: f64, pitch: f64) {
        let tilt = self.device.snapshot().tilt;
        self.device.set_tilt(Tilt {
            roll: (tilt.roll + roll).clamp(-MAX_TILT, MAX_TILT),
            pitch: (tilt.pitch + pitch).clamp(-MAX_TILT, MAX_TILT),
        });
    }
}

fn button_for(key: char) -> Option<Button> {
    let key = key.to_ascii_lowercase();
    Button::ALL
        .into_iter()
        .find(|button| key_for(*button) == key)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::*;

    fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
        KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind)
    }

    #[test]
    fn button_follows_the_key_if_releases_are_reported() {
        let device = Device::new();
        let mut controls = Controls::new(&device, true);
        let now = Instant::now();
        controls.handle(key(KeyCode::Char('L'), KeyEventKind::Press), now);
        controls.update(now + HOLD_TIME * 10);
        assert!(device.snapshot().pressed[Button::R2.index()]);
        controls.handle(key(KeyCode::Char('l'), KeyEventKind::Release), now);
        assert!(!device.snapshot().pressed[Button::R2.index()]);
    }

    #[test]
    fn button_is_released_after_a_while_otherwise() {
        let device = Device::new();
        let mut controls = Controls::new(&device, false);
        let start = Instant::now();
        let press = key(KeyCode::Char('q'), KeyEventKind::Press);
        controls.handle(press, start);
        controls.handle(press, start + HOLD_TIME / 2);
        controls.update(start + HOLD_TIME);
        assert!(device.snapshot().pressed[Button::L1.index()]);
        controls.update(start + HOLD_TIME * 2);
        assert!(!device.snapshot().pressed[Button::L1.index()]);
    }

    #[test]
    fn typing_fast_is_not_holding() {
        let presses = |interval| {
            let device = Device::new();
            let mut controls = Controls::new(&device, false);
            let pressed = device.watch(Button::L1);
            let start = Instant::now();
            let times = (0..10).map(|i| start + Duration::from_millis(interval) * i);
            let is_new = |now: &Instant| {
                controls.update(*now);
                controls.handle(key(KeyCode::Char('q'), KeyEventKind::Press), *now);
                pressed.swap(false, Ordering::SeqCst)
            };
            times.filter(is_new).count()
        };
        assert_eq!(presses(120), 10);
        assert_eq!(presses(200), 10);
        // Held keys on macOS and Linux
        assert_eq!(presses(90), 1);
        assert_eq!(presses(30), 1);
    }

    #[test]
    fn arrows_tilt_up_to_a_limit() {
        let device = Device::new();
        let mut controls = Controls::new(&device, true);
        for _ in 0..20 {
            controls.handle(key(KeyCode::Right, KeyEventKind::Repeat), Instant::now());
        }
        controls.handle(key(KeyCode::Down, KeyEventKind::Press), Instant::now());
        assert_eq!(
            device.snapshot().tilt,
            Tilt {
                roll: 90.0,
                pitch: 10.0
            }
        );
        controls.handle(key(KeyCode::Char('0'), KeyEventKind::Press), Instant::now());
        assert_eq!(device.snapshot().tilt, Tilt::default());
    }

    #[test]
    fn escape_and_ctrl_c_quit() {
        let device = Device::new();
        let mut controls = Controls::new(&device, true);
        let now = Instant::now();
        let escape = key(KeyCode::Esc, KeyEventKind::Press);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(controls.handle(escape, now), Reaction::Quit);
        assert_eq!(controls.handle(ctrl_c, now), Reaction::Quit);
    }
}
