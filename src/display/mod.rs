//! Shows the device below the output of the program, without taking over the
//! whole terminal.

mod backdrop;
mod controls;
pub mod output;
mod view;

use std::io::{self, Write, stdout};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TryRecvError, channel, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{
    self, DisableFocusChange, EnableFocusChange, Event, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    BeginSynchronizedUpdate, EndSynchronizedUpdate, disable_raw_mode, supports_keyboard_enhancement,
};
use ratatui::text::Line;
use ratatui::widgets::Widget;
use ratatui::{DefaultTerminal, Terminal, TerminalOptions, Viewport};

use crate::device::{DEVICE, Device};
use crate::events;
use backdrop::Backdrop;
use controls::{Controls, Reaction};
use output::wrap;
use view::View;

const FRAME_TIME: Duration = Duration::from_millis(16);

/// The program has to wait if it prints more than this between two frames.
const MAX_LINES: usize = 500;

/// How long the program can take to end after the user quits.
const QUIT_TIME: Duration = Duration::from_secs(1);

/// How the program ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Finished,
    Failed,
}

/// Runs in its own thread, because the program can be busy or sleeping.
pub struct Display {
    outcome: Sender<Outcome>,
    thread: JoinHandle<()>,
}

impl Display {
    /// Also returns where to send the lines that the program prints.
    pub fn open() -> io::Result<(Self, SyncSender<String>)> {
        let (outcome, outcomes) = channel();
        let (line, lines) = sync_channel(MAX_LINES);
        let (opened, result) = sync_channel(1);
        let thread = thread::Builder::new()
            .name("oxosim".to_owned())
            .spawn(move || run(&opened, lines, &outcomes))?;
        result
            .recv()
            .unwrap_or_else(|_| Err(io::Error::other("the terminal does not work")))?;
        Ok((Self { outcome, thread }, line))
    }

    /// Shows everything that was printed before and restores the terminal.
    pub fn close(self, outcome: Outcome) {
        // Both fail if the display is already gone.
        let _ = self.outcome.send(outcome);
        let _ = self.thread.join();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Program,
    User,
}

fn run(opened: &SyncSender<io::Result<()>>, lines: Receiver<String>, outcomes: &Receiver<Outcome>) {
    let result = catch_unwind(AssertUnwindSafe(|| show(opened, &lines, outcomes)));
    let status = match result {
        Ok(Ok(End::Program)) => return,
        Ok(Ok(End::User)) => 0,
        Ok(Err(error)) => {
            let message = error.to_string();
            // If it did not even open, the program gets the error.
            if opened.send(Err(error)).is_ok() {
                return;
            }
            eprintln!("oxosim: the display failed: {message}");
            1
        }
        Err(_) => 1,
    };
    events::quit();
    // The program can still print something before it ends.
    let quit = Instant::now();
    while outcomes.try_recv() == Err(TryRecvError::Empty) {
        if quit.elapsed() > QUIT_TIME {
            exit(status);
        }
        if let Ok(line) = lines.recv_timeout(FRAME_TIME) {
            let _ = writeln!(stdout(), "{line}");
        }
    }
    for line in lines.try_iter() {
        let _ = writeln!(stdout(), "{line}");
    }
}

/// Ends the process if the program does not react.
#[expect(unsafe_code, reason = "the program is still running")]
fn exit(status: i32) -> ! {
    // SAFETY: Unlike `std::process::exit`, this does not clean up anything that
    // the main thread could be using.
    unsafe { libc::_exit(status) }
}

fn show(
    opened: &SyncSender<io::Result<()>>,
    lines: &Receiver<String>,
    outcomes: &Receiver<Outcome>,
) -> io::Result<End> {
    let detected = Backdrop::detect();
    let backdrop = detected.unwrap_or(Backdrop::Board);
    let mut terminal =
        ratatui::try_init_with_options(options(backdrop)).inspect_err(|_| ratatui::restore())?;
    // Only some terminals can report when a key is released.
    let reports_release = supports_keyboard_enhancement().unwrap_or(false);
    if reports_release {
        let flags = KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            | KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
        let _ = execute!(stdout(), PushKeyboardEnhancementFlags(flags));
    }
    if detected.is_some() {
        let _ = execute!(stdout(), EnableFocusChange);
    }
    let _ = opened.send(Ok(()));
    let controls = Controls::new(&DEVICE, reports_release);
    let result = event_loop(&mut terminal, controls, backdrop, lines, outcomes);
    let _ = execute!(stdout(), DisableFocusChange);
    if reports_release {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = terminal.show_cursor();
    let _ = disable_raw_mode();
    result
}

fn options(backdrop: Backdrop) -> TerminalOptions {
    TerminalOptions {
        viewport: Viewport::Inline(View::height(backdrop)),
    }
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut controls: Controls,
    mut backdrop: Backdrop,
    lines: &Receiver<String>,
    outcomes: &Receiver<Outcome>,
) -> io::Result<End> {
    loop {
        // Ask first, so that nothing printed before the end gets lost.
        let outcome = match outcomes.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Outcome::Failed),
        };
        // Printing redraws everything, which would flicker otherwise.
        execute!(stdout(), BeginSynchronizedUpdate)?;
        print(terminal, lines.try_iter().take(MAX_LINES))?;
        draw(terminal, &DEVICE, backdrop, true)?;
        execute!(stdout(), EndSynchronizedUpdate)?;
        if let Some(outcome) = outcome {
            print(terminal, lines.try_iter())?;
            if outcome == Outcome::Finished {
                draw(terminal, &DEVICE, backdrop, false)?;
                stdout().write_all(b"\r\n")?;
            } else {
                clear(terminal)?;
            }
            return Ok(End::Program);
        }

        let mut focused = false;
        let mut timeout = FRAME_TIME;
        while event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => {
                    if controls.handle(key, Instant::now()) == Reaction::Quit {
                        clear(terminal)?;
                        return Ok(End::User);
                    }
                }
                Event::FocusGained => focused = true,
                _ => {}
            }
            timeout = Duration::ZERO;
        }
        // Terminals do not report a new theme in a way that crossterm understands,
        // but changing it usually takes the focus away.
        if focused
            && let Some(new) = Backdrop::detect()
            && new != backdrop
        {
            backdrop = new;
            clear(terminal)?;
            // The height of an inline viewport cannot be changed later.
            *terminal = Terminal::with_options(CrosstermBackend::new(stdout()), options(new))?;
        }
        controls.update(Instant::now());
    }
}

fn draw(
    terminal: &mut DefaultTerminal,
    device: &Device,
    backdrop: Backdrop,
    show_keys: bool,
) -> io::Result<()> {
    let view = View {
        device: device.snapshot(),
        backdrop,
        show_keys,
    };
    terminal.draw(|frame| frame.render_widget(&view, frame.area()))?;
    // Zed moves its content depending on whether the cursor is in the last line,
    // even if it is hidden. Drawing leaves it at the last change.
    let area = terminal.get_frame().area();
    terminal.set_cursor_position((0, area.bottom().saturating_sub(1)))
}

/// Adds lines above the device, where they stay like any other output.
fn print(terminal: &mut DefaultTerminal, lines: impl Iterator<Item = String>) -> io::Result<()> {
    let lines: Vec<_> = lines.collect();
    let width = terminal.get_frame().area().width;
    let rows: Vec<_> = lines
        .iter()
        .flat_map(|line| wrap(line, width.into()))
        .collect();
    for rows in rows.chunks(MAX_LINES) {
        terminal.insert_before(rows.len() as u16, |buf| {
            for (row, area) in rows.iter().zip(buf.area.rows()) {
                Line::from(*row).render(area, buf);
            }
        })?;
    }
    Ok(())
}

/// Removes the device, so that the shell continues in its place.
fn clear(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let area = terminal.get_frame().area();
    terminal.clear()?;
    terminal.set_cursor_position(area.as_position())
}
