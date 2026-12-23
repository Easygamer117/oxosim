use oxosim_core::{Button, Frame, Rgb, Snapshot, Tilt};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

use super::controls::key_for;

const LEDS: u16 = Frame::SIZE as u16;
/// Terminal cells are about twice as high as wide.
const LED_WIDTH: u16 = 2;
const UNLIT: Color = Color::Rgb(28, 28, 32);
const BUTTON_ROWS: [[Button; 2]; 3] = [
    [Button::L1, Button::R1],
    [Button::L2, Button::R2],
    [Button::L3, Button::R3],
];

/// The LEDs with an empty line above and below, and the keys.
pub struct View {
    pub device: Snapshot,
    /// The keys are of no use anymore once the program has ended.
    pub show_keys: bool,
}

impl View {
    pub const LEDS_HEIGHT: u16 = LEDS + 2;
    pub const HEIGHT: u16 = Self::LEDS_HEIGHT + BUTTON_ROWS.len() as u16 + 2;
}

impl Widget for &View {
    fn render(self, area: Rect, buf: &mut Buffer) {
        render_leds(&self.device.frame, area, buf);
        if self.show_keys {
            let rows = area.rows().skip(View::LEDS_HEIGHT.into());
            for (line, row) in self.keys().into_iter().zip(rows) {
                line.render(row, buf);
            }
        }
    }
}

impl View {
    fn keys(&self) -> Vec<Line<'static>> {
        let buttons = BUTTON_ROWS.map(|row| {
            let spans = row.map(|button| [self.button(button), "    ".into()]);
            Line::from_iter([" ".into()].into_iter().chain(spans.into_iter().flatten()))
        });
        let others = [
            ("←↑↓→", "tilt"),
            ("0", "level"),
            ("space", "tap"),
            ("esc", "quit"),
        ]
        .map(|(key, action)| [format!(" {key} ").bold(), action.into(), " ".into()]);

        let mut lines = Vec::from(buttons);
        lines.push(Line::from_iter(others.into_iter().flatten()));
        lines.push(self.sensors());
        lines
    }

    fn button(&self, button: Button) -> Span<'static> {
        let label = format!("{} {}", key_for(button), button.name());
        if self.device.pressed[button.index()] {
            label.black().on_yellow()
        } else {
            label.into()
        }
    }

    fn sensors(&self) -> Line<'static> {
        let mut spans = Vec::new();
        let tilt = self.device.tilt;
        if tilt != Tilt::default() {
            spans.push(format!(" ↔{:+.0}° ↕{:+.0}°", tilt.roll, tilt.pitch).dark_gray());
        }
        if let Some(tone) = self.device.tone {
            spans.push(format!(" ♪{tone:.0}").yellow());
        }
        Line::from(spans)
    }
}

fn render_leds(frame: &Frame, area: Rect, buf: &mut Buffer) {
    for y in 0..LEDS {
        for x in 0..LEDS {
            let led = Rect {
                x: area.x + 1 + x * LED_WIDTH,
                y: area.y + 1 + y,
                width: LED_WIDTH,
                height: 1,
            };
            let color = led_color(frame.get(x.into(), y.into()));
            buf.set_style(led.intersection(area), Style::new().bg(color));
        }
    }
}

/// The brightness of an LED is proportional to its value, but screens expect
/// gamma-encoded values. Without the conversion, dim LEDs would look black.
fn led_color(Rgb(r, g, b): Rgb) -> Color {
    if (r, g, b) == (0, 0, 0) {
        return UNLIT;
    }
    let encode = |value: u8| ((f64::from(value) / 255.0).powf(1.0 / 2.2) * 255.0).round() as u8;
    Color::Rgb(encode(r), encode(g), encode(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(width: u16, height: u16, view: &View) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        view.render(area, &mut buf);
        buf
    }

    fn view() -> View {
        let mut pixels = [0; Frame::BYTES];
        pixels[0] = 255;
        let mut device = Snapshot {
            frame: Frame::from_bytes(&pixels).unwrap(),
            tone: Some(440.0),
            tilt: Tilt {
                roll: 10.0,
                pitch: 0.0,
            },
            ..Snapshot::default()
        };
        device.pressed[Button::R3.index()] = true;
        View {
            device,
            show_keys: true,
        }
    }

    fn text(buf: &Buffer) -> String {
        buf.content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn shows_leds_and_a_key_for_everything() {
        let buf = render(80, View::HEIGHT, &view());
        let red = Color::Rgb(255, 0, 0);
        assert_eq!([buf[(1, 1)].bg, buf[(2, 1)].bg], [red, red]);
        assert_eq!([buf[(3, 1)].bg, buf[(1, 2)].bg], [UNLIT, UNLIT]);
        assert_eq!(buf[(16, 8)].bg, UNLIT);
        assert_eq!([buf[(17, 8)].bg, buf[(16, 9)].bg], [Color::Reset; 2]);

        let text = text(&buf);
        for expected in [
            "q L1",
            "a L2",
            "s L3",
            "o R1",
            "l R2",
            "k R3",
            "tilt",
            "level",
            "tap",
            "quit",
            "↔+10° ↕+0°",
            "♪440",
        ] {
            assert!(text.contains(expected), "{expected} is missing");
        }
    }

    #[test]
    fn only_leds_remain_without_keys() {
        let view = View {
            show_keys: false,
            ..view()
        };
        assert_eq!(text(&render(80, View::HEIGHT, &view)).trim(), "");
    }

    #[test]
    fn survives_any_size() {
        for width in 0..60 {
            for height in 0..30 {
                render(width, height, &view());
            }
        }
    }

    #[test]
    fn dim_leds_stay_visible() {
        assert_eq!(led_color(Rgb(0, 0, 0)), UNLIT);
        assert_eq!(led_color(Rgb(255, 255, 255)), Color::Rgb(255, 255, 255));
        assert!(matches!(led_color(Rgb(5, 0, 0)), Color::Rgb(30.., 0, 0)));
    }
}
