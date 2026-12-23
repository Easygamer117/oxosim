mod controls;
mod log;
mod view;

use std::io::{self, stdout};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use oxosim_core::Device;
use oxosim_runtime::{Outcome, Program, RunningProgram};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::{execute, terminal::supports_keyboard_enhancement};

use controls::{Controls, Reaction};
use log::Log;
use view::{Status, View};

const FRAME_TIME: Duration = Duration::from_millis(16);

/// Returns `None` if the user quits while the program is still running.
pub fn run(program: Program, name: &str) -> Result<Option<Outcome>> {
    let device = Arc::new(Device::new());
    let log = Arc::new(Log::default());
    let output = Arc::clone(&log);
    let program = oxosim_runtime::start(
        program,
        Arc::clone(&device),
        Arc::new(move |text: &str| output.write(text)),
    )?;

    let mut terminal = ratatui::init();
    // Only some terminals can report when a key is released.
    let reports_release = supports_keyboard_enhancement().unwrap_or(false);
    if reports_release {
        let flags = KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            | KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
        let _ = execute!(stdout(), PushKeyboardEnhancementFlags(flags));
    }
    let controls = Controls::new(Arc::clone(&device), reports_release);
    let result = event_loop(&mut terminal, program, controls, &device, &log, name);
    if reports_release {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    ratatui::restore();
    Ok(result?)
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    program: RunningProgram,
    mut controls: Controls,
    device: &Device,
    log: &Log,
    name: &str,
) -> io::Result<Option<Outcome>> {
    let mut running = Some(program);
    let mut outcome = None;
    loop {
        if let Some(program) = running.take_if(|program| program.is_finished()) {
            let result = program.join();
            if let Outcome::Failed(traceback) = &result {
                log.write(traceback);
            }
            outcome = Some(result);
        }
        let view = View {
            name,
            status: match &outcome {
                None => Status::Running,
                Some(Outcome::Exited(_)) => Status::Finished,
                Some(Outcome::Failed(_)) => Status::Failed,
            },
            device: device.snapshot(),
            log: log.lines(),
        };
        terminal.draw(|frame| frame.render_widget(&view, frame.area()))?;

        let mut timeout = FRAME_TIME;
        while event::poll(timeout)? {
            if let Event::Key(key) = event::read()?
                && controls.handle(key, Instant::now()) == Reaction::Quit
            {
                return Ok(outcome);
            }
            timeout = Duration::ZERO;
        }
        controls.update(Instant::now());
    }
}
