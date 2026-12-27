//! The canvas of `oxocard` and `oxocardext`, of which the LEDs show a part.

use crate::device::{Frame, Rgb};
use crate::font::SMALL_WIDTH;

const SIZE: usize = 24;
const WINDOW: usize = Frame::SIZE;
pub const FRAMES: i32 = 9;
/// The first row of the small font
pub const SMALL_TOP: i64 = 1;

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
        Frame::from_fn(|x, y| self.get(x as i64, y as i64).on_led(self.dim))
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

    /// The tip is two pixels next to the end of the line, for any length.
    pub fn arrow(&mut self, x: i32, y: i32, direction: usize, length: i32, color: Rgb) {
        if length <= 0 {
            return;
        }
        self.line(x, y, direction, length, color);
        let (dx, dy) = DIRECTIONS[direction % 8];
        let to_tip = i64::from(length) - 1;
        let tip = (i64::from(x) + to_tip * dx, i64::from(y) + to_tip * dy);
        for side in [3, 5] {
            let (dx, dy) = DIRECTIONS[(direction + side) % 8];
            self.set(tip.0 + dx, tip.1 + dy, color);
        }
    }

    /// Without a width or height, the opposite sides are next to each other.
    pub fn rectangle(&mut self, x: i32, y: i32, width: i32, height: i32, color: Rgb) {
        let (left, top) = (i64::from(x), i64::from(y));
        let (end_x, end_y) = (left + i64::from(width), top + i64::from(height));
        self.fill_where(color, |x, y| {
            (left..end_x).contains(&x) && (y == top || y == end_y - 1)
                || (top..end_y).contains(&y) && (x == left || x == end_x - 1)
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

    /// Draws all circles up to the radius, which leaves gaps for some of them.
    pub fn fill_circle(&mut self, x: i32, y: i32, radius: i32, color: Rgb) {
        // Only circles that are about as far away as the canvas can be on it.
        let far = |center: i32, origin: i32| {
            let center = i64::from(center) + i64::from(origin);
            let end = SIZE as i64 - 1;
            let nearest = (-center).max(center - end).max(0);
            (
                nearest as f64,
                center.abs().max((end - center).abs()) as f64,
            )
        };
        let (near_x, far_x) = far(x, self.origin.0);
        let (near_y, far_y) = far(y, self.origin.1);
        let first = near_x.hypot(near_y) as i32 - 2;
        let last = far_x.hypot(far_y) as i32 + 2;
        for radius in first.max(0)..=radius.min(last) {
            self.circle(x, y, radius, color);
        }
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
            let from_x = (cos * dx + sin * dy).round_ties_even() + center_x;
            let from_y = (cos * dy - sin * dx).round_ties_even() + center_y;
            (from_x as i64, from_y as i64)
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

    /// Shows the columns of up to two small characters. A minus is below them.
    pub fn small_text(&mut self, columns: &[u8], negative: bool, color: Rgb, background: Rgb) {
        self.text(columns, SMALL_TOP, color, background);
        if negative {
            self.fill_rectangle(0, 7, SMALL_WIDTH as i32, 1, color);
        }
    }

    /// Fills the window with columns of a text on a background.
    pub fn text(&mut self, columns: &[u8], y: i64, color: Rgb, background: Rgb) {
        self.clear_window(background);
        for (x, column) in (0..).zip(columns).take(WINDOW) {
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

/// All parts of a text that are visible one after another while it scrolls. It ends
/// just before the last 8 columns are completely visible.
pub fn scroll_steps(columns: &[u8]) -> impl Iterator<Item = &[u8]> {
    let steps = columns.len().saturating_sub(WINDOW);
    columns.windows(WINDOW).take(steps)
}

fn on_canvas(x: i64, y: i64) -> Option<(usize, usize)> {
    let index = |value| usize::try_from(value).ok().filter(|value| *value < SIZE);
    Some((index(x)?, index(y)?))
}

/// Returns one eighth of a circle around (0, 0).
fn circle_points(radius: i32) -> impl Iterator<Item = (i64, i64)> {
    let mut x = i64::from(radius);
    let mut y = 0;
    let mut error = -x;
    std::iter::from_fn(move || {
        if y > x {
            return None;
        }
        let point = (x, y);
        error += 2 * y + 1;
        y += 1;
        if error > 0 {
            error += 2 - 2 * x;
            x -= 1;
        }
        Some(point)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font;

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
........
......#.
...#####
......#.
........
........
........";
        expect(|canvas| canvas.arrow(3, 3, 0, 5, RED), expected);
        let expected = "\
........
........
..#.....
...#....
..#.....
........
........
........";
        expect(|canvas| canvas.arrow(3, 3, 0, 1, RED), expected);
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
    fn huge_shapes_are_fast_and_complete() {
        for (x, y) in [(0, 0), (-60, 4), (20, 70)] {
            let mut all_circles = Canvas::new();
            for radius in 0..200 {
                all_circles.circle(x, y, radius, RED);
            }
            let expected = show(&all_circles);
            expect(
                |canvas| canvas.fill_circle(x, y, 1_000_000_000, RED),
                &expected,
            );
        }
        let everything = ["########"; 8].join("\n");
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
            expect(|canvas| canvas.arrow(3, 3, 0, size, RED), &nothing);
            expect(|canvas| canvas.fill_rectangle(3, 3, 2, size, RED), &nothing);
        }
        expect(|canvas| canvas.circle(3, 3, -1, RED), &nothing);
        expect(|canvas| canvas.fill_circle(3, 3, -1, RED), &nothing);
    }

    #[test]
    fn rectangles_without_a_width_are_two_lines() {
        let expected = "\
........
..##....
..##....
........
........
........
........
........";
        expect(|canvas| canvas.rectangle(3, 1, 0, 2, RED), expected);
    }

    #[test]
    fn shows_two_digits_and_the_sign_below() {
        let expected = "\
........
.#..###.
##..#.#.
.#..#.#.
.#..#.#.
###.###.
........
###.....";
        let columns = font::small_columns("10");
        expect(
            |canvas| canvas.small_text(&columns, true, RED, Rgb::BLACK),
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
        let columns = font::big_columns("L").unwrap();
        expect(|canvas| canvas.text(&columns, 0, RED, Rgb::BLACK), expected);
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
    fn scrolls_by_one_column_until_just_before_the_end() {
        let columns: Vec<_> = (0..16).collect();
        let steps: Vec<_> = scroll_steps(&columns).collect();
        assert_eq!(steps.len(), 8);
        assert_eq!(steps[0], &columns[..8]);
        assert_eq!(steps[7], &columns[7..15]);
        assert_eq!(scroll_steps(&columns[..8]).count(), 0);
        assert_eq!(scroll_steps(&[]).count(), 0);
    }
}
