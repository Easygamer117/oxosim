use oxosim_core::{Button, Frame, Rgb, Snapshot, Tilt};
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::{Margin, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Widget};

use super::controls::key_for;

/// An LED is 3 cells wide and 1.5 cells high, which makes it a square.
const LED_WIDTH: u16 = 3;
const LED_HALF_ROWS: u16 = 3;
const LEDS: u16 = Frame::SIZE as u16;
const BOARD_WIDTH: u16 = LEDS * LED_WIDTH + 2;
const BOARD_HEIGHT: u16 = LEDS * LED_HALF_ROWS / 2 + 2;
const MARGIN: Margin = Margin::new(2, 1);

/// The LEDs, with the keys on the right.
pub struct View {
    pub device: Snapshot,
    /// The keys are of no use anymore once the program has ended.
    pub show_keys: bool,
}

impl View {
    pub const HEIGHT: u16 = BOARD_HEIGHT + 2 * MARGIN.vertical;
}

impl Widget for &View {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.inner(MARGIN);
        let board = Rect {
            width: BOARD_WIDTH.min(area.width),
            height: BOARD_HEIGHT.min(area.height),
            ..area
        };
        self.render_board(board, buf);
        if self.show_keys {
            let keys = Rect {
                x: board.right().saturating_add(3),
                ..area
            };
            for (line, row) in self.keys().iter().zip(keys.intersection(area).rows()) {
                line.render(row, buf);
            }
        }
    }
}

impl View {
    fn render_board(&self, area: Rect, buf: &mut Buffer) {
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dark_gray());
        if let Some(tone) = self.device.tone {
            let tone = Line::from(format!(" ♪ {tone:.0} Hz ")).yellow();
            block = block.title_bottom(tone.right_aligned());
        }
        let leds = block.inner(area);
        block.render(area, buf);

        for position in leds.positions() {
            let x = (position.x - leds.x) / LED_WIDTH;
            let half_row = (position.y - leds.y) * 2;
            let color = |half_row: u16| {
                let y = half_row / LED_HALF_ROWS;
                led_color(self.device.frame.get(x.into(), y.into()))
            };
            set_halves(&mut buf[position], color(half_row), color(half_row + 1));
        }
    }

    /// As many lines as the board has, so that both start and end together.
    fn keys(&self) -> [Line<'static>; BOARD_HEIGHT as usize] {
        let button = |button: Button| {
            let line = pair(&key_for(button).to_string(), button.name());
            if self.device.pressed[button.index()] {
                line.yellow()
            } else {
                line
            }
        };
        let tilt = self.device.tilt;
        let tilt = if tilt == Tilt::default() {
            "tilt".to_owned()
        } else {
            format!("tilt {:+.0}° {:+.0}°", tilt.roll, tilt.pitch)
        };
        [
            button(Button::L1),
            button(Button::L2),
            button(Button::L3),
            Line::default(),
            Line::default(),
            button(Button::R1),
            button(Button::R2),
            button(Button::R3),
            Line::default(),
            Line::default(),
            pair("←↑↓→", &tilt),
            pair("0", "level"),
            pair("space", "tap"),
            pair("esc", "quit"),
        ]
    }
}

fn pair(key: &str, action: &str) -> Line<'static> {
    Line::from_iter([format!("{key:<7}").bold(), action.to_owned().into()])
}

fn set_halves(cell: &mut Cell, upper: Color, lower: Color) {
    if upper == lower {
        cell.set_bg(upper);
    } else if upper == Color::Reset {
        cell.set_symbol("▄").set_fg(lower);
    } else {
        cell.set_symbol("▀").set_fg(upper).set_bg(lower);
    }
}

/// The brightness of an LED is proportional to its value, but screens expect
/// gamma-encoded values. Without the conversion, dim LEDs would look black.
/// Unlit LEDs have the background color of the terminal.
fn led_color(Rgb(r, g, b): Rgb) -> Color {
    if (r, g, b) == (0, 0, 0) {
        return Color::Reset;
    }
    let encode = |value: u8| ((f64::from(value) / 255.0).powf(1.0 / 2.2) * 255.0).round() as u8;
    Color::Rgb(encode(r), encode(g), encode(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color::Rgb(255, 0, 0);

    fn render(width: u16, height: u16, view: &View) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        view.render(area, &mut buf);
        buf
    }

    fn view() -> View {
        let mut pixels = [0; Frame::BYTES];
        // The first and the last LED
        pixels[0] = 255;
        pixels[Frame::BYTES - 3] = 255;
        let device = Snapshot {
            frame: Frame::from_bytes(&pixels).unwrap(),
            tone: Some(440.0),
            tilt: Tilt {
                roll: 10.0,
                pitch: 0.0,
            },
            ..Snapshot::default()
        };
        View {
            device,
            show_keys: true,
        }
    }

    fn rows(buf: &Buffer) -> Vec<String> {
        let row = |cells: &[Cell]| cells.iter().map(Cell::symbol).collect();
        buf.content()
            .chunks(buf.area.width.into())
            .map(row)
            .collect()
    }

    #[test]
    fn keys_start_and_end_with_the_board() {
        let rows = rows(&render(60, View::HEIGHT, &view()));
        assert_eq!(rows[0].trim(), "");
        assert_eq!(rows[1].trim(), format!("╭{}╮   q      L1", "─".repeat(24)));
        assert!(
            rows[14].contains(" ♪ 440 Hz ╯   esc    quit"),
            "{}",
            rows[14]
        );
        let text = rows.concat();
        for expected in [
            "L2",
            "L3",
            "R1",
            "R2",
            "R3",
            "tilt +10° +0°",
            "level",
            "tap",
        ] {
            assert!(text.contains(expected), "{expected} is missing");
        }
    }

    #[test]
    fn leds_are_one_and_a_half_rows_high() {
        let buf = render(60, View::HEIGHT, &view());
        for x in 3..6 {
            assert_eq!(buf[(x, 2)].bg, RED);
            assert_eq!((buf[(x, 3)].symbol(), buf[(x, 3)].fg), ("▀", RED));
            assert_eq!(buf[(x, 3)].bg, Color::Reset);
        }
        assert_eq!(buf[(6, 2)].bg, Color::Reset);
        assert_eq!((buf[(26, 12)].symbol(), buf[(26, 12)].fg), ("▄", RED));
        assert_eq!(buf[(26, 13)].bg, RED);
    }

    #[test]
    fn highlights_pressed_buttons() {
        let mut view = view();
        assert_eq!(view.keys()[7].style.fg, None);
        view.device.pressed[Button::R3.index()] = true;
        assert_eq!(view.keys()[7].style.fg, Some(Color::Yellow));
    }

    #[test]
    fn only_the_board_remains_without_keys() {
        let view = View {
            show_keys: false,
            ..view()
        };
        let text = rows(&render(60, View::HEIGHT, &view)).concat();
        assert!(text.contains('╭') && !text.contains("quit"));
    }

    #[test]
    fn survives_any_size() {
        for width in 0..60 {
            for height in 0..20 {
                render(width, height, &view());
            }
        }
    }

    #[test]
    fn dim_leds_stay_visible() {
        assert_eq!(led_color(Rgb(0, 0, 0)), Color::Reset);
        assert_eq!(led_color(Rgb(255, 255, 255)), Color::Rgb(255, 255, 255));
        assert!(matches!(led_color(Rgb(5, 0, 0)), Color::Rgb(30.., 0, 0)));
    }
}
