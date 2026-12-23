use oxosim_core::{Button, Frame, Rgb, Snapshot};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph, Widget};

use super::controls::key_for;

const LEDS: u16 = Frame::SIZE as u16;
const BOARD_FRAME: (u16, u16) = (4, 2);
const CONTROLS_HEIGHT: u16 = 3;
const CONTROLS_WIDTH: u16 = 20;
const MIN_LOG_WIDTH: u16 = 24;
const UNLIT: Color = Color::Rgb(28, 28, 32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Running,
    Finished,
    Failed,
}

pub struct View<'a> {
    pub name: &'a str,
    pub status: Status,
    pub device: Snapshot,
    pub log: Vec<String>,
}

impl Widget for &View<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [main, help] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        let led = LedSize::fitting(main);
        let (width, height) = led.board();

        let beside = main.width >= width + MIN_LOG_WIDTH;
        let (board, log) = if beside {
            let [board, log] =
                Layout::horizontal([Constraint::Length(width), Constraint::Fill(1)]).areas(main);
            (
                Rect {
                    height: height.min(board.height),
                    ..board
                },
                log,
            )
        } else {
            let [board, log] =
                Layout::vertical([Constraint::Length(height), Constraint::Fill(1)]).areas(main);
            (
                Rect {
                    width: width.min(board.width),
                    ..board
                },
                log,
            )
        };
        self.render_board(board, led, buf);
        self.render_log(log, buf);
        help_line().render(help, buf);
    }
}

impl View<'_> {
    fn render_board(&self, area: Rect, led: LedSize, buf: &mut Buffer) {
        let status = match self.status {
            Status::Running => " running ".green(),
            Status::Finished => " finished ".blue(),
            Status::Failed => " failed ".red(),
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dark_gray())
            .padding(Padding::horizontal(1))
            .title(format!(" {} ", self.name).bold())
            .title(Line::from(status).right_aligned());
        let inner = block.inner(area);
        block.render(area, buf);

        let [leds, controls] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(CONTROLS_HEIGHT)])
                .areas(inner);
        let leds = leds.centered_horizontally(Constraint::Length(LEDS * led.width));
        render_leds(&self.device.frame, leds, led, buf);
        self.render_controls(controls, buf);
    }

    fn render_controls(&self, area: Rect, buf: &mut Buffer) {
        let [upper, lower, sensors] = Layout::vertical([Constraint::Length(1); 3]).areas(area);
        Line::from(self.button(Button::L1)).render(upper, buf);
        Line::from(self.button(Button::R1))
            .right_aligned()
            .render(upper, buf);
        let left = [self.button(Button::L2), " ".into(), self.button(Button::L3)];
        Line::from_iter(left).render(lower, buf);
        let right = [self.button(Button::R3), " ".into(), self.button(Button::R2)];
        Line::from_iter(right).right_aligned().render(lower, buf);

        let tilt = self.device.tilt;
        Line::from(format!("↔{:+.0}° ↕{:+.0}°", tilt.roll, tilt.pitch))
            .dark_gray()
            .render(sensors, buf);
        if let Some(tone) = self.device.tone {
            Line::from(format!("♪{tone:.0}"))
                .yellow()
                .right_aligned()
                .render(sensors, buf);
        }
    }

    fn button(&self, button: Button) -> Span<'static> {
        let label = format!("{} {}", button.name(), key_for(button));
        if self.device.pressed[button.index()] {
            label.black().on_yellow()
        } else {
            label.into()
        }
    }

    fn render_log(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().dark_gray())
            .title(" output ");
        let inner = block.inner(area);
        let rows: Vec<_> = self
            .log
            .iter()
            .flat_map(|line| wrap(line, inner.width.into()))
            .collect();
        let first = rows.len().saturating_sub(inner.height.into());
        let lines: Vec<_> = rows[first..].iter().map(|row| Line::from(*row)).collect();
        Paragraph::new(lines).block(block).render(area, buf);
    }
}

fn wrap(line: &str, width: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = line;
    while let Some((end, _)) = rest.char_indices().nth(width.max(1)) {
        let (part, remaining) = rest.split_at(end);
        parts.push(part);
        rest = remaining;
    }
    parts.push(rest);
    parts
}

/// The size of an LED in terminal cells, which are about twice as high as wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LedSize {
    width: u16,
    height: u16,
}

impl LedSize {
    const SMALL: Self = Self {
        width: 2,
        height: 1,
    };
    const LARGE: Self = Self {
        width: 4,
        height: 2,
    };

    fn fitting(area: Rect) -> Self {
        let (width, height) = Self::LARGE.board();
        if area.width >= width && area.height >= height {
            Self::LARGE
        } else {
            Self::SMALL
        }
    }

    fn board(self) -> (u16, u16) {
        (
            (LEDS * self.width).max(CONTROLS_WIDTH) + BOARD_FRAME.0,
            LEDS * self.height + CONTROLS_HEIGHT + BOARD_FRAME.1,
        )
    }
}

fn render_leds(frame: &Frame, area: Rect, led: LedSize, buf: &mut Buffer) {
    for y in 0..LEDS {
        for x in 0..LEDS {
            let cells = Rect {
                x: area.x + x * led.width,
                y: area.y + y * led.height,
                width: led.width,
                height: led.height,
            };
            let color = led_color(frame.get(x.into(), y.into()));
            buf.set_style(cells.intersection(area), Style::new().bg(color));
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

fn help_line() -> Line<'static> {
    let keys = [
        ("←↑↓→", "tilt"),
        ("0", "level"),
        ("space", "tap"),
        ("esc", "quit"),
    ];
    Line::from_iter(
        keys.into_iter()
            .flat_map(|(key, action)| [format!(" {key} ").bold(), action.dark_gray(), " ".into()]),
    )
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

    fn view() -> View<'static> {
        let mut pixels = [0; Frame::BYTES];
        pixels[0] = 255;
        let mut device = Snapshot {
            frame: Frame::from_bytes(&pixels).unwrap(),
            tone: Some(440.0),
            ..Snapshot::default()
        };
        device.pressed[Button::R3.index()] = true;
        View {
            name: "blink",
            status: Status::Running,
            device,
            log: vec!["old".into(), "new".into()],
        }
    }

    fn text(buf: &Buffer) -> String {
        buf.content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect()
    }

    #[test]
    fn shows_leds_buttons_and_output() {
        let buf = render(80, 24, &view());
        let red = Color::Rgb(255, 0, 0);
        assert_eq!(buf[(2, 1)].bg, red);
        assert_eq!(buf[(5, 2)].bg, red);
        assert_eq!(buf[(6, 1)].bg, UNLIT);
        assert_eq!(buf[(2, 3)].bg, UNLIT);

        let text = text(&buf);
        for expected in ["blink", "running", "L1 q", "R3 k", "♪440", "new", "quit"] {
            assert!(text.contains(expected), "{expected} is missing");
        }
    }

    #[test]
    fn shrinks_to_small_terminals() {
        let buf = render(30, 16, &view());
        assert_eq!(buf[(5, 1)].bg, Color::Rgb(255, 0, 0));
        assert_eq!(buf[(6, 1)].bg, UNLIT);
        assert!(text(&buf).contains("L3 s  R3 k"));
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
    fn shows_the_last_lines_of_the_output() {
        let view = View {
            log: (0..500).map(|i| format!("line {i}")).collect(),
            ..view()
        };
        let text = text(&render(80, 24, &view));
        assert!(text.contains("line 499"));
        assert!(!text.contains("line 0 "));
    }

    #[test]
    fn wraps_long_lines() {
        assert_eq!(wrap("grün!", 3), ["grü", "n!"]);
        assert_eq!(wrap("abc", 3), ["abc"]);
        assert_eq!(wrap("", 3), [""]);
        assert_eq!(wrap("ab", 0), ["a", "b"]);
    }

    #[test]
    fn dim_leds_stay_visible() {
        assert_eq!(led_color(Rgb(0, 0, 0)), UNLIT);
        assert_eq!(led_color(Rgb(255, 255, 255)), Color::Rgb(255, 255, 255));
        assert!(matches!(led_color(Rgb(5, 0, 0)), Color::Rgb(30.., 0, 0)));
    }
}
