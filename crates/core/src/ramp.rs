//! The graphics card's gamma ramp: which brightness comes out for each of 256 input steps, per colour.

use crate::graphics::{Balance, Graphics};
use serde::{Deserialize, Serialize};

/// 256 steps for red, green and blue.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Ramp([[u16; 256]; 3]);

impl Ramp {
    pub fn new(steps: [[u16; 256]; 3]) -> Ramp {
        Ramp(steps)
    }

    pub fn steps(&self) -> &[[u16; 256]; 3] {
        &self.0
    }

    pub fn linear() -> Ramp {
        Ramp([std::array::from_fn(|i| i as u16 * 257); 3])
    }

    /// The ramp for a profile. A calibration that was there before stays underneath, so neutral settings keep it.
    pub fn of(graphics: &Graphics, calibration: Option<&Ramp>) -> Ramp {
        // The interface's 0-100 % are 80-120 on the scale where 100 is neutral.
        let shift = |value: Balance| (80.0 + 0.4 * f64::from(value.get()) - 100.0) / 100.0;
        let (brightness, contrast) = (shift(graphics.brightness), shift(graphics.contrast));
        let curve = |i: usize| {
            let x = i as f64 / 255.0 - 0.5;
            let steep = if contrast <= 0.0 { (contrast + 1.0) * x } else { x / (1.0 - contrast) };
            (brightness + steep + 0.5).clamp(0.0, 1.0).powf(1.0 / f64::from(graphics.gamma))
        };
        let below = calibration.cloned().unwrap_or_else(Ramp::linear);
        Ramp(below.0.map(|colour| std::array::from_fn(|i| allowed(i, between(&colour, curve(i))))))
    }

    /// Whether two ramps look the same: at most one step of an 8-bit screen apart.
    pub fn is_like(&self, other: &Ramp) -> bool {
        let steps = self.0.iter().flatten().zip(other.0.iter().flatten());
        steps.into_iter().all(|(one, two)| one.abs_diff(*two) <= 257)
    }
}

/// Reads a colour's steps at a position from 0 to 1.
fn between(colour: &[u16; 256], position: f64) -> u16 {
    let at = position * 255.0;
    let (low, part) = (at.floor(), at.fract());
    let next = (low as usize + 1).min(255);
    (f64::from(colour[low as usize]) * (1.0 - part) + f64::from(colour[next]) * part).round() as u16
}

/// Windows refuses a whole ramp if one step is too far from the straight line, so extreme settings get the nearest one.
fn allowed(i: usize, step: u16) -> u16 {
    let (lowest, highest) = (i.saturating_sub(128), (i + 128).min(255));
    step.clamp((lowest << 8) as u16, (highest << 8 | 0xFF) as u16)
}

impl From<Ramp> for String {
    fn from(ramp: Ramp) -> String {
        ramp.0.iter().flatten().map(|step| format!("{step:04X}")).collect()
    }
}

impl TryFrom<String> for Ramp {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Ramp, &'static str> {
        const BAD: &str = "a gamma ramp is 768 numbers of four hex digits";
        let digits = text.as_bytes();
        if digits.len() != 3 * 256 * 4 {
            return Err(BAD);
        }
        let step = |i: usize| u16::from_str_radix(str::from_utf8(&digits[4 * i..4 * i + 4]).ok()?, 16).ok();
        let steps: Vec<u16> = (0..768).map_while(step).collect();
        if steps.len() != 768 {
            return Err(BAD);
        }
        Ok(Ramp(std::array::from_fn(|colour| std::array::from_fn(|i| steps[256 * colour + i]))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::Gamma;

    fn graphics(brightness: u16, contrast: u16, gamma: f64) -> Graphics {
        let balance = |value| Balance::new(value).unwrap();
        let gamma = Gamma::try_from(gamma).unwrap();
        Graphics { brightness: balance(brightness), contrast: balance(contrast), gamma, ..Graphics::default() }
    }

    #[test]
    fn neutral_settings_change_nothing() {
        assert_eq!(Ramp::of(&Graphics::default(), None), Ramp::linear());
        assert!(Ramp::linear().is_like(&Ramp::of(&graphics(50, 50, 1.01), None)));
        assert_eq!(Ramp::linear().steps()[2][255], 65535);
    }

    #[test]
    fn follows_the_tested_formula() {
        // Values worked out by hand from the formula in the plan.
        let step = |ramp: Ramp, i: usize| ramp.steps()[0][i];
        assert_eq!(step(Ramp::of(&graphics(50, 50, 2.0), None), 64), 32832);
        assert_eq!(step(Ramp::of(&graphics(100, 50, 1.0), None), 0), 13107);
        assert_eq!(step(Ramp::of(&graphics(50, 0, 1.0), None), 64), 19712);
        assert_eq!(step(Ramp::of(&graphics(50, 100, 1.0), None), 0), 0);
        assert_eq!(step(Ramp::of(&graphics(50, 100, 1.0), None), 255), 65535);
        assert!(!Ramp::of(&graphics(50, 50, 1.2), None).is_like(&Ramp::linear()));
    }

    #[test]
    fn windows_takes_even_the_most_extreme_ramp() {
        // Measured on 2026-12-22: Windows refuses a ramp if one step's upper byte is more than 128 away from the step.
        for (brightness, contrast, gamma) in [(0, 0, 0.3), (100, 0, 2.8), (0, 100, 0.3), (100, 100, 2.8)] {
            let ramp = Ramp::of(&graphics(brightness, contrast, gamma), None);
            let mut steps = ramp.steps()[0].iter().enumerate();
            assert!(
                steps.all(|(i, step)| i.abs_diff(usize::from(step >> 8)) <= 128),
                "{brightness} {contrast} {gamma}"
            );
        }
    }

    #[test]
    fn a_calibration_stays_under_the_settings() {
        let mut steps = *Ramp::linear().steps();
        steps[2] = steps[2].map(|step| step / 2);
        let calibration = Ramp::new(steps);
        assert_eq!(Ramp::of(&Graphics::default(), Some(&calibration)), calibration);
        let brighter = Ramp::of(&graphics(50, 50, 2.0), Some(&calibration));
        assert_eq!((brighter.steps()[0][64], brighter.steps()[2][64]), (32832, 16416));
    }

    #[test]
    fn survives_the_config_file() {
        let ramp = Ramp::of(&graphics(40, 70, 1.3), None);
        assert_eq!(Ramp::try_from(String::from(ramp.clone())), Ok(ramp));
        assert!(Ramp::try_from("0000".to_owned()).is_err());
        assert!(Ramp::try_from("zzzz".repeat(768)).is_err());
    }
}
