//! Monitor commands: a code says what to change, a level says to which value.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Factory resets, input selection, saving to the monitor's memory and power. With the last three, some monitors write to
/// the memory of their own program, which can break them for good. Toneflip never sends these.
pub(crate) const BLOCKED: [u8; 11] = [0x04, 0x05, 0x06, 0x08, 0x0A, 0x60, 0xB0, 0xD6, 0xEF, 0xF1, 0xFE];

/// A code that Toneflip may send. A blocked code can't become a `Code`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(try_from = "u8")]
pub struct Code(u8);

impl Code {
    pub const BRIGHTNESS: Code = Code(0x10);
    pub const CONTRAST: Code = Code(0x12);
    pub const TEMPERATURE: Code = Code(0x14);
    pub const RED: Code = Code(0x16);
    pub const GREEN: Code = Code(0x18);
    pub const BLUE: Code = Code(0x1A);

    pub fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for Code {
    type Error = BlockedCode;

    fn try_from(code: u8) -> Result<Code, BlockedCode> {
        if BLOCKED.contains(&code) { Err(BlockedCode(code)) } else { Ok(Code(code)) }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct BlockedCode(u8);

impl fmt::Display for BlockedCode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "code {:#04X} is blocked for every monitor", self.0)
    }
}

/// The value of a monitor setting, as the monitor counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Level(pub u16);

impl Level {
    /// Some monitors answer this for a setting that can't be changed right now or that they don't have.
    pub fn means_off(self) -> bool {
        (0xFD..=0xFF).contains(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_codes_are_refused() {
        for code in BLOCKED {
            assert_eq!(Code::try_from(code), Err(BlockedCode(code)));
        }
        assert_eq!(BlockedCode(0xD6).to_string(), "code 0xD6 is blocked for every monitor");
        for code in [0xEF, 0xF1, 0xFE] {
            assert_eq!(Code::try_from(code), Err(BlockedCode(code)), "it can break a monitor");
        }
        assert_eq!(Code::try_from(0x10), Ok(Code::BRIGHTNESS));
        assert_eq!(Code::BRIGHTNESS.get(), 0x10);
    }
}
