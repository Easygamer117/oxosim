use std::sync::{Arc, PoisonError, RwLock};

use oxosim_core::Device;

use crate::Output;

#[derive(Clone)]
pub struct Host {
    pub device: Arc<Device>,
    pub output: Output,
}

/// Native functions have no access to the state of their interpreter, so there
/// can only be one running program per process.
static HOST: RwLock<Option<Host>> = RwLock::new(None);

pub fn connect(host: Host) {
    *HOST.write().unwrap_or_else(PoisonError::into_inner) = Some(host);
}

pub(crate) use _oxosim::module_def;

#[rustpython_vm::pymodule]
mod _oxosim {
    use std::time::{Duration, Instant};

    use oxosim_core::{Button, Frame, font};
    use rustpython_vm::function::{ArgBytesLike, ArgIntoFloat};
    use rustpython_vm::{PyResult, VirtualMachine};

    use super::{HOST, Host, PoisonError};

    fn host(vm: &VirtualMachine) -> PyResult<Host> {
        HOST.read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .ok_or_else(|| vm.new_runtime_error("no device connected"))
    }

    fn button(index: usize, vm: &VirtualMachine) -> PyResult<Button> {
        Button::from_index(index).ok_or_else(|| vm.new_value_error("unknown button"))
    }

    #[pyfunction]
    fn show(frame: ArgBytesLike, vm: &VirtualMachine) -> PyResult<()> {
        let frame = frame
            .with_ref(Frame::from_bytes)
            .ok_or_else(|| vm.new_value_error("a frame has 8x8 RGB pixels"))?;
        host(vm)?.device.show(frame);
        Ok(())
    }

    /// Waits while still running callbacks for events.
    #[pyfunction]
    fn sleep(seconds: ArgIntoFloat, vm: &VirtualMachine) -> PyResult<()> {
        let duration = Duration::try_from_secs_f64(seconds.into_float())
            .map_err(|_| vm.new_value_error("sleep length must be a non-negative number"))?;
        let deadline = Instant::now()
            .checked_add(duration)
            .ok_or_else(|| vm.new_overflow_error("sleep length is too large"))?;
        let device = host(vm)?.device;
        loop {
            // Count first, so that no event gets lost in between.
            let seen = device.event_count();
            vm.check_signals()?;
            if Instant::now() >= deadline {
                return Ok(());
            }
            vm.allow_threads(|| device.wait(seen, deadline));
        }
    }

    #[pyfunction]
    fn is_pressed(index: usize, vm: &VirtualMachine) -> PyResult<bool> {
        Ok(host(vm)?.device.is_pressed(button(index, vm)?))
    }

    #[pyfunction]
    fn press_count(index: usize, vm: &VirtualMachine) -> PyResult<u64> {
        Ok(host(vm)?.device.press_count(button(index, vm)?))
    }

    #[pyfunction]
    fn tap_count(vm: &VirtualMachine) -> PyResult<u64> {
        Ok(host(vm)?.device.tap_count())
    }

    #[pyfunction]
    fn tilt(vm: &VirtualMachine) -> PyResult<(f64, f64)> {
        let tilt = host(vm)?.device.tilt();
        Ok((tilt.roll, tilt.pitch))
    }

    #[pyfunction]
    fn set_tone(frequency: ArgIntoFloat, vm: &VirtualMachine) -> PyResult<()> {
        let frequency = frequency.into_float();
        host(vm)?
            .device
            .set_tone((frequency > 0.0).then_some(frequency));
        Ok(())
    }

    #[pyfunction]
    fn write(text: String, vm: &VirtualMachine) -> PyResult<()> {
        (host(vm)?.output)(&text);
        Ok(())
    }

    #[pyfunction]
    fn glyph(text: String) -> Vec<u8> {
        let char = text.chars().next().unwrap_or(' ');
        font::glyph(char)
            .or_else(|| font::glyph('?'))
            .unwrap_or_default()
            .to_vec()
    }
}
