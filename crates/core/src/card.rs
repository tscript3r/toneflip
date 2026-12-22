//! Brings the graphics card's colours on one monitor to what a profile wants.

use crate::graphics::Graphics;
use crate::hardware::{Clock, Hardware};
use crate::line::{TRIES, retry};
use crate::names::ScreenId;
use crate::ramp::Ramp;

/// Returns the names of the settings that the graphics card did not take.
pub fn colour(
    hardware: &mut Hardware,
    screen: &ScreenId,
    wanted: &Graphics,
    calibration: Option<&Ramp>,
) -> Vec<String> {
    let Hardware { colours, ramps, clock, .. } = hardware;
    let (clock, colours, ramps) = (&mut **clock, &mut **colours, &mut **ramps);
    let ramp = Ramp::of(wanted, calibration);
    let vibrance = settle(
        clock,
        colours,
        |card| card.vibrance(screen).is_none_or(|now| now == wanted.vibrance),
        |card| card.set_vibrance(screen, wanted.vibrance),
    );
    let hue = settle(
        clock,
        colours,
        |card| card.hue(screen).is_none_or(|now| now == wanted.hue),
        |card| card.set_hue(screen, wanted.hue),
    );
    let gamma = settle(
        clock,
        ramps,
        |card| card.ramp(screen).is_none_or(|now| now.is_like(&ramp)),
        |card| card.set_ramp(screen, &ramp),
    );
    let refused = [(vibrance, "Vibrance"), (hue, "Hue"), (gamma, "Graphics card gamma")];
    refused.into_iter().filter(|(taken, _)| !taken).map(|(_, name)| name.to_owned()).collect()
}

/// Writes only if the card isn't right yet, and reads every write back.
fn settle<Card: ?Sized>(
    clock: &mut dyn Clock,
    card: &mut Card,
    is_right: impl Fn(&mut Card) -> bool,
    write: impl Fn(&mut Card),
) -> bool {
    is_right(card)
        || retry(clock, TRIES, || {
            write(card);
            is_right(card).then_some(())
        })
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{ASUS, Fake};
    use crate::graphics::{Gamma, Vibrance};

    fn card(fake: &Fake, wanted: Graphics, calibration: Option<&Ramp>) -> Vec<String> {
        colour(&mut fake.hardware(), &ScreenId::new(ASUS), &wanted, calibration)
    }

    #[test]
    fn writes_only_what_differs() {
        let fake = Fake::two_monitors();
        assert_eq!(card(&fake, Graphics::default(), None), [""; 0]);
        assert_eq!(fake.take_writes(), [""; 0]);
        let wanted = Graphics { on: true, vibrance: Vibrance::new(75).unwrap(), ..Graphics::default() };
        assert_eq!(card(&fake, wanted, None), [""; 0]);
        assert_eq!(fake.take_writes(), ["1 vibrance=75"]);
        let wanted = Graphics { gamma: Gamma::from_hundredths(200).unwrap(), hue: 7.try_into().unwrap(), ..wanted };
        card(&fake, wanted, None);
        assert_eq!(fake.take_writes(), ["1 hue=7", "1 ramp=180"]);
    }

    #[test]
    fn a_calibration_is_the_neutral_ramp() {
        let fake = Fake::two_monitors();
        let calibration = Ramp::new(Ramp::linear().steps().map(|colour| colour.map(|step| step / 2)));
        fake.monitor(ASUS, |monitor| monitor.ramp = calibration.clone());
        card(&fake, Graphics::default(), Some(&calibration));
        assert_eq!(fake.take_writes(), [""; 0]);
    }

    #[test]
    fn a_card_without_vibrance_and_hue_still_gets_its_gamma() {
        let fake = Fake::two_monitors();
        fake.monitor(ASUS, |monitor| (monitor.vibrance, monitor.hue) = (None, None));
        let wanted =
            Graphics { vibrance: Vibrance::new(75).unwrap(), gamma: 1.2.try_into().unwrap(), ..Graphics::default() };
        assert_eq!(card(&fake, wanted, None), [""; 0]);
        assert_eq!(fake.take_writes(), ["1 ramp=143"]);
    }

    #[test]
    fn what_the_card_refuses_is_named() {
        let fake = Fake::two_monitors();
        fake.monitor(ASUS, |monitor| monitor.stuck_card = true);
        let wanted = Graphics {
            vibrance: Vibrance::new(75).unwrap(),
            hue: 7.try_into().unwrap(),
            gamma: 1.2.try_into().unwrap(),
            ..Graphics::default()
        };
        assert_eq!(card(&fake, wanted, None), ["Vibrance", "Hue", "Graphics card gamma"]);
        assert_eq!(fake.take_writes().len(), 15);
    }
}
