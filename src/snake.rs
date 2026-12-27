//! The snakes of `oxosnake` and the playground that they share.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use crate::device::{Frame, Rgb};
use crate::sync::lock;

type Position = (i64, i64);

/// (x, y) steps for headings of 0, 45, 90, ... degrees clockwise from north
const STEPS: [Position; 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// Where new segments wait for the next step, outside of the playground.
const WAITING: Position = (10, 10);

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub name: String,
    /// In whole degrees from 0 to 359
    heading: i64,
    /// The head comes first. There is always one.
    segments: VecDeque<Position>,
    trace: HashMap<Position, Rgb>,
    pub head_color: Rgb,
    pub tail_color: Rgb,
    pub speed: i32,
    pub hidden: bool,
    pub pen_down: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            name: "Monty".to_owned(),
            heading: 0,
            segments: VecDeque::from([(1, 4)]),
            trace: HashMap::new(),
            head_color: Rgb(255, 0, 0),
            tail_color: Rgb(0, 200, 0),
            speed: 50,
            hidden: false,
            pen_down: false,
        }
    }
}

impl Body {
    /// Places the snake in a straight line behind its head.
    pub fn place(&mut self, (x, y): (i32, i32), heading: f64, size: i32) {
        self.set_heading(heading);
        let (dx, dy) = self.step();
        let segment = |i| (i64::from(x) - i * dx, i64::from(y) - i * dy);
        self.segments = (0..i64::from(size.max(1))).map(segment).collect();
    }

    /// The snake moves to the nearest of 8 directions.
    fn step(&self) -> Position {
        STEPS[(self.heading as usize + 22) / 45 % 8]
    }

    pub fn turn(&mut self, angle: f64) {
        self.heading = (self.heading + whole_degrees(angle)).rem_euclid(360);
    }

    pub fn heading(&self) -> i64 {
        self.heading
    }

    pub fn set_heading(&mut self, angle: f64) {
        self.heading = whole_degrees(angle).rem_euclid(360);
    }

    pub fn head(&self) -> Position {
        self.segments[0]
    }

    fn move_to(&mut self, (x, y): Position) {
        let (old_x, old_y) = self.head();
        for segment in &mut self.segments {
            segment.0 += x - old_x;
            segment.1 += y - old_y;
        }
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Adds a segment, which appears with the next step.
    pub fn grow(&mut self) {
        self.segments.push_back(WAITING);
    }

    /// Removes the last segment, but never the head.
    pub fn shorten(&mut self) {
        if self.segments.len() > 1 {
            self.segments.pop_back();
        }
    }

    pub fn bites_itself(&self) -> bool {
        self.segments
            .iter()
            .skip(1)
            .any(|part| *part == self.head())
    }

    pub fn touches(&self, other: &Self) -> bool {
        self.segments
            .iter()
            .any(|part| other.segments.contains(part))
    }

    pub fn is_visible(&self) -> bool {
        self.segments.iter().any(|part| is_visible(*part))
    }

    pub fn head_is_visible(&self) -> bool {
        is_visible(self.head())
    }

    fn advance(&mut self) {
        let (x, y) = self.head();
        let (dx, dy) = self.step();
        self.segments.push_front((x + dx, y + dy));
        self.segments.pop_back();
    }

    fn leave_trace(&mut self, color: Rgb) {
        if self.head_is_visible() {
            self.trace.insert(self.head(), color);
        }
    }
}

pub type SharedBody = Arc<Mutex<Body>>;

/// Everything here is the same for all snakes.
pub struct Playground {
    pub background: Rgb,
    pub pen_color: Rgb,
    pub dim: f64,
    pub auto_repaint: bool,
    /// Single pixels below all traces and snakes, which stay forever
    dots: Option<HashMap<Position, Rgb>>,
    /// The last one is on top.
    snakes: Vec<SharedBody>,
}

impl Playground {
    pub const fn new() -> Self {
        Self {
            background: Rgb::BLACK,
            pen_color: Rgb(0, 0, 255),
            dim: 1.0,
            auto_repaint: true,
            dots: None,
            snakes: Vec::new(),
        }
    }

    /// Adds a snake, or brings it to the top if it is already there.
    pub fn put_on_top(&mut self, snake: &SharedBody) {
        self.snakes.retain(|other| !Arc::ptr_eq(other, snake));
        self.snakes.push(Arc::clone(snake));
    }

    /// Moves a snake by one step.
    pub fn advance(&mut self, snake: &SharedBody) {
        self.put_on_top(snake);
        let mut body = lock(snake);
        body.advance();
        if body.pen_down {
            body.leave_trace(self.pen_color);
        }
    }

    pub fn move_to(&mut self, snake: &SharedBody, position: Position) {
        self.put_on_top(snake);
        let mut body = lock(snake);
        body.move_to(position);
        if body.pen_down {
            body.leave_trace(self.pen_color);
        }
    }

    pub fn lower_pen(&mut self, snake: &SharedBody) {
        let mut body = lock(snake);
        body.pen_down = true;
        body.leave_trace(self.pen_color);
    }

    /// Removes the trace of a snake, except below its head if it is still drawing.
    pub fn clean(&mut self, snake: &SharedBody) {
        let mut body = lock(snake);
        body.trace.clear();
        if body.pen_down {
            body.leave_trace(self.pen_color);
        }
    }

    pub fn dot(&mut self, position: Position, color: Rgb) {
        self.dots.get_or_insert_default().insert(position, color);
    }

    pub fn frame(&self) -> Frame {
        let mut pixels = self.dots.clone().unwrap_or_default();
        for snake in &self.snakes {
            let snake = lock(snake);
            pixels.extend(&snake.trace);
            if !snake.hidden {
                let tail = snake.segments.iter().skip(1);
                pixels.extend(tail.map(|segment| (*segment, snake.tail_color)));
                pixels.insert(snake.head(), snake.head_color);
            }
        }
        Frame::from_fn(|x, y| {
            let color = pixels.get(&(x as i64, y as i64));
            color.unwrap_or(&self.background).on_led(self.dim)
        })
    }
}

fn whole_degrees(angle: f64) -> i64 {
    // Large angles would not fit.
    (angle.trunc() % 360.0) as i64
}

pub fn is_visible((x, y): Position) -> bool {
    let size = 0..Frame::SIZE as i64;
    size.contains(&x) && size.contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: Rgb = Rgb(128, 0, 0);
    const TAIL: Rgb = Rgb(0, 100, 0);
    const TRACE: Rgb = Rgb(0, 0, 128);

    fn snake(position: (i32, i32), heading: f64, size: i32) -> SharedBody {
        let mut body = Body::default();
        body.place(position, heading, size);
        Arc::new(Mutex::new(body))
    }

    #[test]
    fn moves_grows_and_leaves_a_trace() {
        let mut playground = Playground::new();
        let snake = snake((1, 4), 90.0, 2);
        playground.put_on_top(&snake);
        playground.lower_pen(&snake);
        playground.advance(&snake);
        lock(&snake).turn(-90.0);
        lock(&snake).grow();
        assert_eq!(lock(&snake).len(), 3);
        playground.advance(&snake);

        let body = lock(&snake).clone();
        assert_eq!(body.head(), (2, 3));
        assert_eq!(body.heading(), 0);
        assert_eq!(body.segments, [(2, 3), (2, 4), (1, 4)]);
        let frame = playground.frame();
        assert_eq!(frame.get(2, 3), HEAD);
        assert_eq!(frame.get(1, 4), TAIL);
        lock(&snake).hidden = true;
        assert_eq!(playground.frame().get(1, 4), TRACE);
        playground.clean(&snake);
        assert_eq!(playground.frame().get(1, 4), Rgb::BLACK);
        assert_eq!(playground.frame().get(2, 3), TRACE);
    }

    #[test]
    fn dots_are_below_everything_and_stay() {
        let mut playground = Playground::new();
        let snake = snake((1, 4), 0.0, 1);
        playground.dot((1, 4), Rgb::WHITE);
        playground.put_on_top(&snake);
        assert_eq!(playground.frame().get(1, 4), HEAD);
        playground.move_to(&snake, (5, 5));
        playground.clean(&snake);
        assert_eq!(playground.frame().get(1, 4), Rgb::WHITE.on_led(1.0));
    }

    #[test]
    fn the_last_one_that_moved_is_on_top() {
        let mut playground = Playground::new();
        let first = snake((3, 3), 0.0, 1);
        let second = snake((3, 3), 0.0, 1);
        lock(&second).head_color = Rgb::WHITE;
        playground.put_on_top(&first);
        playground.put_on_top(&second);
        assert!(lock(&first).touches(&lock(&second)));
        assert_eq!(playground.frame().get(3, 3), Rgb::WHITE.on_led(1.0));
        playground.move_to(&first, (3, 3));
        assert_eq!(playground.frame().get(3, 3), HEAD);
    }

    #[test]
    fn headings_are_exact_but_steps_have_8_directions() {
        let mut body = Body::default();
        for (angle, expected, step) in [
            (22.9, 22, (0, -1)),
            (23.0, 23, (1, -1)),
            (-90.0, 270, (-1, 0)),
            (338.0, 338, (0, -1)),
            (360.0 * 1e9 + 45.0, 45, (1, -1)),
        ] {
            body.set_heading(angle);
            assert_eq!(body.heading(), expected);
            assert_eq!(body.step(), step);
        }
        body.set_heading(0.0);
        body.turn(30.9);
        body.turn(30.0);
        assert_eq!(body.heading(), 60);
    }

    #[test]
    fn notices_bites_and_the_edge() {
        let mut body = Body::default();
        body.place((0, 0), 0.0, 5);
        assert!(!body.bites_itself());
        for _ in 0..4 {
            body.turn(90.0);
            body.advance();
        }
        assert!(body.bites_itself());
        body.move_to((-1, 0));
        assert!(!body.head_is_visible());
        body.shorten();
        assert_eq!(body.len(), 4);
    }
}
