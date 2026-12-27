//! The canvas of `oxocard` and `oxocardext`, of which the LEDs show a part.

use crate::device::{Frame, Rgb};
use crate::font::{self, SMALL_WIDTH};

const SIZE: usize = 24;
const WINDOW: usize = Frame::SIZE;
pub const FRAMES: i32 = 9;

/// East, north-east, north, ... as (x, y) steps
const DIRECTIONS: [(i64, i64); 8] = [
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Coordinates are relative to the window, unless something else is mentioned.
pub struct Canvas {
    pixels: [[Rgb; SIZE]; SIZE],
    /// The position of the window on the canvas
    pub origin: (i32, i32),
    pub dim: f64,
    pub auto_repaint: bool,
}

impl Canvas {
    pub const fn new() -> Self {
        Self {
            pixels: [[Rgb::BLACK; SIZE]; SIZE],
            origin: (WINDOW as i32, WINDOW as i32),
            dim: 1.0,
            auto_repaint: true,
        }
    }

    /// What the LEDs show
    pub fn frame(&self) -> Frame {
        Frame::from_fn(|x, y| self.get(x as i64, y as i64).reduced(self.dim))
    }

    pub fn pixels(&self) -> &[[Rgb; SIZE]; SIZE] {
        &self.pixels
    }

    /// Outside of the canvas, everything is black.
    pub fn get(&self, x: i64, y: i64) -> Rgb {
        self.index(x, y)
            .map_or(Rgb::BLACK, |(x, y)| self.pixels[y][x])
    }

    /// Does nothing outside of the canvas.
    pub fn set(&mut self, x: i64, y: i64, color: Rgb) {
        if let Some((x, y)) = self.index(x, y) {
            self.pixels[y][x] = color;
        }
    }

    fn index(&self, x: i64, y: i64) -> Option<(usize, usize)> {
        on_canvas(x + i64::from(self.origin.0), y + i64::from(self.origin.1))
    }

    /// Colors all pixels whose position fulfills the condition.
    fn fill_where(&mut self, color: Rgb, condition: impl Fn(i64, i64) -> bool) {
        let (origin_x, origin_y) = self.origin;
        for (y, row) in (0..).zip(&mut self.pixels) {
            for (x, pixel) in (0..).zip(row) {
                if condition(x - i64::from(origin_x), y - i64::from(origin_y)) {
                    *pixel = color;
                }
            }
        }
    }

    pub fn clear(&mut self, color: Rgb) {
        self.fill_where(color, |_, _| true);
    }

    pub fn clear_window(&mut self, color: Rgb) {
        self.fill_rectangle(0, 0, WINDOW as i32, WINDOW as i32, color);
    }

    /// Fills the 8x8 pixels at a canvas position.
    pub fn clear_frame(&mut self, (left, top): (i32, i32), color: Rgb) {
        let size = 0..WINDOW as i64;
        let (x, y) = (left - self.origin.0, top - self.origin.1);
        self.fill_where(color, |px, py| {
            size.contains(&(px - i64::from(x))) && size.contains(&(py - i64::from(y)))
        });
    }

    pub fn line(&mut self, x: i32, y: i32, direction: usize, length: i32, color: Rgb) {
        let (dx, dy) = DIRECTIONS[direction % 8];
        let (x, y) = (i64::from(x), i64::from(y));
        // Long lines are only followed where they can be on the canvas.
        let end = SIZE as i64 - 1;
        let canvas_x = x + i64::from(self.origin.0);
        let canvas_y = y + i64::from(self.origin.1);
        let distance = [-canvas_x, canvas_x - end, -canvas_y, canvas_y - end];
        let start = distance.into_iter().fold(0, i64::max);
        for i in start..(start + SIZE as i64).min(length.into()) {
            self.set(x + i * dx, y + i * dy, color);
        }
    }

    pub fn arrow(&mut self, x: i32, y: i32, direction: usize, length: i32, color: Rgb) {
        self.line(x, y, direction, length, color);
        let (dx, dy) = DIRECTIONS[direction % 8];
        let to_tip = i64::from(length) - 1;
        let tip = (i64::from(x) + to_tip * dx, i64::from(y) + to_tip * dy);
        for side in [3, 5] {
            let (dx, dy) = DIRECTIONS[(direction + side) % 8];
            for i in 1..i64::from(length.min(3)) {
                self.set(tip.0 + i * dx, tip.1 + i * dy, color);
            }
        }
    }

    pub fn rectangle(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb) {
        let (left, top) = (i64::from(x), i64::from(y));
        let (right, bottom) = (left + i64::from(width) - 1, top + i64::from(height) - 1);
        self.fill_where(color, |x, y| {
            (left..=right).contains(&x)
                && (top..=bottom).contains(&y)
                && (x == left || x == right || y == top || y == bottom)
        });
    }

    pub fn fill_rectangle(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb) {
        let (left, top) = (i64::from(x), i64::from(y));
        self.fill_where(color, |x, y| {
            (left..left + i64::from(width)).contains(&x)
                && (top..top + i64::from(height)).contains(&y)
        });
    }

    pub fn circle(&mut self, x: i32, y: i32, radius: i32, color: Rgb) {
        let (x, y) = (i64::from(x), i64::from(y));
        for (a, b) in circle_points(radius) {
            for (dx, dy) in [(a, b), (b, a)] {
                self.set(x + dx, y + dy, color);
                self.set(x + dx, y - dy, color);
                self.set(x - dx, y + dy, color);
                self.set(x - dx, y - dy, color);
            }
        }
    }

    pub fn fill_circle(&mut self, x: i32, y: i32, radius: i32, color: Rgb) {
        // How far the circle reaches to both sides, for each distance to the center
        let mut widths = [-1; 2 * SIZE + WINDOW];
        let (x, y) = (i64::from(x), i64::from(y));
        let reachable = |row: i64| usize::try_from(row).ok();
        for (a, b) in circle_points(radius) {
            for (width, row) in [(a, b), (b, a)] {
                if let Some(widest) = reachable(row).and_then(|row| widths.get_mut(row)) {
                    *widest = width.max(*widest);
                }
            }
        }
        let radius = i64::from(radius);
        self.fill_where(color, |px, py| {
            let (dx, dy) = ((px - x).abs(), (py - y).abs());
            match reachable(dy).and_then(|row| widths.get(row)) {
                Some(width) => dx <= *width,
                // Centers that are this far away belong to huge circles.
                None => dx <= radius && dy <= radius && dx * dx + dy * dy <= radius * radius,
            }
        });
    }

    pub fn image(&mut self, rows: &[Vec<Rgb>]) {
        for (y, row) in (0..).zip(rows) {
            for (x, color) in (0..).zip(row) {
                self.set(x, y, *color);
            }
        }
    }

    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.transform(|x, y| (x - i64::from(dx), y - i64::from(dy)));
    }

    /// Rotates clockwise around a position, in degrees.
    pub fn rotate(&mut self, x: f64, y: f64, angle: f64) {
        let center_x = x + f64::from(self.origin.0);
        let center_y = y + f64::from(self.origin.1);
        let (sin, cos) = angle.to_radians().sin_cos();
        self.transform(|x, y| {
            let dx = x as f64 - center_x;
            let dy = y as f64 - center_y;
            let from_x = center_x + cos * dx + sin * dy + 0.5;
            let from_y = center_y - sin * dx + cos * dy + 0.5;
            (from_x.floor() as i64, from_y.floor() as i64)
        });
    }

    /// Moves pixels. `source` maps each canvas position to where it comes from.
    fn transform(&mut self, source: impl Fn(i64, i64) -> (i64, i64)) {
        let old = self.pixels;
        self.pixels = std::array::from_fn(|y| {
            std::array::from_fn(|x| {
                let (x, y) = source(x as i64, y as i64);
                on_canvas(x, y).map_or(Rgb::BLACK, |(x, y)| old[y][x])
            })
        });
    }

    pub fn big_char(&mut self, char: &str, color: Rgb, background: Rgb) {
        self.text(&font::big_columns(char), 0, 0, color, background);
    }

    /// Shows up to two characters, on the right. A minus is below them.
    pub fn small_text(&mut self, text: &str, negative: bool, color: Rgb, background: Rgb) {
        let text: String = text.chars().take(2).collect();
        let columns = font::small_columns(&format!("{text:>2}"));
        self.text(&columns, 1, 1, color, background);
        if negative {
            self.fill_rectangle(1, 7, SMALL_WIDTH as i32, 1, color);
        }
    }

    /// Fills the window with columns of a text on a background.
    pub fn text(&mut self, columns: &[u8], x: i64, y: i64, color: Rgb, background: Rgb) {
        self.clear_window(background);
        for (x, column) in (x..).zip(columns) {
            for row in 0..8 {
                if column >> row & 1 == 1 {
                    self.set(x, y + row, color);
                }
            }
        }
    }
}

/// The canvas position of one of the 9 frames
pub fn frame_origin(frame: i32) -> (i32, i32) {
    (frame % 3 * WINDOW as i32, frame / 3 * WINDOW as i32)
}

/// All parts of a text that are visible one after another while it scrolls.
pub fn scroll_steps(columns: &[u8]) -> Vec<Vec<u8>> {
    let empty = [0; WINDOW];
    let padded = [&empty, columns, &empty].concat();
    padded.windows(WINDOW).map(<[u8]>::to_vec).collect()
}

fn on_canvas(x: i64, y: i64) -> Option<(usize, usize)> {
    let index = |value| usize::try_from(value).ok().filter(|value| *value < SIZE);
    Some((index(x)?, index(y)?))
}

/// Returns one eighth of a circle around (0, 0).
fn circle_points(radius: i32) -> impl Iterator<Item = (i64, i64)> {
    let radius = i64::from(radius);
    let mut x = radius;
    let mut y = 0;
    let mut error = 1 - radius;
    std::iter::from_fn(move || {
        if y > x {
            return None;
        }
        let point = (x, y);
        y += 1;
        if error < 0 {
            error += 2 * y + 1;
        } else {
            x -= 1;
            error += 2 * (y - x) + 1;
        }
        Some(point)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb(250, 0, 0);

    /// What the LEDs show, with a `#` for those that are on
    #[track_caller]
    fn expect(draw: impl FnOnce(&mut Canvas), expected: &str) {
        let mut canvas = Canvas::new();
        draw(&mut canvas);
        assert_eq!(show(&canvas), expected);
    }

    fn show(canvas: &Canvas) -> String {
        let frame = canvas.frame();
        let pixel = |x, y| {
            if frame.get(x, y) == Rgb::BLACK {
                '.'
            } else {
                '#'
            }
        };
        let row = |y| (0..WINDOW).map(|x| pixel(x, y)).collect::<String>();
        (0..WINDOW).map(row).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn draws_rectangles() {
        let draw = |canvas: &mut Canvas| {
            canvas.rectangle(0, 0, 6, 4, RED);
            canvas.fill_rectangle(5, 5, 3, 2, RED);
        };
        let expected = "\
######..
#....#..
#....#..
######..
........
.....###
.....###
........";
        expect(draw, expected);
    }

    #[test]
    fn draws_circles() {
        let expected = "\
........
..###...
.#...#..
.#...#..
.#...#..
..###...
........
........";
        expect(|canvas| canvas.circle(3, 3, 2, RED), expected);
        expect(
            |canvas| canvas.fill_circle(3, 3, 2, RED),
            &expected.replace("#...#", "#####"),
        );
    }

    #[test]
    fn draws_arrows() {
        let expected = "\
........
.....#..
......#.
...#####
......#.
.....#..
........
........";
        expect(|canvas| canvas.arrow(3, 3, 0, 5, RED), expected);
    }

    #[test]
    fn draws_diagonal_lines_from_and_to_far_away() {
        let expected = "\
......#.
.....#..
....#...
...#....
........
........
........
........";
        expect(|canvas| canvas.line(3, 3, 1, 50, RED), expected);
        expect(|canvas| canvas.line(3, 3, 1, i32::MAX, RED), expected);

        let expected = "\
.......#
......#.
.....#..
....#...
...#....
..#.....
.#......
#.......";
        expect(|canvas| canvas.line(-993, 1000, 1, 2000, RED), expected);
        expect(
            |canvas| canvas.line(1000, 1000, 1, 5000, RED),
            &show(&Canvas::new()),
        );
    }

    #[test]
    fn huge_shapes_are_fast_and_cover_everything() {
        let everything = ["########"; 8].join("\n");
        expect(
            |canvas| canvas.fill_circle(0, 0, 1_000_000, RED),
            &everything,
        );
        expect(
            |canvas| canvas.fill_circle(-1000, 4, 1_010, RED),
            &everything,
        );
        expect(
            |canvas| canvas.fill_rectangle(-5, -5, i32::MAX, i32::MAX, RED),
            &everything,
        );
    }

    #[test]
    fn shapes_without_a_size_are_invisible() {
        let nothing = show(&Canvas::new());
        for size in [0, -1, i32::MIN] {
            expect(|canvas| canvas.line(3, 3, 0, size, RED), &nothing);
            expect(|canvas| canvas.rectangle(3, 3, size, 2, RED), &nothing);
            expect(|canvas| canvas.fill_rectangle(3, 3, 2, size, RED), &nothing);
        }
        expect(|canvas| canvas.circle(3, 3, -1, RED), &nothing);
        expect(|canvas| canvas.fill_circle(3, 3, -1, RED), &nothing);
    }

    #[test]
    fn shows_two_digits_and_the_sign_below() {
        let expected = "\
........
..#..###
.##..#.#
..#..#.#
..#..#.#
.###.###
........
.###....";
        expect(
            |canvas| canvas.small_text("10", true, RED, Rgb::BLACK),
            expected,
        );
    }

    #[test]
    fn big_characters_are_not_mirrored() {
        let expected = "\
####....
.##.....
.##.....
.##.....
.##...#.
.##..##.
#######.
........";
        expect(|canvas| canvas.big_char("L", RED, Rgb::BLACK), expected);
    }

    #[test]
    fn rotates_clockwise() {
        let draw = |canvas: &mut Canvas| {
            canvas.line(3, 3, 0, 3, RED);
            canvas.rotate(3.0, 3.0, 90.0);
        };
        let expected = "\
........
........
........
...#....
...#....
...#....
........
........";
        expect(draw, expected);
    }

    #[test]
    fn window_and_frames_share_a_canvas() {
        let mut canvas = Canvas::new();
        canvas.origin = frame_origin(0);
        canvas.set(1, 2, RED);
        canvas.origin = (8, 8);
        assert_eq!(canvas.get(1, 2), Rgb::BLACK);
        assert_eq!(canvas.get(-7, -6), RED);
        assert_eq!(canvas.get(100, 0), Rgb::BLACK);
        canvas.translate(8, 8);
        assert_eq!(canvas.get(1, 2), RED);
        canvas.clear_frame(frame_origin(4), Rgb::BLACK);
        assert_eq!(canvas.get(1, 2), Rgb::BLACK);
    }

    #[test]
    fn scrolls_in_from_the_right_and_out_to_the_left() {
        let steps = scroll_steps(&[1]);
        assert_eq!(steps.len(), 10);
        assert_eq!(steps[0], [0; 8]);
        assert_eq!(steps[1], [0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(steps[9], [0; 8]);
    }
}
