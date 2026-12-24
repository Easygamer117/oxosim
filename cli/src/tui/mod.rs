//! Shows the device below the output of the program, without taking over the
//! whole terminal.

mod backdrop;
mod controls;
mod output;
mod view;

use std::io::{self, Write, stdout};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, sync_channel};
use std::time::{Duration, Instant};

use anyhow::Result;
use oxosim_core::Device;
use oxosim_runtime::{Program, RunningProgram};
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

use backdrop::Backdrop;
use controls::{Controls, Reaction};
use output::{LineSender, wrap};
use view::View;

const FRAME_TIME: Duration = Duration::from_millis(16);

/// The program has to wait if it prints more than this between two frames.
const MAX_LINES: usize = 500;

/// Returns the exit code, which is 0 if the user quits a running program.
pub fn run(program: &Program) -> Result<i32> {
    let backdrop = Backdrop::detect();
    let device = Arc::new(Device::new());
    let (sender, lines) = sync_channel(MAX_LINES);
    let mut output = LineSender::new(sender);
    let program = oxosim_runtime::start(
        program,
        Arc::clone(&device),
        Box::new(move |text| output.write(text)),
    )?;

    let reports_color = backdrop.is_some();
    let backdrop = backdrop.unwrap_or(Backdrop::Board);
    let mut terminal =
        ratatui::try_init_with_options(options(backdrop)).inspect_err(|_| ratatui::restore())?;
    // Only some terminals can report when a key is released.
    let reports_release = supports_keyboard_enhancement().unwrap_or(false);
    if reports_release {
        let flags = KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            | KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
        let _ = execute!(stdout(), PushKeyboardEnhancementFlags(flags));
    }
    if reports_color {
        let _ = execute!(stdout(), EnableFocusChange);
    }
    let controls = Controls::new(Arc::clone(&device), reports_release);
    let result = event_loop(&mut terminal, program, controls, &device, backdrop, &lines);
    let _ = execute!(stdout(), DisableFocusChange);
    if reports_release {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = terminal.show_cursor();
    let _ = disable_raw_mode();
    Ok(result?)
}

fn options(backdrop: Backdrop) -> TerminalOptions {
    TerminalOptions {
        viewport: Viewport::Inline(View::height(backdrop)),
    }
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut program: RunningProgram,
    mut controls: Controls,
    device: &Device,
    mut backdrop: Backdrop,
    lines: &Receiver<String>,
) -> io::Result<i32> {
    loop {
        // Ask first, so that nothing printed before the end gets lost.
        let exit_code = program.try_wait()?;
        // Printing redraws everything, which would flicker otherwise.
        execute!(stdout(), BeginSynchronizedUpdate)?;
        print(terminal, lines.try_iter().take(MAX_LINES))?;
        draw(terminal, device, backdrop, true)?;
        execute!(stdout(), EndSynchronizedUpdate)?;
        if let Some(code) = exit_code {
            print(terminal, lines.try_iter())?;
            if code == 0 {
                draw(terminal, device, backdrop, false)?;
                stdout().write_all(b"\r\n")?;
            } else {
                clear(terminal)?;
            }
            return Ok(code);
        }

        let mut focused = false;
        let mut timeout = FRAME_TIME;
        while event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => {
                    if controls.handle(key, Instant::now()) == Reaction::Quit {
                        clear(terminal)?;
                        return Ok(0);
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
