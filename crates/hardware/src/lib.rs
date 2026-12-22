//! The calls to Windows, the monitors and the graphics card. Each file does one of them behind a trait of the core.

mod clock;
mod ddc;
mod displays;
mod nvidia;
mod programs;
mod ramps;
pub mod registry;
mod sliders;
mod text;
mod windows;

pub use displays::Screens;
pub use programs::is_running;
pub use sliders::sliders;
pub use windows::OpenWindows;

use toneflip_core::hardware::Hardware;

/// This PC's monitors and graphics card.
pub fn hardware() -> Hardware {
    Hardware {
        displays: Box::new(Screens),
        monitors: Box::new(ddc::Ddc::default()),
        colours: Box::new(nvidia::Nvidia::new()),
        ramps: Box::new(ramps::GammaRamps),
        clock: Box::new(clock::SystemClock::default()),
    }
}
