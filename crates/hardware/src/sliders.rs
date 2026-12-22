//! NVIDIA's own brightness, contrast and gamma sliders. They come on top of every profile, and nothing else shows them.

use crate::displays::places;
use crate::registry::{Root, bytes, keys, number};
use toneflip_core::names::ScreenId;

const DEVICES: &str = r"Software\NVIDIA Corporation\Global\NVTweak\Devices";
/// Each slider has one value for red, green and blue. 100 is neutral.
const SLIDERS: [(&str, [&str; 3]); 3] = [
    ("brightness", ["3538946", "3538947", "3538948"]),
    ("contrast", ["3538949", "3538950", "3538951"]),
    ("gamma", ["3538952", "3538953", "3538954"]),
];
const NEUTRAL: u32 = 100;

/// The sliders of the connected monitors that are not neutral, with their level.
pub fn sliders() -> Vec<(String, u16)> {
    let devices = keys(Root::User, DEVICES);
    let connected: Vec<String> = places().iter().filter_map(|place| device(&place.screen)).collect();
    let mut found = Vec::new();
    for key in devices.iter().filter(|key| connected.iter().any(|start| key.starts_with(start))) {
        let level = |name| number(Root::User, &format!(r"{DEVICES}\{key}\Color"), name);
        for (slider, colours) in SLIDERS {
            let moved = colours.into_iter().filter_map(level).find(|&level| level != NEUTRAL);
            found.extend(moved.map(|level| (slider.to_owned(), level as u16)));
        }
    }
    found
}

/// How NVIDIA's key for a monitor starts: with the checksum of what the monitor says about itself (its EDID).
fn device(screen: &ScreenId) -> Option<String> {
    let mut parts = screen.as_str().split('#').skip(1);
    let key = format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{}\{}\Device Parameters", parts.next()?, parts.next()?);
    Some(format!("{}-", crc32(&bytes(Root::Machine, &key, "EDID")?)))
}

fn crc32(bytes: &[u8]) -> u32 {
    let step = |crc: u32, _| (crc >> 1) ^ (0xEDB8_8320 * (crc & 1));
    !bytes.iter().fold(!0, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), step))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_is_the_usual_one() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_monitor_without_data_has_no_key() {
        assert_eq!(device(&ScreenId::new(r"\\?\DISPLAY#XYZ0000#1&2&3#{e6f0}")), None);
        assert_eq!(device(&ScreenId::new("nothing")), None);
    }
}
