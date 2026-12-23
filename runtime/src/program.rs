use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use anyhow::{Context, Result};
use oxosim_core::{Device, Event};
use rustpython::InterpreterBuilderExt;
use rustpython_vm::builtins::PyBaseExceptionRef;
use rustpython_vm::signal::user_signal_channel;
use rustpython_vm::{AsObject, InterpreterBuilder, PyResult, Settings, VirtualMachine};

use crate::native::{self, Host};

pub type Output = Arc<dyn Fn(&str) + Send + Sync>;

const STACK_SIZE: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Program {
    pub main: PathBuf,
    /// Directories to import from, the first one takes precedence.
    pub search_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Exited(u32),
    Failed(String),
}

/// Python has no way to stop a thread, so the program ends with the process.
#[derive(Debug)]
pub struct RunningProgram(JoinHandle<Outcome>);

impl RunningProgram {
    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }

    pub fn join(self) -> Outcome {
        self.0
            .join()
            .unwrap_or_else(|_| Outcome::Failed("the Python interpreter crashed\n".to_owned()))
    }
}

/// There can only be one running program per process.
pub fn start(program: Program, device: Arc<Device>, output: Output) -> Result<RunningProgram> {
    let main = into_string(program.main)?;
    let search_paths = program
        .search_paths
        .into_iter()
        .map(into_string)
        .collect::<Result<_>>()?;

    native::connect(Host {
        device: Arc::clone(&device),
        output,
    });
    thread::Builder::new()
        .name("python".to_owned())
        .stack_size(STACK_SIZE)
        .spawn(move || run(main, search_paths, &device))
        .map(RunningProgram)
        .context("failed to start the Python thread")
}

fn into_string(path: PathBuf) -> Result<String> {
    path.into_os_string()
        .into_string()
        .map_err(|path| anyhow::anyhow!("`{}` is not valid UTF-8", path.display()))
}

fn run(main: String, search_paths: Vec<String>, device: &Arc<Device>) -> Outcome {
    let mut settings = Settings::default();
    settings.argv = vec![main.clone()];
    settings.path_list = search_paths;
    settings.import_site = false;
    settings.install_signal_handlers = false;
    settings.write_bytecode = false;

    // Events interrupt the program between two instructions, as on the board.
    let (interrupt, interrupts) = user_signal_channel();
    let builder = InterpreterBuilder::new().settings(settings).init_stdlib();
    let module = native::module_def(&builder.ctx);
    let interpreter = builder
        .add_native_module(module)
        .init_hook(move |vm| vm.set_user_signal_channel(interrupts))
        .build();

    let source = Arc::clone(device);
    device.set_waker(move || {
        let device = Arc::clone(&source);
        let _ = interrupt.send(Box::new(move |vm| dispatch(&device, vm)));
    });

    interpreter.enter(|vm| match run_main(&main, vm) {
        Ok(()) => Outcome::Exited(0),
        Err(exception) => outcome(exception, vm),
    })
}

fn run_main(main: &str, vm: &VirtualMachine) -> PyResult<()> {
    vm.import("_oxo.startup", 0)?;
    let startup = vm
        .sys_module
        .get_attr("modules", vm)?
        .get_item("_oxo.startup", vm)?;
    vm.call_method(&startup, "prepare", ())?;
    let scope = vm.new_scope_with_main()?;
    vm.run_script(scope, main)
}

fn dispatch(device: &Device, vm: &VirtualMachine) -> PyResult<()> {
    const TAP: i64 = -1;

    let Some(event) = device.next_event() else {
        return Ok(());
    };
    let id = match event {
        Event::Pressed(button) => button.index() as i64,
        Event::Tapped => TAP,
    };
    let modules = vm.sys_module.get_attr("modules", vm)?;
    if let Ok(events) = modules.get_item("_oxo.events", vm) {
        vm.call_method(&events, "dispatch", (id,))?;
    }
    Ok(())
}

fn outcome(exception: PyBaseExceptionRef, vm: &VirtualMachine) -> Outcome {
    if exception.fast_isinstance(vm.ctx.exceptions.system_exit) {
        return Outcome::Exited(vm.handle_exit_exception(exception));
    }
    let mut traceback = String::new();
    match vm.write_exception(&mut traceback, &exception) {
        Ok(()) => Outcome::Failed(traceback),
        Err(_) => Outcome::Failed("the program failed with an unprintable exception\n".to_owned()),
    }
}
