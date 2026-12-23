//! How much Toneflip knows about a monitor model.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Support {
    /// Only the settings that most monitors share.
    #[default]
    Standard,
    /// Its maker's table fits, but nobody has tried it on this model.
    Untested,
    /// The user has tested it on this PC.
    Measured,
    /// Toneflip has a description file for it.
    Full,
}

impl Support {
    /// Whether every setting was tried on this model.
    pub fn is_tested(self) -> bool {
        self >= Support::Measured
    }
}
