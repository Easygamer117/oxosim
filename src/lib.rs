//! The Oxocard modules for Python, and the simulator that they run on.

mod canvas;
mod device;
mod display;
mod events;
mod font;
mod modules;
mod note;
mod simulator;
mod snake;
mod sync;

use pyo3::prelude::*;

/// The packages in `python` only export the submodules of this one.
#[pymodule]
mod _native {
    use pyo3::prelude::*;
    use pyo3::types::PyModule;

    #[pymodule_export]
    use crate::modules::music::music;
    #[pymodule_export]
    use crate::modules::oxoaccelerometer::oxoaccelerometer;
    #[pymodule_export]
    use crate::modules::oxobutton::oxobutton;
    #[pymodule_export]
    use crate::modules::oxocard::oxocard;
    #[pymodule_export]
    use crate::modules::oxocard::oxocardext;
    #[pymodule_export]
    use crate::modules::oxosnake::oxosnake;
    #[pymodule_export]
    use crate::modules::testing::testing;

    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        // Python only finds submodules of native modules if they are listed here.
        let modules = module.py().import("sys")?.getattr("modules")?;
        for name in [
            "music",
            "oxoaccelerometer",
            "oxobutton",
            "oxocard",
            "oxocardext",
            "oxosnake",
            "testing",
        ] {
            modules.set_item(format!("oxosim._native.{name}"), module.getattr(name)?)?;
        }
        Ok(())
    }
}
