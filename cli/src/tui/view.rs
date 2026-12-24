use oxosim_core::{Button, Frame, Rgb, Snapshot, Tilt};
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Position, Rect, Size};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

use super::backdrop::Backdrop;
use super::controls::key_for;

const LEDS: u16 = Frame::SIZE as u16;
/// LEDs look like the keys next to them.
const LED: Size = Size::new(3, 1);
/// The distance from one LED to the next
const PITCH: Size = Size::new(4, 2);
const GRID: Size = Size::new(LEDS * PITCH.width - 1, LEDS * PITCH.height - 1);
/// The space above and below the LEDs or their board
const MARGIN: u16 = 1;
/// The space between the LEDs and the edge of the board
const PADDING: Margin = Margin::new(2, 1);
/// How far light shines to the right on a terminal, where it fades out.
const HALO: u16 = 3;
/// The space between the LEDs or their board and the keys
const KEYS_GAP: u16 = 4;
/// The space for a key, before the text that explains it
const KEY_WIDTH: usize = 9;

const BLACK: Color = Color::Rgb(0, 0, 0);
const KEY_TEXT: Color = Color::Rgb(230, 230, 230);
const PRESSED: Color = Color::Rgb(250, 210, 60);

/// Red, green and blue from 0 to 1, proportional to the brightness.
type Light = [f64; 3];

/// Screens expect gamma-encoded values. Without the conversion, dim LEDs would look black.
const GAMMA: f64 = 2.2;

/// The LEDs, with the keys on the right.
pub struct View {
    pub device: Snapshot,
    pub backdrop: Backdrop,
    /// The keys are of no use anymore once the program has ended.
    pub show_keys: bool,
}

impl View {
    pub fn height(backdrop: Backdrop) -> u16 {
        GRID.height + 2 * (padding(backdrop).vertical + MARGIN)
    }
}

impl Widget for &View {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let padding = padding(self.backdrop);
        let mut leds = Rect::from((area.as_position(), GRID));
        leds.x += padding.horizontal;
        leds.y += padding.vertical + MARGIN;
        let display = leds.outer(padding);
        let surface = match self.backdrop {
            Backdrop::Terminal(_) => Rect {
                width: GRID.width + HALO,
                ..area
            },
            Backdrop::Board => display,
        };
        let keys = Rect {
            x: display.right() + KEYS_GAP,
            y: display.y,
            ..area
        };

        let surface = surface.intersection(area);
        self.render_surface(surface, leds.as_position(), buf);
        if self.backdrop == Backdrop::Board {
            straighten_edge(surface, buf);
        }
        self.render_leds(leds, buf);
        if self.show_keys {
            self.render_keys(keys.intersection(area), buf);
        }
    }
}

impl View {
    /// What is behind the LEDs, with their light on it.
    fn render_surface(&self, area: Rect, leds: Position, buf: &mut Buffer) {
        let color = from_screen(self.backdrop.color());
        let dark = to_screen(color);
        for position in area.positions() {
            let x = i32::from(position.x) - i32::from(leds.x);
            let y = i32::from(position.y) - i32::from(leds.y);
            let lit = to_screen(add(color, self.glow(x, y), 1.0));
            // The terminal draws its own background, which can be transparent.
            if self.backdrop == Backdrop::Board || lit != dark {
                buf[position].set_bg(lit);
            }
        }
    }

    fn render_leds(&self, area: Rect, buf: &mut Buffer) {
        for y in 0..LEDS {
            for x in 0..LEDS {
                let position = Position {
                    x: area.x + x * PITCH.width,
                    y: area.y + y * PITCH.height,
                };
                let led = Rect::from((position, LED));
                let color = to_screen(self.led_light(x, y));
                buf.set_style(led, Style::new().bg(color));
            }
        }
    }

    /// The lines are as far apart as the rows of LEDs.
    fn render_keys(&self, area: Rect, buf: &mut Buffer) {
        let rows = area.rows().step_by(PITCH.height.into());
        for (line, row) in self.keys().iter().zip(rows) {
            line.render(row, buf);
        }
    }

    fn led_light(&self, x: u16, y: u16) -> Light {
        let led = self.device.frame.get(x.into(), y.into());
        let center = (x * PITCH.width + LED.width / 2, y * PITCH.height);
        let glow = self.glow(center.0.into(), center.1.into());
        let unlit = add(from_screen(self.backdrop.unlit()), glow, 1.0);
        // Even the dimmest LED has to be brighter than one that is off.
        add(light(led), unlit, 1.0 - brightness(led))
    }

    /// The light of all LEDs at a position relative to the first one.
    fn glow(&self, x: i32, y: i32) -> Light {
        const STRENGTH: f64 = 0.05;
        const SPREAD: f64 = 2.0;

        let mut glow = Light::default();
        for led_y in 0..LEDS {
            for led_x in 0..LEDS {
                let led = self.device.frame.get(led_x.into(), led_y.into());
                if led == Rgb::default() {
                    continue;
                }
                let radius = i32::from(LED.width / 2);
                let center = i32::from(led_x * PITCH.width) + radius;
                let dx = ((x - center).abs() - radius).max(0);
                // Terminal cells are about twice as high as wide.
                let dy = 2 * (y - i32::from(led_y * PITCH.height));
                let distance = f64::from(dx * dx + dy * dy);
                glow = add(glow, light(led), STRENGTH * (-distance / SPREAD).exp());
            }
        }
        glow
    }

    fn keys(&self) -> Vec<Line<'static>> {
        let button = |button: Button| {
            let key = self.key(&key_for(button).to_string());
            let key = if self.device.pressed[button.index()] {
                key.fg(BLACK).bg(PRESSED)
            } else {
                key
            };
            [key, format!(" {:<5}", button.name()).into()]
        };
        let buttons = |left, right| Line::from_iter([button(left), button(right)].concat());
        let tilt = self.device.tilt;
        let tilt = if tilt == Tilt::default() {
            "tilt".to_owned()
        } else {
            format!("{:+.0}° {:+.0}°", tilt.roll, tilt.pitch)
        };
        let tone = self.device.tone.map(|tone| {
            let note = Span::from(" ♪");
            explain(note, format!("{tone:.0} Hz"))
        });
        let mut lines = vec![
            buttons(Button::L1, Button::R1),
            buttons(Button::L2, Button::R2),
            buttons(Button::L3, Button::R3),
            tone.unwrap_or_default(),
            explain(self.key("←↑↓→"), tilt),
            explain(self.key("0"), "level"),
            explain(self.key("space"), "tap"),
            explain(self.key("esc"), "quit"),
        ];
        if self.backdrop == Backdrop::Board {
            // The board is higher than the LEDs, and the keys go from edge to edge.
            lines.insert(3, Line::default());
        }
        lines
    }

    fn key(&self, name: &str) -> Span<'static> {
        let Rgb(r, g, b) = match self.backdrop {
            Backdrop::Terminal(_) => self.backdrop.unlit(),
            Backdrop::Board => self.backdrop.color(),
        };
        let color = Color::Rgb(r, g, b);
        format!(" {name} ").bold().fg(KEY_TEXT).bg(color)
    }
}

fn padding(backdrop: Backdrop) -> Margin {
    match backdrop {
        Backdrop::Terminal(_) => Margin::default(),
        Backdrop::Board => PADDING,
    }
}

/// Zed rounds the width of cells with the same color as a whole. The right edge is only
/// straight if every line ends with the same number of them, so the last one differs.
fn straighten_edge(board: Rect, buf: &mut Buffer) {
    for row in board.rows().filter(|row| row.width > 1) {
        let last = (row.right() - 1, row.y);
        let color = buf[last].bg;
        if let Color::Rgb(r, g, b) = color
            && color == buf[(row.right() - 2, row.y)].bg
        {
            buf[last].set_bg(Color::Rgb(r, g, b ^ 1));
        }
    }
}

fn explain(key: Span<'static>, action: impl Into<Span<'static>>) -> Line<'static> {
    let gap = " ".repeat(KEY_WIDTH.saturating_sub(key.width()));
    Line::from_iter([key, gap.into(), action.into()])
}

/// The pure colors of LEDs look harsh on a screen, so this mixes them a little.
fn light(Rgb(r, g, b): Rgb) -> Light {
    const RED: Light = [0.975, 0.056, 0.042];
    const GREEN: Light = [0.025, 0.744, 0.1];
    const BLUE: Light = [0.0, 0.2, 0.858];

    let [r, g, b] = [r, g, b].map(|value| f64::from(value) / 255.0);
    std::array::from_fn(|i| r * RED[i] + g * GREEN[i] + b * BLUE[i])
}

fn brightness(Rgb(r, g, b): Rgb) -> f64 {
    f64::from(r.max(g).max(b)) / 255.0
}

fn add(light: Light, other: Light, share: f64) -> Light {
    std::array::from_fn(|i| light[i] + other[i] * share)
}

fn to_screen(light: Light) -> Color {
    let [r, g, b] = light.map(|value| (value.powf(1.0 / GAMMA) * 255.0).round() as u8);
    Color::Rgb(r, g, b)
}

fn from_screen(Rgb(r, g, b): Rgb) -> Light {
    [r, g, b].map(|value| (f64::from(value) / 255.0).powf(GAMMA))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color::Rgb(252, 69, 60);
    const TERMINAL: Backdrop = Backdrop::Terminal(Rgb(30, 30, 30));
    const UNLIT_ON_TERMINAL: Color = Color::Rgb(52, 52, 52);

    fn render(width: u16, height: u16, view: &View) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        view.render(area, &mut buf);
        buf
    }

    fn view(backdrop: Backdrop) -> View {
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
            backdrop,
            show_keys: true,
        }
    }

    fn rows(buf: &Buffer) -> Vec<String> {
        let row =
            |cells: &[ratatui::buffer::Cell]| cells.iter().map(|cell| cell.symbol()).collect();
        buf.content()
            .chunks(buf.area.width.into())
            .map(row)
            .collect()
    }

    fn expect(buf: &Buffer, color: Color, cells: &[(u16, u16)]) {
        for &(x, y) in cells {
            assert_eq!(buf[(x, y)].bg, color, "{x} {y}");
        }
    }

    #[test]
    fn shows_leds_directly_on_a_dark_terminal() {
        let buf = render(70, View::height(TERMINAL), &view(TERMINAL));
        expect(&buf, RED, &[(0, 1), (2, 1), (28, 15), (30, 15)]);
        expect(&buf, UNLIT_ON_TERMINAL, &[(16, 1), (0, 9), (28, 1)]);
        expect(&buf, UNLIT_ON_TERMINAL, &[(35, 1), (44, 1), (39, 15)]);
        expect(
            &buf,
            Color::Reset,
            &[(15, 1), (0, 10), (34, 1), (38, 1), (0, 16)],
        );
    }

    #[test]
    fn shows_leds_on_a_board_otherwise() {
        let buf = render(70, View::height(Backdrop::Board), &view(Backdrop::Board));
        expect(&buf, RED, &[(2, 2), (4, 2), (30, 16), (32, 16)]);
        expect(&buf, Color::Rgb(38, 38, 42), &[(18, 2), (2, 10), (30, 2)]);
        expect(&buf, BLACK, &[(17, 2), (2, 11), (0, 17), (33, 1)]);
        expect(&buf, BLACK, &[(39, 1), (48, 1), (43, 17)]);
        expect(&buf, Color::Reset, &[(0, 0), (35, 1), (42, 1), (34, 18)]);
    }

    #[test]
    fn all_lines_of_the_board_end_with_a_single_cell() {
        let mut view = view(Backdrop::Board);
        view.device.frame = Frame::from_bytes(&[3; Frame::BYTES]).unwrap();
        let buf = render(70, View::height(view.backdrop), &view);
        assert!((1..18).all(|y| buf[(33, y)].bg != buf[(34, y)].bg));
    }

    #[test]
    fn explains_all_keys() {
        for backdrop in [TERMINAL, Backdrop::Board] {
            let buf = render(70, View::height(backdrop), &view(backdrop));
            let rows = rows(&buf);
            let rows = rows.iter().map(|row| row.trim());
            let keys: Vec<_> = rows.filter(|row| !row.is_empty()).collect();
            assert_eq!(
                keys,
                [
                    "q  L1    o  R1",
                    "a  L2    l  R2",
                    "s  L3    k  R3",
                    "♪       440 Hz",
                    "←↑↓→    +10° +0°",
                    "0       level",
                    "space   tap",
                    "esc     quit",
                ]
            );
        }
    }

    #[test]
    fn highlights_pressed_buttons() {
        let mut view = view(TERMINAL);
        view.device.pressed[Button::R3.index()] = true;
        let keys = view.keys();
        let colors: Vec<_> = keys[2].spans.iter().map(|span| span.style.bg).collect();
        assert_eq!(colors, [Some(UNLIT_ON_TERMINAL), None, Some(PRESSED), None]);
    }

    #[test]
    fn only_the_leds_remain_without_keys() {
        let view = View {
            show_keys: false,
            ..view(TERMINAL)
        };
        let buf = render(70, View::height(view.backdrop), &view);
        expect(&buf, RED, &[(0, 1)]);
        assert!(!rows(&buf).concat().contains("quit"));
    }

    #[test]
    fn survives_any_size() {
        for backdrop in [TERMINAL, Backdrop::Board] {
            for width in 0..70 {
                for height in 0..25 {
                    render(width, height, &view(backdrop));
                }
            }
        }
    }

    #[test]
    fn light_fades_with_the_distance() {
        let view = view(TERMINAL);
        let red = |x| view.glow(x, 0)[0];
        assert!((3..8).all(|x| red(x) > red(x + 1)));
    }

    #[test]
    fn lit_leds_stand_out_from_their_glow() {
        for backdrop in [TERMINAL, Backdrop::Board] {
            let view = view(backdrop);
            let lit = view.led_light(0, 0)[0];
            let gap = from_screen(backdrop.color())[0] + view.glow(3, 0)[0];
            assert!(lit > 10.0 * gap);
            assert!(lit > 10.0 * view.led_light(1, 0)[0]);
        }
    }

    #[test]
    fn dim_leds_are_brighter_than_ones_that_are_off() {
        for dim in [Rgb(1, 0, 0), Rgb(0, 1, 0), Rgb(0, 0, 1)] {
            for backdrop in [TERMINAL, Backdrop::Board] {
                let mut view = view(backdrop);
                let pixels = [dim.0, dim.1, dim.2].repeat(Frame::BYTES / 3);
                view.device.frame = Frame::from_bytes(&pixels).unwrap();
                let sum = |light: Light| light.iter().sum::<f64>();
                let unlit = from_screen(backdrop.unlit());
                assert!(sum(view.led_light(3, 3)) > sum(unlit), "{dim:?}");
            }
        }
    }

    #[test]
    fn white_stays_white() {
        let white = to_screen(light(Rgb(255, 255, 255)));
        assert_eq!(white, Color::Rgb(255, 255, 255));
    }
}
