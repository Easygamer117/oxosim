use std::sync::{Arc, Mutex};

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use super::args::{
    Color, ColorArg, DimFactor, Truth, add_colors, base_colors, color, point, sleep,
};
use super::random::Bag;
use crate::device::Rgb;
use crate::simulator;
use crate::snake::{Body, Playground, SharedBody};
use crate::sync::lock;

const RED: Rgb = Rgb(255, 0, 0);
const GREEN: Rgb = Rgb(0, 255, 0);
const BLUE: Rgb = Rgb(0, 0, 255);

static PLAYGROUND: Mutex<Playground> = Mutex::new(Playground::new());
static COLORS: Bag<Rgb> = Bag::new(|| base_colors(RED, GREEN, BLUE).to_vec());
/// The snake that the functions of the module refer to
static CURRENT: Mutex<Option<SharedBody>> = Mutex::new(None);

/// Moves snakes over the 8x8 LED matrix, similar to turtle graphics.
#[pymodule(submodule)]
pub mod oxosnake {
    use super::*;

    #[pymodule_export]
    use super::super::oxocard::{getRandomPos, intToRGB, rgbToInt};
    #[pymodule_export]
    use super::{
        Snake, clean, dim, dispose, dot, enableRepaint, forward, getHeading, getName, getPos,
        getRandomColor, getSize, getX, getY, growTail, headInPlayground, hide, inPlayground,
        intersect, isHidden, isInTouch, left, makeSnake, penDown, penUp, reduceBrightness, repaint,
        right, setBgColor, setHeadColor, setHeading, setName, setPenColor, setPos, setSpeed,
        setTailColor, shortenTail, show, spot,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module, RED, GREEN, BLUE)
    }
}

/// Changes the playground, and shows it if this should happen automatically.
fn draw(py: Python<'_>, change: impl FnOnce(&mut Playground)) -> PyResult<()> {
    let mut playground = lock(&PLAYGROUND);
    change(&mut playground);
    let frame = playground.auto_repaint.then(|| playground.frame());
    drop(playground);
    if let Some(frame) = frame {
        simulator::device(py)?.show(frame);
    }
    Ok(())
}

fn change(py: Python<'_>, snake: &SharedBody, change: impl FnOnce(&mut Body)) -> PyResult<()> {
    draw(py, |_| change(&mut lock(snake)))
}

fn advance(py: Python<'_>, snake: &SharedBody, steps: i32) -> PyResult<()> {
    let pause = || {
        // A speed of 50 is about 3 steps per second, 100 is about 20.
        let speed = lock(snake).speed;
        sleep(py, f64::from(110_i32.saturating_sub(speed).max(0)) * 0.005)
    };
    for _ in 0..steps {
        draw(py, |playground| playground.advance(snake))?;
        if lock(&PLAYGROUND).auto_repaint {
            pause()?;
        }
    }
    if !lock(&PLAYGROUND).auto_repaint {
        pause()?;
    }
    Ok(())
}

fn head(snake: &SharedBody) -> (i64, i64) {
    lock(snake).head()
}

fn color_head(py: Python<'_>, snake: &SharedBody, color: Rgb) -> PyResult<()> {
    draw(py, |playground| playground.color(head(snake), color))
}

struct Options {
    name: String,
    size: u32,
    pos: (i32, i32),
    head_color: Rgb,
    tail_color: Rgb,
    pen_color: Rgb,
    background: Rgb,
    heading: f64,
    speed: i32,
    hidden: bool,
    pen_down: bool,
    dim: f64,
}

fn checked_size(size: i32) -> PyResult<u32> {
    match u32::try_from(size) {
        Ok(size) if size > 0 => Ok(size),
        _ => Err(PyValueError::new_err("a snake needs at least a head")),
    }
}

fn create(py: Python<'_>, snake: &SharedBody, options: Options) -> PyResult<()> {
    {
        let mut body = lock(snake);
        body.name = options.name;
        body.head_color = options.head_color;
        body.tail_color = options.tail_color;
        body.pen_color = options.pen_color;
        body.speed = options.speed;
        body.hidden = options.hidden;
        body.pen_down = options.pen_down;
        body.place(options.pos, options.heading, options.size);
    }
    draw(py, |playground| {
        playground.remove(snake);
        playground.add(Arc::clone(snake));
        playground.background = options.background;
        playground.dim = options.dim;
    })
}

#[pyclass(frozen, subclass, dict, module = "oxosnake")]
pub struct Snake(SharedBody);

#[pymethods]
impl Snake {
    /// Subclasses can have other arguments, so only `__init__` looks at them.
    #[new]
    #[pyo3(signature = (*_args, **_kwargs))]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> Self {
        Self(Arc::default())
    }

    #[pyo3(signature = (
        name = "Monty".to_owned(),
        size = 4,
        pos = (1, 4),
        headColor = ColorArg(Rgb(100, 0, 5)),
        tailColor = ColorArg(Rgb(0, 70, 5)),
        penColor = ColorArg(Rgb(0, 0, 30)),
        bgColor = ColorArg(Rgb::BLACK),
        heading = 0.0,
        speed = 50,
        hidden = Truth(false),
        penDown = Truth(false),
        dim = DimFactor(1.0),
    ))]
    fn __init__(
        slf: &Bound<'_, Self>,
        name: String,
        size: i32,
        pos: (i32, i32),
        headColor: ColorArg,
        tailColor: ColorArg,
        penColor: ColorArg,
        bgColor: ColorArg,
        heading: f64,
        speed: i32,
        hidden: Truth,
        penDown: Truth,
        dim: DimFactor,
    ) -> PyResult<()> {
        let options = Options {
            name,
            size: checked_size(size)?,
            pos,
            head_color: headColor.0,
            tail_color: tailColor.0,
            pen_color: penColor.0,
            background: bgColor.0,
            heading,
            speed,
            hidden: hidden.0,
            pen_down: penDown.0,
            dim: dim.0,
        };
        create(slf.py(), &slf.get().0, options)
    }

    #[pyo3(signature = (steps = 1))]
    fn forward(&self, py: Python<'_>, steps: i32) -> PyResult<()> {
        advance(py, &self.0, steps)
    }

    /// Turns counterclockwise, in steps of 45 degrees.
    fn left(&self, angle: f64) {
        lock(&self.0).turn(-angle);
    }

    /// Turns clockwise, in steps of 45 degrees.
    fn right(&self, angle: f64) {
        lock(&self.0).turn(angle);
    }

    /// Returns the direction in degrees clockwise from north.
    fn getHeading(&self) -> i64 {
        lock(&self.0).heading()
    }

    /// Sets the direction in degrees clockwise from north.
    fn setHeading(&self, dir: f64) {
        lock(&self.0).set_heading(dir);
    }

    fn getName(&self) -> String {
        lock(&self.0).name.clone()
    }

    fn setName(&self, name: String) {
        lock(&self.0).name = name;
    }

    fn setSpeed(&self, speed: i32) {
        lock(&self.0).speed = speed;
    }

    fn getX(&self) -> i64 {
        head(&self.0).0
    }

    fn getY(&self) -> i64 {
        head(&self.0).1
    }

    fn getPos(&self) -> (i64, i64) {
        head(&self.0)
    }

    /// Moves the whole snake, with the head at `x, y` or at a point.
    #[pyo3(signature = (x, y = None))]
    fn setPos(&self, py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
        let position = point(x, y)?;
        change(py, &self.0, |snake| snake.move_to(position))
    }

    fn penDown(&self) {
        lock(&self.0).pen_down = true;
    }

    fn penUp(&self) {
        lock(&self.0).pen_down = false;
    }

    fn show(&self, py: Python<'_>) -> PyResult<()> {
        change(py, &self.0, |snake| snake.hidden = false)
    }

    /// Makes the snake invisible. It can still move and leave a trace.
    fn hide(&self, py: Python<'_>) -> PyResult<()> {
        change(py, &self.0, |snake| snake.hidden = true)
    }

    fn isHidden(&self) -> bool {
        lock(&self.0).hidden
    }

    /// Returns the length including the head.
    fn getSize(&self) -> usize {
        lock(&self.0).len()
    }

    #[pyo3(signature = (r, g = None, b = None))]
    fn setHeadColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        change(py, &self.0, |snake| snake.head_color = color)
    }

    #[pyo3(signature = (r, g = None, b = None))]
    fn setTailColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        change(py, &self.0, |snake| snake.tail_color = color)
    }

    #[pyo3(signature = (r, g = None, b = None))]
    fn setPenColor(&self, r: &Bound<'_, PyAny>, g: Option<i64>, b: Option<i64>) -> PyResult<()> {
        let color = color(r, g, b)?;
        lock(&self.0).pen_color = color;
        Ok(())
    }

    /// Removes the last segment, but never the head.
    fn shortenTail(&self, py: Python<'_>) -> PyResult<()> {
        change(py, &self.0, Body::shorten)
    }

    /// Adds a segment, which appears with the next step.
    fn growTail(&self) {
        lock(&self.0).grow();
    }

    /// Returns whether the head is on the tail.
    fn intersect(&self) -> bool {
        lock(&self.0).bites_itself()
    }

    fn inPlayground(&self) -> bool {
        lock(&self.0).is_visible()
    }

    fn headInPlayground(&self) -> bool {
        lock(&self.0).head_is_visible()
    }

    /// Colors the background below the head.
    #[pyo3(signature = (r, g = None, b = None))]
    fn spot(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        color_head(py, &self.0, color(r, g, b)?)
    }

    fn dispose(&self) {
        lock(&PLAYGROUND).remove(&self.0);
    }
}

/// Divides all components by `r`, keeping those above 0 at least at 1.
#[pyfunction]
fn reduceBrightness(color: ColorArg, r: f64) -> PyResult<Color> {
    super::oxocard::reduce(color, r)
}

/// Returns a random color. All are used before one repeats.
#[pyfunction]
fn getRandomColor(py: Python<'_>) -> PyResult<Color> {
    COLORS.take(py).map(Color::from)
}

#[pyfunction]
#[pyo3(signature = (r, g = None, b = None))]
fn setBgColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    let color = color(r, g, b)?;
    draw(py, |playground| playground.background = color)
}

/// Colors a pixel of the background.
#[pyfunction]
#[pyo3(signature = (x, y, r, g = None, b = None))]
fn dot(
    py: Python<'_>,
    x: i32,
    y: i32,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    let color = color(r, g, b)?;
    draw(py, |playground| {
        playground.color((x.into(), y.into()), color)
    })
}

/// Removes all traces, but not the snakes.
#[pyfunction]
fn clean(py: Python<'_>) -> PyResult<()> {
    draw(py, Playground::clean)
}

/// Divides the brightness of everything that is shown.
#[pyfunction]
fn dim(py: Python<'_>, dimFactor: DimFactor) -> PyResult<()> {
    draw(py, |playground| playground.dim = dimFactor.0)
}

/// Turns automatic rendering after each step on or off.
#[pyfunction]
fn enableRepaint(enable: Truth) {
    lock(&PLAYGROUND).auto_repaint = enable.0;
}

#[pyfunction]
fn repaint(py: Python<'_>) -> PyResult<()> {
    let frame = lock(&PLAYGROUND).frame();
    simulator::device(py)?.show(frame);
    Ok(())
}

#[pyfunction]
fn isInTouch(snake1: &Bound<'_, Snake>, snake2: &Bound<'_, Snake>) -> bool {
    // One after the other, because both can be the same.
    let snake1 = lock(&snake1.get().0).clone();
    snake1.touches(&lock(&snake2.get().0))
}

/// Creates the snake that all functions of this module refer to.
#[pyfunction]
#[pyo3(
    signature = (
        name = "Monty".to_owned(),
        size = 4,
        pos = (1, 4),
        headColor = ColorArg(RED),
        tailColor = ColorArg(Rgb(0, 200, 0)),
        penColor = ColorArg(BLUE),
        bgColor = ColorArg(Rgb::BLACK),
        heading = 0.0,
        speed = 50,
        hidden = Truth(false),
        penDown = Truth(false),
        dim = DimFactor(1.0),
    ),
    text_signature = "(name='Monty', size=4, pos=(1, 4), headColor=(255, 0, 0), \
        tailColor=(0, 200, 0), penColor=(0, 0, 255), bgColor=(0, 0, 0), heading=0.0, \
        speed=50, hidden=False, penDown=False, dim=1.0)"
)]
fn makeSnake(
    py: Python<'_>,
    name: String,
    size: i32,
    pos: (i32, i32),
    headColor: ColorArg,
    tailColor: ColorArg,
    penColor: ColorArg,
    bgColor: ColorArg,
    heading: f64,
    speed: i32,
    hidden: Truth,
    penDown: Truth,
    dim: DimFactor,
) -> PyResult<()> {
    let options = Options {
        name,
        size: checked_size(size)?,
        pos,
        head_color: headColor.0,
        tail_color: tailColor.0,
        pen_color: penColor.0,
        background: bgColor.0,
        heading,
        speed,
        hidden: hidden.0,
        pen_down: penDown.0,
        dim: dim.0,
    };
    // There is only one, so a new one takes the place of the old one.
    let snake = Arc::clone(lock(&CURRENT).get_or_insert_default());
    create(py, &snake, options)
}

fn current() -> PyResult<SharedBody> {
    let current = lock(&CURRENT).clone();
    current.ok_or_else(|| PyRuntimeError::new_err("there is no snake yet, call makeSnake() first"))
}

#[pyfunction]
#[pyo3(signature = (steps = 1))]
fn forward(py: Python<'_>, steps: i32) -> PyResult<()> {
    advance(py, &current()?, steps)
}

fn with_current<T>(action: impl FnOnce(&mut Body) -> T) -> PyResult<T> {
    let snake = current()?;
    Ok(action(&mut lock(&snake)))
}

/// Turns counterclockwise, in steps of 45 degrees.
#[pyfunction]
fn left(angle: f64) -> PyResult<()> {
    with_current(|snake| snake.turn(-angle))
}

/// Turns clockwise, in steps of 45 degrees.
#[pyfunction]
fn right(angle: f64) -> PyResult<()> {
    with_current(|snake| snake.turn(angle))
}

/// Returns the direction in degrees clockwise from north.
#[pyfunction]
fn getHeading() -> PyResult<i64> {
    with_current(|snake| snake.heading())
}

/// Sets the direction in degrees clockwise from north.
#[pyfunction]
fn setHeading(dir: f64) -> PyResult<()> {
    with_current(|snake| snake.set_heading(dir))
}

#[pyfunction]
fn getName() -> PyResult<String> {
    with_current(|snake| snake.name.clone())
}

#[pyfunction]
fn setName(name: String) -> PyResult<()> {
    with_current(|snake| snake.name = name)
}

#[pyfunction]
fn setSpeed(speed: i32) -> PyResult<()> {
    with_current(|snake| snake.speed = speed)
}

#[pyfunction]
fn getX() -> PyResult<i64> {
    Ok(head(&current()?).0)
}

#[pyfunction]
fn getY() -> PyResult<i64> {
    Ok(head(&current()?).1)
}

#[pyfunction]
fn getPos() -> PyResult<(i64, i64)> {
    Ok(head(&current()?))
}

/// Moves the whole snake, with the head at `x, y` or at a point.
#[pyfunction]
#[pyo3(signature = (x, y = None))]
fn setPos(py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
    let position = point(x, y)?;
    change(py, &current()?, |snake| snake.move_to(position))
}

#[pyfunction]
fn penDown() -> PyResult<()> {
    with_current(|snake| snake.pen_down = true)
}

#[pyfunction]
fn penUp() -> PyResult<()> {
    with_current(|snake| snake.pen_down = false)
}

#[pyfunction]
fn show(py: Python<'_>) -> PyResult<()> {
    change(py, &current()?, |snake| snake.hidden = false)
}

/// Makes the snake invisible. It can still move and leave a trace.
#[pyfunction]
fn hide(py: Python<'_>) -> PyResult<()> {
    change(py, &current()?, |snake| snake.hidden = true)
}

#[pyfunction]
fn isHidden() -> PyResult<bool> {
    with_current(|snake| snake.hidden)
}

/// Returns the length including the head.
#[pyfunction]
fn getSize() -> PyResult<usize> {
    with_current(|snake| snake.len())
}

#[pyfunction]
#[pyo3(signature = (r, g = None, b = None))]
fn setHeadColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    let color = color(r, g, b)?;
    change(py, &current()?, |snake| snake.head_color = color)
}

#[pyfunction]
#[pyo3(signature = (r, g = None, b = None))]
fn setTailColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    let color = color(r, g, b)?;
    change(py, &current()?, |snake| snake.tail_color = color)
}

#[pyfunction]
#[pyo3(signature = (r, g = None, b = None))]
fn setPenColor(r: &Bound<'_, PyAny>, g: Option<i64>, b: Option<i64>) -> PyResult<()> {
    let color = color(r, g, b)?;
    with_current(|snake| snake.pen_color = color)
}

/// Removes the last segment, but never the head.
#[pyfunction]
fn shortenTail(py: Python<'_>) -> PyResult<()> {
    change(py, &current()?, Body::shorten)
}

/// Adds a segment, which appears with the next step.
#[pyfunction]
fn growTail() -> PyResult<()> {
    with_current(|snake| snake.grow())
}

/// Returns whether the head is on the tail.
#[pyfunction]
fn intersect() -> PyResult<bool> {
    with_current(|snake| snake.bites_itself())
}

#[pyfunction]
fn inPlayground() -> PyResult<bool> {
    with_current(|snake| snake.is_visible())
}

#[pyfunction]
fn headInPlayground() -> PyResult<bool> {
    with_current(|snake| snake.head_is_visible())
}

/// Colors the background below the head.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None))]
fn spot(py: Python<'_>, r: &Bound<'_, PyAny>, g: Option<i64>, b: Option<i64>) -> PyResult<()> {
    color_head(py, &current()?, color(r, g, b)?)
}

#[pyfunction]
fn dispose() -> PyResult<()> {
    lock(&PLAYGROUND).remove(&current()?);
    Ok(())
}
