mod controls;
mod log;
mod view;

use std::io::{self, stdout};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use oxosim_core::Device;
use oxosim_runtime::{Program, RunningProgram};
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

/// Returns the exit code, which is 0 if the user quits a running program.
pub fn run(program: &Program, name: &str) -> Result<i32> {
    let device = Arc::new(Device::new());
    let log = Arc::new(Log::default());
    let output = Arc::clone(&log);
    let program = oxosim_runtime::start(
        program,
        Arc::clone(&device),
        Box::new(move |text| output.write(text)),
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
    let code = result?;
    if code != 0 {
        // The interface is gone, and with it the reason for the failure.
        for line in log.lines() {
            anstream::eprintln!("{line}");
        }
    }
    Ok(code)
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut program: RunningProgram,
    mut controls: Controls,
    device: &Device,
    log: &Log,
    name: &str,
) -> io::Result<i32> {
    let mut exit_code = None;
    loop {
        if exit_code.is_none() {
            exit_code = program.try_wait()?;
        }
        let view = View {
            name,
            status: match exit_code {
                None => Status::Running,
                Some(0) => Status::Finished,
                Some(_) => Status::Failed,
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
                return Ok(exit_code.unwrap_or(0));
            }
            timeout = Duration::ZERO;
        }
        controls.update(Instant::now());
    }
}
