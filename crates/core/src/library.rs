//! The monitor models that have a description file.

use crate::description::Description;
use crate::names::ModelId;

include!(concat!(env!("OUT_DIR"), "/monitors.rs"));

/// The description of a model, if there is a file for it. Only that file is read.
pub fn find(model: &ModelId) -> Option<Description> {
    let line = format!("model = \"{}\"", model.as_str());
    let text = FILES.iter().find(|text| text.contains(&line))?;
    Some(Description::parse(text).expect("a test checks every file"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Level;
    use crate::names::SettingId;
    use std::collections::BTreeSet;

    const LOOKS: [&str; 4] = ["Neutral", "Brighter shadows", "Deeper blacks", "More contrast"];

    #[test]
    fn every_description_file_is_valid() {
        let mut models = BTreeSet::new();
        for text in FILES {
            let description = Description::parse(text).unwrap();
            let model = description.model.clone();
            assert_eq!(find(&model).as_ref(), Some(&description), "{} must start with its model", model.as_str());
            let looks: Vec<&str> = description.looks.iter().map(|look| look.name.as_str()).collect();
            assert_eq!(looks, LOOKS, "{} needs these starting looks", model.as_str());
            assert!(models.insert(model.clone()), "{} has two files", model.as_str());
        }
        assert_eq!(find(&ModelId::new("XYZ0000").unwrap()), None);
    }

    /// It rounds 65 down to 60, so its answer looked like a refusal.
    #[test]
    fn the_asus_takes_vivid_pixel_only_in_tens() {
        let asus = find(&ModelId::new("AUS1B5E").unwrap()).unwrap();
        let vivid_pixel = asus.setting(&SettingId::new("vivid-pixel").unwrap()).unwrap();
        assert_eq!(
            [0, 60, 65, 100, 110].map(|level| vivid_pixel.accepts(Level(level))),
            [true, true, false, true, false]
        );
    }
}
