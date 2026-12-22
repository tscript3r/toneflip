//! What a profile can change on the graphics card, each value with its range and its neutral setting.

use serde::{Deserialize, Serialize};

/// A number that can't leave its range. Its default is the neutral value.
macro_rules! ranged {
    ($(#[$text:meta])* $name:ident, $range:expr, neutral $neutral:expr) => {
        $(#[$text])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
        #[serde(try_from = "u16", into = "u16")]
        pub struct $name(u16);

        impl $name {
            pub fn new(value: u16) -> Option<$name> {
                $range.contains(&value).then_some($name(value))
            }

            pub fn get(self) -> u16 {
                self.0
            }
        }
        impl Default for $name {
            fn default() -> $name {
                $name($neutral)
            }
        }
        impl TryFrom<u16> for $name {
            type Error = String;
            fn try_from(value: u16) -> Result<$name, String> {
                $name::new(value).ok_or_else(|| format!("{value} is outside {:?}", $range))
            }
        }
        impl From<$name> for u16 {
            fn from(value: $name) -> u16 {
                value.0
            }
        }
    };
}

ranged!(
    /// Digital vibrance in percent, as NVIDIA's panel counts it.
    Vibrance, 50..=100, neutral 50
);
ranged!(
    /// Hue in degrees.
    Hue, 0..=359, neutral 0
);
ranged!(
    /// Brightness or contrast of the graphics card in percent.
    Balance, 0..=100, neutral 50
);

/// Gamma of the graphics card, 0.30 to 2.80. Kept in hundredths, so that equal values are equal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Gamma(u16);

impl Gamma {
    pub const NEUTRAL: Gamma = Gamma(100);

    pub fn from_hundredths(value: u16) -> Option<Gamma> {
        (30..=280).contains(&value).then_some(Gamma(value))
    }
}

impl Default for Gamma {
    fn default() -> Gamma {
        Gamma::NEUTRAL
    }
}

impl TryFrom<f64> for Gamma {
    type Error = String;

    fn try_from(value: f64) -> Result<Gamma, String> {
        Gamma::from_hundredths((value * 100.0).round() as u16).ok_or_else(|| format!("{value} is outside 0.30 to 2.80"))
    }
}

impl From<Gamma> for f64 {
    fn from(gamma: Gamma) -> f64 {
        f64::from(gamma.0) / 100.0
    }
}

/// The graphics card part of a profile. While `on` is false, the values wait and the card stays neutral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Graphics {
    pub on: bool,
    pub vibrance: Vibrance,
    pub hue: Hue,
    pub brightness: Balance,
    pub contrast: Balance,
    pub gamma: Gamma,
}

impl Graphics {
    /// What the graphics card should show.
    pub fn shown(self) -> Graphics {
        if self.on { self } else { Graphics::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_stay_in_their_range() {
        assert_eq!(Vibrance::new(49), None);
        assert_eq!(Vibrance::new(100).map(Vibrance::get), Some(100));
        assert_eq!(Hue::new(360), None);
        assert_eq!(Balance::new(101), None);
        assert_eq!(Hue::try_from(400), Err("400 is outside 0..=359".to_owned()));
        assert_eq!(Gamma::try_from(0.29), Err("0.29 is outside 0.30 to 2.80".to_owned()));
        assert_eq!(Gamma::try_from(-1.0).ok(), None);
        assert_eq!(Gamma::try_from(2.8).map(f64::from), Ok(2.8));
    }

    #[test]
    fn a_part_that_is_off_is_neutral_but_keeps_its_values() {
        let mut graphics = Graphics { vibrance: Vibrance(75), ..Graphics::default() };
        assert_eq!(graphics.shown(), Graphics::default());
        graphics.on = true;
        assert_eq!(graphics.shown().vibrance, Vibrance(75));
    }

    #[test]
    fn the_config_text_is_readable_and_checked() {
        let graphics: Graphics = toml::from_str("on = true\nvibrance = 75\ngamma = 1.2").unwrap();
        assert_eq!(graphics, Graphics { on: true, vibrance: Vibrance(75), gamma: Gamma(120), ..Graphics::default() });
        assert!(toml::to_string(&graphics).unwrap().contains("gamma = 1.2\n"));
        assert!(toml::from_str::<Graphics>("vibrance = 20").is_err());
        assert!(toml::from_str::<Graphics>("gamma = 9.0").is_err());
    }
}
