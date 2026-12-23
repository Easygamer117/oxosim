use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};

use anyhow::{Context, Result};
use oxosim_core::{Device, Frame, Input};

#[derive(Debug, Clone)]
pub struct Program {
    pub python: PathBuf,
    pub library: PathBuf,
    pub main: PathBuf,
}

/// Receives everything the program prints.
pub type Output = Box<dyn FnMut(&[u8]) + Send>;

/// A program connected to a simulated device. Dropping it stops the program.
#[derive(Debug)]
pub struct RunningProgram {
    process: Child,
    readers: [JoinHandle<()>; 2],
}

impl Program {
    fn command(&self, mode: &str) -> Command {
        let mut command = Command::new(&self.python);
        command
            .arg("-u")
            .arg(self.library.join("_oxo").join("__main__.py"))
            .arg(mode)
            .arg(&self.main)
            // The program ends when this gets closed, even if the simulator crashes.
            .stdin(Stdio::piped());
        command
    }

    fn spawn(&self, command: &mut Command) -> Result<Child> {
        command
            .spawn()
            .with_context(|| format!("failed to start `{}`", self.python.display()))
    }
}

/// Runs a program without a device. It prints directly to the terminal.
pub fn run_headless(program: &Program) -> Result<i32> {
    let mut process = program.spawn(&mut program.command("headless"))?;
    let _connection = process.stdin.take();
    let status = process.wait().context("failed to wait for the program")?;
    Ok(exit_code(status))
}

pub fn start(program: &Program, device: Arc<Device>, mut output: Output) -> Result<RunningProgram> {
    let mut process = program.spawn(
        program
            .command("display")
            .env("PYTHONIOENCODING", "utf-8")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )?;
    let stdin = process.stdin.take().context("stdin is not connected")?;
    let stdout = process.stdout.take().context("stdout is not connected")?;
    let stderr = process.stderr.take().context("stderr is not connected")?;

    // Sending in a thread keeps the interface responsive if the program is stuck.
    let (sender, inputs) = mpsc::channel();
    device.set_listener(move |input| {
        // This fails if the program has already ended.
        let _ = sender.send(input);
    });
    thread::spawn(move || send_inputs(stdin, inputs));

    let readers = [
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(io::Result::ok) {
                receive(&line, &device);
            }
        }),
        thread::spawn(move || forward(stderr, &mut output)),
    ];
    Ok(RunningProgram { process, readers })
}

impl RunningProgram {
    /// Returns the exit code once the program has ended and everything it sent
    /// has arrived.
    pub fn try_wait(&mut self) -> io::Result<Option<i32>> {
        if !self.readers.iter().all(JoinHandle::is_finished) {
            return Ok(None);
        }
        Ok(self.process.try_wait()?.map(exit_code))
    }
}

impl Drop for RunningProgram {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn exit_code(status: ExitStatus) -> i32 {
    // There is no code if a signal ended the program.
    status.code().unwrap_or(1)
}

fn send_inputs(mut stdin: ChildStdin, inputs: mpsc::Receiver<Input>) {
    for input in inputs {
        let message = match input {
            Input::Pressed(button) => format!("press {}\n", button.index()),
            Input::Released(button) => format!("release {}\n", button.index()),
            Input::Tapped => "tap\n".to_owned(),
            Input::Tilted(tilt) => format!("tilt {} {}\n", tilt.roll, tilt.pitch),
        };
        if stdin.write_all(message.as_bytes()).is_err() {
            return;
        }
    }
}

/// Messages come from the modules in `lib`, so invalid ones are just ignored.
fn receive(message: &str, device: &Device) {
    match message.split_once(' ') {
        Some(("frame", pixels)) => {
            if let Some(frame) = parse_frame(pixels) {
                device.show(frame);
            }
        }
        Some(("tone", frequency)) => {
            let frequency = frequency.parse().ok();
            device.set_tone(frequency.filter(|&frequency: &f64| frequency > 0.0));
        }
        _ => {}
    }
}

fn parse_frame(hex: &str) -> Option<Frame> {
    let digits = hex.as_bytes().as_chunks::<2>().0;
    let bytes: Option<Vec<u8>> = digits
        .iter()
        .map(|digits| u8::from_str_radix(str::from_utf8(digits).ok()?, 16).ok())
        .collect();
    Frame::from_bytes(&bytes?)
}

fn forward(mut from: impl Read, output: &mut Output) {
    let mut buffer = [0; 4096];
    while let Ok(length @ 1..) = from.read(&mut buffer) {
        output(&buffer[..length]);
    }
}
