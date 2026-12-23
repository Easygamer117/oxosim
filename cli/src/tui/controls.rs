use std::sync::Arc;
use std::time::{Duration, Instant};

use oxosim_core::{Button, Device, Tilt};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const TILT_STEP: f64 = 10.0;
const MAX_TILT: f64 = 90.0;

/// How long a button stays down if the terminal can't report key releases.
/// Holding the key repeats it, which keeps the button down.
const HOLD_TIME: Duration = Duration::from_millis(150);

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

pub struct Controls {
    device: Arc<Device>,
    reports_release: bool,
    release_at: [Option<Instant>; Button::COUNT],
}

impl Controls {
    pub fn new(device: Arc<Device>, reports_release: bool) -> Self {
        Self {
            device,
            reports_release,
            release_at: [None; Button::COUNT],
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
            KeyCode::Up => self.tilt(0.0, TILT_STEP),
            KeyCode::Down => self.tilt(0.0, -TILT_STEP),
            KeyCode::Char('0') => self.device.set_tilt(Tilt::default()),
            KeyCode::Char(' ') if key.kind == KeyEventKind::Press => self.device.tap(),
            _ => {}
        }
        Reaction::Continue
    }

    pub fn update(&mut self, now: Instant) {
        for button in Button::ALL {
            let release_at = &mut self.release_at[button.index()];
            if release_at.take_if(|time| *time <= now).is_some() {
                self.device.release(button);
            }
        }
    }

    fn set_button(&mut self, button: Button, down: bool, now: Instant) {
        if down {
            self.device.press(button);
            if !self.reports_release {
                self.release_at[button.index()] = Some(now + HOLD_TIME);
            }
        } else {
            self.device.release(button);
        }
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
    use super::*;

    fn controls(reports_release: bool) -> (Arc<Device>, Controls) {
        let device = Arc::new(Device::new());
        (Arc::clone(&device), Controls::new(device, reports_release))
    }

    fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
        KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind)
    }

    #[test]
    fn button_follows_the_key_if_releases_are_reported() {
        let (device, mut controls) = controls(true);
        let now = Instant::now();
        controls.handle(key(KeyCode::Char('L'), KeyEventKind::Press), now);
        controls.update(now + HOLD_TIME * 10);
        assert!(device.snapshot().pressed[Button::R2.index()]);
        controls.handle(key(KeyCode::Char('l'), KeyEventKind::Release), now);
        assert!(!device.snapshot().pressed[Button::R2.index()]);
    }

    #[test]
    fn button_is_released_after_a_while_otherwise() {
        let (device, mut controls) = controls(false);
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
    fn arrows_tilt_up_to_a_limit() {
        let (device, mut controls) = controls(true);
        for _ in 0..20 {
            controls.handle(key(KeyCode::Right, KeyEventKind::Repeat), Instant::now());
        }
        controls.handle(key(KeyCode::Down, KeyEventKind::Press), Instant::now());
        assert_eq!(
            device.snapshot().tilt,
            Tilt {
                roll: 90.0,
                pitch: -10.0
            }
        );
        controls.handle(key(KeyCode::Char('0'), KeyEventKind::Press), Instant::now());
        assert_eq!(device.snapshot().tilt, Tilt::default());
    }

    #[test]
    fn escape_and_ctrl_c_quit() {
        let (_, mut controls) = controls(true);
        let now = Instant::now();
        let escape = key(KeyCode::Esc, KeyEventKind::Press);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(controls.handle(escape, now), Reaction::Quit);
        assert_eq!(controls.handle(ctrl_c, now), Reaction::Quit);
    }
}
