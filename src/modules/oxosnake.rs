use std::sync::{Arc, Mutex};

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

use super::args::{Color, ColorArg, SHORT_PAUSE, Truth, add_colors, color, point, sleep};
use super::oxocard;
use crate::device::Rgb;
use crate::simulator;
use crate::snake::{Body, Playground, SharedBody, is_visible};
use crate::sync::lock;

static PLAYGROUND: Mutex<Playground> = Mutex::new(Playground::new());
/// The snake that the functions of the module refer to
static CURRENT: Mutex<Option<Snake>> = Mutex::new(None);

/// Moves snakes over the 8x8 LEDs of the Oxocard, similar to turtle graphics.
///
/// Simulates the module `oxosnake` 1.29 of TigerJython4Kids.
#[pymodule(submodule)]
pub mod oxosnake {
    use super::*;

    #[pymodule_export]
    use super::super::oxocard::{
        dispose, getRandomColor, getRandomPos, intToRGB, reduceBrightness, rgbToInt,
    };
    #[pymodule_export]
    use super::{
        Snake, clean, dim, dot, enableRepaint, forward, getHeading, getName, getPos, getSize, getX,
        getY, growTail, headInPlayground, hidden, hide, inPlayground, inTouch, intersect, isHidden,
        isInTouch, left, makeSnake, penDown, penUp, repaint, right, setBgColor, setHeadColor,
        setHeading, setName, setPenColor, setPos, setSpeed, setTailColor, setX, setY, shortenTail,
        show, spot,
    };

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        add_colors(module)
    }
}

/// Changes the playground, and shows it if this should happen automatically.
fn draw(py: Python<'_>, change: impl FnOnce(&mut Playground)) -> PyResult<()> {
    let mut playground = lock(&PLAYGROUND);
    change(&mut playground);
    let auto_repaint = playground.auto_repaint;
    drop(playground);
    if auto_repaint { repaint(py) } else { Ok(()) }
}

fn draw_dot(py: Python<'_>, position: (i64, i64), color: Rgb) -> PyResult<()> {
    if is_visible(position) {
        draw(py, |playground| playground.dot(position, color))
    } else {
        Ok(())
    }
}

/// A snake that moves over the LEDs.
#[pyclass(frozen, subclass, dict, module = "oxosnake")]
#[derive(Clone)]
pub struct Snake(SharedBody);

impl Snake {
    fn change(&self, py: Python<'_>, change: impl FnOnce(&mut Body)) -> PyResult<()> {
        draw(py, |_| change(&mut lock(&self.0)))
    }

    fn turn(&self, angle: f64) {
        lock(&PLAYGROUND).put_on_top(&self.0);
        lock(&self.0).turn(angle);
    }

    /// The snake waits before it moves, but only once if nothing gets shown.
    fn wait(&self, py: Python<'_>) -> PyResult<()> {
        let speed = lock(&self.0).speed;
        if speed < 100 {
            sleep(py, 1.0 - f64::from(speed) * 0.01)
        } else {
            Ok(())
        }
    }
}

#[pymethods]
impl Snake {
    /// Subclasses can have other arguments, so only `__init__` looks at them.
    #[new]
    #[pyo3(
        signature = (*_args, **_kwargs),
        text_signature = "(*, name='Monty', size=4, pos=(1, 4), headColor=(255, 0, 0), \
            tailColor=(0, 200, 0), traceColor=(0, 0, 255), bgColor=(0, 0, 0), heading=0.0, \
            speed=50, hidden=False, penDown=False, dim=1.0)"
    )]
    fn new(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) -> Self {
        Self(Arc::default())
    }

    /// What all snakes have in common only changes if there is an argument for it.
    #[pyo3(signature = (
        *,
        name = "Monty".to_owned(),
        size = 4,
        pos = None,
        headColor = None,
        tailColor = None,
        traceColor = None,
        bgColor = None,
        heading = 0.0,
        speed = 50,
        hidden = Truth(false),
        penDown = Truth(false),
        dim = None,
        **unknown,
    ))]
    fn __init__(
        slf: &Bound<'_, Self>,
        name: String,
        size: i32,
        pos: Option<&Bound<'_, PyAny>>,
        headColor: Option<ColorArg>,
        tailColor: Option<ColorArg>,
        traceColor: Option<ColorArg>,
        bgColor: Option<ColorArg>,
        heading: f64,
        speed: i32,
        hidden: Truth,
        penDown: Truth,
        dim: Option<f64>,
        unknown: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        let py = slf.py();
        for name in unknown.into_iter().flatten().map(|(name, _)| name) {
            let message = format!("Illegal named parameter '{name}' ignored");
            py.import("builtins")?.call_method1("print", (message,))?;
        }
        let pos = pos.map_or(Ok((1, 4)), |pos| point(pos, None))?;
        let snake = &slf.get().0;
        {
            let mut body = lock(snake);
            *body = Body::default();
            body.name = name;
            body.speed = speed.clamp(1, 100);
            body.hidden = hidden.0;
            body.pen_down = penDown.0;
            body.place(pos, heading, size);
            if let Some(color) = headColor {
                body.head_color = color.0;
            }
            if let Some(color) = tailColor {
                body.tail_color = color.0;
            }
        }
        draw(py, |playground| {
            playground.put_on_top(snake);
            if let Some(color) = traceColor {
                playground.pen_color = color.0;
            }
            if let Some(color) = bgColor {
                playground.background = color.0;
            }
            if let Some(dim) = dim {
                playground.dim = dim.max(1.0);
            }
        })
    }

    /// Moves the snake forward.
    #[pyo3(signature = (steps = 1, /))]
    fn forward(&self, py: Python<'_>, steps: i32) -> PyResult<()> {
        let is_shown = || lock(&PLAYGROUND).auto_repaint;
        lock(&PLAYGROUND).put_on_top(&self.0);
        if !is_shown() {
            self.wait(py)?;
        }
        for _ in 0..steps {
            if is_shown() {
                self.wait(py)?;
            }
            draw(py, |playground| playground.advance(&self.0))?;
            // Without a pause, nothing else would notice callbacks.
            py.detach(|| ());
            py.check_signals()?;
        }
        Ok(())
    }

    /// Turns the snake to the left.
    fn left(&self, angle: f64) {
        self.turn(-angle);
    }

    /// Turns the snake to the right.
    fn right(&self, angle: f64) {
        self.turn(angle);
    }

    /// Returns the direction of the snake in degrees.
    fn getHeading(&self) -> i64 {
        lock(&self.0).heading()
    }

    /// Sets the direction of the snake.
    fn setHeading(&self, dir: f64) {
        lock(&self.0).set_heading(dir);
    }

    /// Returns the name of the snake.
    fn getName(&self) -> String {
        lock(&self.0).name.clone()
    }

    /// Gives the snake a name.
    fn setName(&self, name: String) {
        lock(&self.0).name = name;
    }

    /// Sets how fast the snake moves.
    fn setSpeed(&self, speed: i32) {
        lock(&self.0).speed = speed;
    }

    /// Returns the column of the head.
    fn getX(&self) -> i64 {
        self.getPos().0
    }

    /// Returns the row of the head.
    fn getY(&self) -> i64 {
        self.getPos().1
    }

    /// Returns the position of the head as `(x, y)`.
    fn getPos(&self) -> (i64, i64) {
        lock(&self.0).head()
    }

    /// Moves the whole snake sideways, with the head in a column.
    fn setX(&self, py: Python<'_>, x: i32) -> PyResult<()> {
        let position = (x.into(), self.getY());
        draw(py, |playground| playground.move_to(&self.0, position))
    }

    /// Moves the whole snake up or down, with the head in a row.
    fn setY(&self, py: Python<'_>, y: i32) -> PyResult<()> {
        let position = (self.getX(), y.into());
        draw(py, |playground| playground.move_to(&self.0, position))
    }

    /// Moves the whole snake to another position, without steps in between.
    #[pyo3(signature = (x, y = None, /))]
    fn setPos(&self, py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
        let (x, y) = point(x, y)?;
        let position = (x.into(), y.into());
        draw(py, |playground| playground.move_to(&self.0, position))
    }

    /// Lets the snake leave a trace from now on.
    fn penDown(&self) {
        lock(&PLAYGROUND).lower_pen(&self.0);
    }

    /// Stops the trace of the snake.
    fn penUp(&self) {
        lock(&self.0).pen_down = false;
    }

    /// Makes the snake visible again after `hide`.
    fn show(&self, py: Python<'_>) -> PyResult<()> {
        draw(py, |playground| {
            lock(&self.0).hidden = false;
            playground.put_on_top(&self.0);
        })
    }

    /// Makes the snake invisible.
    fn hide(&self, py: Python<'_>) -> PyResult<()> {
        self.change(py, |snake| snake.hidden = true)
    }

    /// Returns whether the snake is invisible.
    fn hidden(&self) -> bool {
        lock(&self.0).hidden
    }

    /// Returns whether the snake is invisible.
    fn isHidden(&self) -> bool {
        self.hidden()
    }

    /// Returns the length of the snake including its head.
    fn getSize(&self) -> usize {
        lock(&self.0).len()
    }

    /// Sets the color of the head.
    #[pyo3(signature = (r, g = None, b = None, /))]
    fn setHeadColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        self.change(py, |snake| snake.head_color = color)
    }

    /// Sets the color of the tail.
    #[pyo3(signature = (r, g = None, b = None, /))]
    fn setTailColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        self.change(py, |snake| snake.tail_color = color)
    }

    /// Sets the color of new traces.
    #[pyo3(signature = (r, g = None, b = None, /))]
    fn setPenColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        draw(py, |playground| playground.pen_color = color)
    }

    /// Sets the color of the background.
    #[pyo3(signature = (r, g = None, b = None, /))]
    fn setBgColor(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        let color = color(r, g, b)?;
        draw(py, |playground| playground.background = color)
    }

    /// Removes the last part of the tail.
    fn shortenTail(&self, py: Python<'_>) -> PyResult<()> {
        if self.getSize() == 1 {
            return Ok(());
        }
        self.change(py, Body::shorten)
    }

    /// Makes the tail one part longer.
    fn growTail(&self) {
        lock(&self.0).grow();
    }

    /// Returns whether the head is on the tail.
    fn intersect(&self) -> bool {
        lock(&self.0).bites_itself()
    }

    /// Returns whether any part of the snake is on the LEDs.
    fn inPlayground(&self) -> bool {
        lock(&self.0).is_visible()
    }

    /// Returns whether the head is on the LEDs.
    fn headInPlayground(&self) -> bool {
        lock(&self.0).head_is_visible()
    }

    /// Sets the color of the background below the head.
    #[pyo3(signature = (r, g = None, b = None, /))]
    fn spot(
        &self,
        py: Python<'_>,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        draw_dot(py, self.getPos(), color(r, g, b)?)
    }

    /// Sets the color of a pixel of the background.
    #[pyo3(signature = (x, y, r, g = None, b = None, /))]
    fn dot(
        &self,
        py: Python<'_>,
        x: i32,
        y: i32,
        r: &Bound<'_, PyAny>,
        g: Option<i64>,
        b: Option<i64>,
    ) -> PyResult<()> {
        draw_dot(py, (x.into(), y.into()), color(r, g, b)?)
    }

    /// Removes the trace of the snake.
    fn clean(&self, py: Python<'_>) -> PyResult<()> {
        draw(py, |playground| playground.clean(&self.0))
    }

    /// Divides the brightness of everything that is shown.
    fn dim(&self, py: Python<'_>, dimFactor: f64) -> PyResult<()> {
        draw(py, |playground| playground.dim = dimFactor.max(1.0))
    }

    /// Turns on or off that every change updates the LEDs.
    #[staticmethod]
    #[pyo3(name = "enableRepaint")]
    fn enable_repaint(enable: Truth) {
        enableRepaint(enable);
    }

    /// Shows the current state of all snakes on the LEDs.
    #[staticmethod]
    #[pyo3(name = "repaint")]
    fn repaint_all(py: Python<'_>) -> PyResult<()> {
        repaint(py)
    }

    /// Converts `(red, green, blue)` to a color number.
    #[staticmethod]
    fn rgbToInt(c: ColorArg) -> u32 {
        oxocard::rgbToInt(c)
    }

    /// Converts a color number to `(red, green, blue)`.
    #[staticmethod]
    fn intToRGB(c: ColorArg) -> Color {
        oxocard::intToRGB(c)
    }

    /// Releases the memory of the module.
    #[staticmethod]
    fn dispose() {}
}

/// Turns on or off that every change updates the LEDs.
#[pyfunction]
fn enableRepaint(enable: Truth) {
    lock(&PLAYGROUND).auto_repaint = enable.0;
}

/// Shows the current state of all snakes on the LEDs.
#[pyfunction]
fn repaint(py: Python<'_>) -> PyResult<()> {
    sleep(py, SHORT_PAUSE)?;
    let frame = lock(&PLAYGROUND).frame();
    simulator::device(py)?.show(frame);
    Ok(())
}

/// Returns whether two snakes overlap.
#[pyfunction]
#[pyo3(signature = (snake1, snake2, /))]
fn inTouch(snake1: &Bound<'_, Snake>, snake2: &Bound<'_, Snake>) -> bool {
    // One after the other, because both can be the same.
    let snake1 = lock(&snake1.get().0).clone();
    let snake2 = lock(&snake2.get().0);
    !snake1.hidden && !snake2.hidden && snake1.touches(&snake2)
}

/// Returns whether two snakes overlap.
#[pyfunction]
#[pyo3(signature = (snake1, snake2, /))]
fn isInTouch(snake1: &Bound<'_, Snake>, snake2: &Bound<'_, Snake>) -> bool {
    inTouch(snake1, snake2)
}

/// Creates the snake that the functions of this module control.
#[pyfunction]
#[pyo3(
    signature = (**kwargs),
    text_signature = "(*, name='Monty', size=4, pos=(1, 4), headColor=(255, 0, 0), \
        tailColor=(0, 200, 0), traceColor=(0, 0, 255), bgColor=(0, 0, 0), heading=0.0, \
        speed=50, hidden=False, penDown=False, dim=1.0)"
)]
fn makeSnake(py: Python<'_>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<()> {
    let snake = py.get_type::<Snake>().call((), kwargs)?;
    let snake = snake.cast_into::<Snake>()?.get().clone();
    // The old one stays where it is.
    *lock(&CURRENT) = Some(snake);
    Ok(())
}

fn current() -> PyResult<Snake> {
    let current = lock(&CURRENT).clone();
    current.ok_or_else(|| PyRuntimeError::new_err("there is no snake yet, call makeSnake() first"))
}

/// Moves the snake forward.
#[pyfunction]
#[pyo3(signature = (steps = 1, /))]
fn forward(py: Python<'_>, steps: i32) -> PyResult<()> {
    current()?.forward(py, steps)
}

/// Turns the snake to the left.
#[pyfunction]
fn left(angle: f64) -> PyResult<()> {
    current().map(|snake| snake.left(angle))
}

/// Turns the snake to the right.
#[pyfunction]
fn right(angle: f64) -> PyResult<()> {
    current().map(|snake| snake.right(angle))
}

/// Returns the direction of the snake in degrees.
#[pyfunction]
fn getHeading() -> PyResult<i64> {
    current().map(|snake| snake.getHeading())
}

/// Sets the direction of the snake.
#[pyfunction]
fn setHeading(dir: f64) -> PyResult<()> {
    current().map(|snake| snake.setHeading(dir))
}

/// Returns the name of the snake.
#[pyfunction]
fn getName() -> PyResult<String> {
    current().map(|snake| snake.getName())
}

/// Gives the snake a name.
#[pyfunction]
fn setName(name: String) -> PyResult<()> {
    current().map(|snake| snake.setName(name))
}

/// Sets how fast the snake moves.
#[pyfunction]
fn setSpeed(speed: i32) -> PyResult<()> {
    current().map(|snake| snake.setSpeed(speed))
}

/// Returns the column of the head.
#[pyfunction]
fn getX() -> PyResult<i64> {
    current().map(|snake| snake.getX())
}

/// Returns the row of the head.
#[pyfunction]
fn getY() -> PyResult<i64> {
    current().map(|snake| snake.getY())
}

/// Returns the position of the head as `(x, y)`.
#[pyfunction]
fn getPos() -> PyResult<(i64, i64)> {
    current().map(|snake| snake.getPos())
}

/// Moves the whole snake sideways, with the head in a column.
#[pyfunction]
fn setX(py: Python<'_>, x: i32) -> PyResult<()> {
    current()?.setX(py, x)
}

/// Moves the whole snake up or down, with the head in a row.
#[pyfunction]
fn setY(py: Python<'_>, y: i32) -> PyResult<()> {
    current()?.setY(py, y)
}

/// Moves the whole snake to another position, without steps in between.
#[pyfunction]
#[pyo3(signature = (x, y = None, /))]
fn setPos(py: Python<'_>, x: &Bound<'_, PyAny>, y: Option<i32>) -> PyResult<()> {
    current()?.setPos(py, x, y)
}

/// Lets the snake leave a trace from now on.
#[pyfunction]
fn penDown() -> PyResult<()> {
    current().map(|snake| snake.penDown())
}

/// Stops the trace of the snake.
#[pyfunction]
fn penUp() -> PyResult<()> {
    current().map(|snake| snake.penUp())
}

/// Makes the snake visible again after `hide`.
#[pyfunction]
fn show(py: Python<'_>) -> PyResult<()> {
    current()?.show(py)
}

/// Makes the snake invisible.
#[pyfunction]
fn hide(py: Python<'_>) -> PyResult<()> {
    current()?.hide(py)
}

/// Returns whether the snake is invisible.
#[pyfunction]
fn hidden() -> PyResult<bool> {
    current().map(|snake| snake.hidden())
}

/// Returns whether the snake is invisible.
#[pyfunction]
fn isHidden() -> PyResult<bool> {
    hidden()
}

/// Returns the length of the snake including its head.
#[pyfunction]
fn getSize() -> PyResult<usize> {
    current().map(|snake| snake.getSize())
}

/// Sets the color of the head.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None, /))]
fn setHeadColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    current()?.setHeadColor(py, r, g, b)
}

/// Sets the color of the tail.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None, /))]
fn setTailColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    current()?.setTailColor(py, r, g, b)
}

/// Sets the color of new traces.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None, /))]
fn setPenColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    current()?.setPenColor(py, r, g, b)
}

/// Sets the color of the background.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None, /))]
fn setBgColor(
    py: Python<'_>,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    current()?.setBgColor(py, r, g, b)
}

/// Removes the last part of the tail.
#[pyfunction]
fn shortenTail(py: Python<'_>) -> PyResult<()> {
    current()?.shortenTail(py)
}

/// Makes the tail one part longer.
#[pyfunction]
fn growTail() -> PyResult<()> {
    current().map(|snake| snake.growTail())
}

/// Returns whether the head is on the tail.
#[pyfunction]
fn intersect() -> PyResult<bool> {
    current().map(|snake| snake.intersect())
}

/// Returns whether any part of the snake is on the LEDs.
#[pyfunction]
fn inPlayground() -> PyResult<bool> {
    current().map(|snake| snake.inPlayground())
}

/// Returns whether the head is on the LEDs.
#[pyfunction]
fn headInPlayground() -> PyResult<bool> {
    current().map(|snake| snake.headInPlayground())
}

/// Sets the color of the background below the head.
#[pyfunction]
#[pyo3(signature = (r, g = None, b = None, /))]
fn spot(py: Python<'_>, r: &Bound<'_, PyAny>, g: Option<i64>, b: Option<i64>) -> PyResult<()> {
    current()?.spot(py, r, g, b)
}

/// Sets the color of a pixel of the background.
#[pyfunction]
#[pyo3(signature = (x, y, r, g = None, b = None, /))]
fn dot(
    py: Python<'_>,
    x: i32,
    y: i32,
    r: &Bound<'_, PyAny>,
    g: Option<i64>,
    b: Option<i64>,
) -> PyResult<()> {
    current()?.dot(py, x, y, r, g, b)
}

/// Removes the trace of the snake.
#[pyfunction]
fn clean(py: Python<'_>) -> PyResult<()> {
    current()?.clean(py)
}

/// Divides the brightness of everything that is shown.
#[pyfunction]
fn dim(py: Python<'_>, dimFactor: f64) -> PyResult<()> {
    current()?.dim(py, dimFactor)
}
