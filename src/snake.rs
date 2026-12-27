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

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub name: String,
    /// In steps of 45 degrees
    heading: i64,
    /// The head comes first. There is always one.
    segments: VecDeque<Position>,
    pub head_color: Rgb,
    pub tail_color: Rgb,
    pub pen_color: Rgb,
    pub speed: i32,
    pub hidden: bool,
    pub pen_down: bool,
    growth: u32,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            name: "Monty".to_owned(),
            heading: 0,
            segments: VecDeque::from([(1, 4)]),
            head_color: Rgb(100, 0, 5),
            tail_color: Rgb(0, 70, 5),
            pen_color: Rgb(0, 0, 30),
            speed: 50,
            hidden: false,
            pen_down: false,
            growth: 0,
        }
    }
}

impl Body {
    /// Places the snake in a straight line behind its head.
    pub fn place(&mut self, (x, y): (i32, i32), heading: f64, size: u32) {
        self.heading = turns(heading).rem_euclid(8);
        let (dx, dy) = self.step();
        let segment = |i| (i64::from(x) - i * dx, i64::from(y) - i * dy);
        self.segments = (0..i64::from(size.max(1))).map(segment).collect();
        self.growth = 0;
    }

    fn step(&self) -> Position {
        STEPS[self.heading as usize]
    }

    pub fn turn(&mut self, angle: f64) {
        self.heading = (self.heading + turns(angle)).rem_euclid(8);
    }

    pub fn heading(&self) -> i64 {
        self.heading * 45
    }

    pub fn set_heading(&mut self, angle: f64) {
        self.heading = turns(angle).rem_euclid(8);
    }

    pub fn head(&self) -> Position {
        self.segments[0]
    }

    pub fn move_to(&mut self, (x, y): (i32, i32)) {
        let (old_x, old_y) = self.head();
        for segment in &mut self.segments {
            segment.0 += i64::from(x) - old_x;
            segment.1 += i64::from(y) - old_y;
        }
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Adds a segment, which appears with the next step.
    pub fn grow(&mut self) {
        self.growth += 1;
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
        if self.growth > 0 {
            self.growth -= 1;
        } else {
            self.segments.pop_back();
        }
    }
}

pub type SharedBody = Arc<Mutex<Body>>;

pub struct Playground {
    pub background: Rgb,
    traces: Option<HashMap<Position, Rgb>>,
    /// The last one is on top.
    snakes: Vec<SharedBody>,
    pub dim: f64,
    pub auto_repaint: bool,
}

impl Playground {
    pub const fn new() -> Self {
        Self {
            background: Rgb::BLACK,
            traces: None,
            snakes: Vec::new(),
            dim: 1.0,
            auto_repaint: true,
        }
    }

    pub fn add(&mut self, snake: SharedBody) {
        self.snakes.push(snake);
    }

    pub fn remove(&mut self, snake: &SharedBody) -> bool {
        let count = self.snakes.len();
        self.snakes.retain(|other| !Arc::ptr_eq(other, snake));
        self.snakes.len() < count
    }

    /// Moves a snake by one step.
    pub fn advance(&mut self, snake: &SharedBody) {
        if self.remove(snake) {
            // The snake that moved last is on top.
            self.add(Arc::clone(snake));
        }
        let mut body = lock(snake);
        if body.pen_down {
            self.color(body.head(), body.pen_color);
        }
        body.advance();
    }

    /// Colors the background at a position.
    pub fn color(&mut self, position: Position, color: Rgb) {
        self.traces.get_or_insert_default().insert(position, color);
    }

    /// Removes everything from the background.
    pub fn clean(&mut self) {
        self.traces = None;
    }

    pub fn frame(&self) -> Frame {
        let mut pixels = self.traces.clone().unwrap_or_default();
        for snake in &self.snakes {
            let snake = lock(snake);
            if !snake.hidden {
                let tail = snake.segments.iter().skip(1);
                pixels.extend(tail.map(|segment| (*segment, snake.tail_color)));
                pixels.insert(snake.head(), snake.head_color);
            }
        }
        Frame::from_fn(|x, y| {
            let color = pixels.get(&(x as i64, y as i64));
            color.unwrap_or(&self.background).reduced(self.dim)
        })
    }
}

fn turns(angle: f64) -> i64 {
    // Large angles would lose their precision in the conversion.
    (angle % 360.0 / 45.0).round_ties_even() as i64
}

fn is_visible((x, y): Position) -> bool {
    let size = 0..Frame::SIZE as i64;
    size.contains(&x) && size.contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: Rgb = Rgb(100, 0, 5);
    const TAIL: Rgb = Rgb(0, 70, 5);
    const TRACE: Rgb = Rgb(0, 0, 30);

    fn snake(position: (i32, i32), heading: f64, size: u32) -> SharedBody {
        let mut body = Body::default();
        body.place(position, heading, size);
        Arc::new(Mutex::new(body))
    }

    #[test]
    fn moves_grows_and_leaves_a_trace() {
        let mut playground = Playground::new();
        let snake = snake((1, 4), 90.0, 2);
        playground.add(Arc::clone(&snake));
        lock(&snake).pen_down = true;
        playground.advance(&snake);
        lock(&snake).turn(-90.0);
        lock(&snake).grow();
        playground.advance(&snake);

        let body = lock(&snake).clone();
        assert_eq!(body.head(), (2, 3));
        assert_eq!(body.heading(), 0);
        assert_eq!(body.segments, [(2, 3), (2, 4), (1, 4)]);
        let frame = playground.frame();
        assert_eq!(frame.get(2, 3), HEAD);
        assert_eq!(frame.get(1, 4), TAIL);
        playground.remove(&snake);
        assert_eq!(playground.frame().get(1, 4), TRACE);
        playground.clean();
        assert_eq!(playground.frame(), Frame::black());
    }

    #[test]
    fn the_last_one_that_moved_is_on_top() {
        let mut playground = Playground::new();
        let first = snake((3, 3), 0.0, 1);
        let second = snake((3, 3), 0.0, 1);
        lock(&second).head_color = Rgb::WHITE;
        playground.add(Arc::clone(&first));
        playground.add(Arc::clone(&second));
        assert!(lock(&first).touches(&lock(&second)));
        assert_eq!(playground.frame().get(3, 3), Rgb::WHITE);
        lock(&first).move_to((3, 4));
        playground.advance(&first);
        assert_eq!(playground.frame().get(3, 3), HEAD);
    }

    #[test]
    fn angles_are_rounded_to_45_degrees() {
        let mut body = Body::default();
        for (angle, expected) in [(50.0, 45), (-90.0, 270), (360.0 * 1e9 + 45.0, 45)] {
            body.set_heading(angle);
            assert_eq!(body.heading(), expected);
        }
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
