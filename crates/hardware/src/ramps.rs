//! The graphics card's gamma ramp. Windows offers it for every maker's cards.

use crate::displays;
use crate::text::to_wide;
use std::ptr;
use toneflip_core::hardware::Ramps;
use toneflip_core::names::ScreenId;
use toneflip_core::ramp::Ramp;
use windows_sys::Win32::Graphics::Gdi::{CreateDCW, DeleteDC, HDC};
use windows_sys::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};

pub struct GammaRamps;

/// Runs one call for a display.
fn on_display<T>(screen: &ScreenId, call: impl FnOnce(HDC) -> T) -> Option<T> {
    let display = to_wide(&displays::place(screen)?.display);
    // SAFETY: the name ends with a zero.
    let context = unsafe { CreateDCW(ptr::null(), display.as_ptr(), ptr::null(), ptr::null()) };
    if context.is_null() {
        return None;
    }
    let result = call(context);
    // SAFETY: the context was made above, and `call` is over.
    unsafe { DeleteDC(context) };
    Some(result)
}

impl Ramps for GammaRamps {
    fn ramp(&mut self, screen: &ScreenId) -> Option<Ramp> {
        on_display(screen, |context| {
            let mut steps = [[0u16; 256]; 3];
            // SAFETY: Windows writes exactly this many numbers.
            let done = unsafe { GetDeviceGammaRamp(context, steps.as_mut_ptr().cast()) };
            (done != 0).then(|| Ramp::new(steps))
        })?
    }

    fn set_ramp(&mut self, screen: &ScreenId, ramp: &Ramp) {
        // SAFETY: Windows reads exactly this many numbers.
        on_display(screen, |context| unsafe { SetDeviceGammaRamp(context, ramp.steps().as_ptr().cast()) });
    }
}
