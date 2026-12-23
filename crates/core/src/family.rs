//! Makers' tables. The monitors of one maker often share their codes, so a table gives a model that nobody has tried its
//! picture modes and more settings. Only what the monitor itself confirms is taken from a table.

use crate::capabilities::Capabilities;
use crate::code::{Code, Level};
use crate::description::{Description, Mode, Need, PictureMode, Scale, Setting, StartingLook};
use crate::hardware::Reading;
use crate::look::Levels;
use crate::names::{ModelId, SettingId};
use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/families.rs"));

/// A file in `monitors/families/`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Family {
    /// The first three letters of its hardware codes.
    makers: Vec<String>,
    /// How the model's name starts. Without any, every name fits.
    #[serde(default)]
    names: Vec<String>,
    /// Picture modes by which its monitors can be told from the maker's others.
    #[serde(default)]
    requires: Vec<Level>,
    /// The numbers of the picture modes mean this only while the monitor has this level.
    only_while: Option<Fact>,
    note: String,
    picture_mode: Modes,
    #[serde(default)]
    settings: Vec<Candidate>,
    /// Of two with the same name, the first one that the monitor can show counts.
    looks: Vec<StartingLook>,
}

#[derive(Debug, Deserialize)]
struct Fact {
    code: Code,
    level: Level,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Modes {
    code: Code,
    #[serde(default)]
    listing: Listing,
    modes: Vec<FamilyMode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FamilyMode {
    level: Level,
    name: String,
    #[serde(default)]
    locks: Vec<SettingId>,
    /// A monitor with this mode does not have the other one, even if it lists both.
    replaces: Option<Level>,
}

/// A setting that the monitor may have. Of two with the same id, the first one that it confirms counts.
#[derive(Debug, Deserialize)]
struct Candidate {
    #[serde(flatten)]
    setting: Setting,
    #[serde(default)]
    listing: Listing,
}

/// Where a monitor says which levels a code has.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Listing {
    /// In its answer.
    #[default]
    Answer,
    /// In its answer, or nowhere. Then its present level must be enough.
    Optional,
    /// In the bits of other codes, 16 in each. A bit stands for a level.
    Masks { codes: Vec<Code>, bits: Vec<(usize, Level)> },
}

type Read<'a> = &'a mut dyn FnMut(Code) -> Option<Reading>;

/// The description that a maker's table gives this monitor. None: no table fits. `standard` is what it gets without one.
pub fn find(standard: &Description, capabilities: &Capabilities, read: Read) -> Option<Description> {
    let names = || capabilities.model.iter().chain([&standard.name]).flat_map(|name| name.split_whitespace());
    let families = FILES.iter().map(|text| toml::from_str::<Family>(text).expect("a test checks every file"));
    families
        .filter(|family| family.fits(&standard.model, names()))
        .find_map(|family| family.describe(standard, capabilities, &mut *read))
}

impl Family {
    fn fits<'a>(&self, model: &ModelId, mut words: impl Iterator<Item = &'a str>) -> bool {
        self.makers.iter().any(|maker| maker == model.maker())
            && (self.names.is_empty() || words.any(|word| self.names.iter().any(|start| word.starts_with(start))))
    }

    fn describe(self, standard: &Description, capabilities: &Capabilities, read: Read) -> Option<Description> {
        if let Some(Fact { code, level }) = self.only_while
            && read(code)?.level != level
        {
            return None;
        }
        let mut picture = self.picture_mode.confirmed(&self.requires, capabilities, read)?;
        let own: Vec<SettingId> = self.settings.iter().map(|candidate| candidate.setting.id.clone()).collect();
        let mut settings: Vec<Setting> = Vec::new();
        for candidate in self.settings {
            if !settings.iter().any(|known| known.id == candidate.setting.id) {
                settings.extend(candidate.confirmed(capabilities, read));
            }
        }
        // Where the maker's levels have other names, the standard ones are wrong, also when the setting is not confirmed.
        settings.extend(standard.settings.iter().filter(|setting| !own.contains(&setting.id)).cloned());
        let all = settings.clone();
        let is_met = |need: &Need| all.iter().any(|other| other.id == need.setting && other.accepts(need.level));
        settings.retain(|setting| setting.needs.as_ref().is_none_or(is_met));
        for mode in &mut picture.modes {
            mode.locks.retain(|id| settings.iter().any(|setting| setting.id == *id));
        }
        let picture_mode = Some(picture);
        let description =
            Description { note: self.note, picture_mode, settings, looks: self.looks, ..standard.clone() };
        Some(description.with_usable_looks())
    }
}

impl Modes {
    /// The modes that the monitor has. None: these are not its numbers.
    fn confirmed(self, requires: &[Level], capabilities: &Capabilities, read: Read) -> Option<PictureMode> {
        let listed = self.listing.levels(self.code, capabilities, read)?;
        // Some monitors keep the colour space in the upper half of this number, and a mode alone would reset it.
        if listed.iter().any(|level| level.0 > 0xFF) {
            return None;
        }
        let is_listed = |mode: &FamilyMode| listed.is_empty() || listed.contains(&mode.level);
        let found: Vec<FamilyMode> = self.modes.into_iter().filter(is_listed).collect();
        let replaced: Vec<Level> = found.iter().filter_map(|mode| mode.replaces).collect();
        let found = found.into_iter().filter(|mode| !replaced.contains(&mode.level));
        let modes: Vec<Mode> = found
            .map(|FamilyMode { level, name, locks, .. }| Mode { level, name, locks, levels: Levels::new() })
            .collect();
        let has = |level: &Level| modes.iter().any(|mode| mode.level == *level);
        let fits = requires.iter().all(has) && has(&read(self.code)?.level);
        fits.then_some(PictureMode { code: self.code, modes })
    }
}

impl Candidate {
    /// The setting with the levels that the monitor has. None: it does not have it.
    fn confirmed(self, capabilities: &Capabilities, read: Read) -> Option<Setting> {
        let mut setting = self.setting;
        let listed = self.listing.levels(setting.code, capabilities, read)?;
        let now = read(setting.code)?;
        match &mut setting.scale {
            Scale::Choices(choices) => {
                choices.retain(|choice| listed.is_empty() || listed.contains(&choice.level));
                if choices.len() < 2 {
                    return None;
                }
            }
            Scale::Slider { highest, .. } if now.highest.0 > 0 => *highest = now.highest.min(*highest),
            Scale::Slider { .. } => {}
        }
        // Only the list can tell a setting that is off right now from one that the monitor doesn't have.
        let fits = setting.accepts(now.level) || !listed.is_empty() && setting.is_off(now.level);
        fits.then_some(setting)
    }
}

impl Listing {
    /// The levels that the monitor lists. Empty: it does not say which. None: it does not have this code.
    fn levels(&self, code: Code, capabilities: &Capabilities, read: Read) -> Option<Vec<Level>> {
        let answer = capabilities.supports(code.get()).map(|code| code.values.iter().copied().map(Level).collect());
        match self {
            Listing::Answer => answer,
            Listing::Optional => Some(answer.unwrap_or_default()),
            Listing::Masks { codes, bits } => {
                let masks: Vec<u16> = codes.iter().map(|&code| read(code).map_or(0, |mask| mask.level.0)).collect();
                let is_set = |bit: usize| masks[bit / 16] >> (bit % 16) & 1 == 1;
                let levels: Vec<Level> = bits.iter().filter(|(bit, _)| is_set(*bit)).map(|(_, level)| *level).collect();
                Some(levels).filter(|levels| !levels.is_empty())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vendors;

    /// The start of what the monitors of one maker answer. The rest of it is the same for every test here.
    const ASUS: &str = "(prot(monitor)vcp(10 12 14(03 04 05 06 07 08 09 0B) 16 18 1A ";
    const NEW: &str =
        "72(50 64 78 8C A0) 8A DC(01 02 03 04 05 06 07 08 09 0A) E0 E5(00 01 02 03 04) E6(00 01 02 03 04)))";
    const LG: &str =
        "(model(GN800)vcp(10 12 14(05 08 0B ) 16 18 1A 4D 4E 4F 15(01 06 11 13 14) F7(00 01 02 03) F9 FE))";
    const AOC: &str = "(model(CQ27G2)vcp(10 12 14(01 05 06 08 0B) 16 18 1A DC(00 0B 0C 0D 0E 0F 10) FF))";
    const SAMSUNG: &str = "(model(SEC)vcp(10 12 14(03 04 05 07 08 0B) 16 18 1A DC(00 01 02 03 04) FF))";
    const LG_LEVELS: [(u8, u16); 8] =
        [(0x15, 45), (0x4D, 0x8002), (0x4F, 7042), (0x72, 0x7800), (0x7A, 0xF0), (0x14, 11), (0x6A, 0x20F), (0xF9, 30)];

    /// What Toneflip makes of a monitor with this name, answer and levels. Any other code of its answer has the level 50.
    /// It does not say how high a code goes that it does not list.
    fn find(model: &str, name: &str, answer: &str, levels: &[(u8, u16)]) -> Option<Description> {
        let (model, capabilities) = (ModelId::new(model).unwrap(), Capabilities::parse(answer));
        let mut read = |code: Code| {
            let known = levels.iter().find(|(known, _)| *known == code.get()).map(|(_, level)| *level);
            let is_listed = capabilities.supports(code.get()).is_some();
            let level = known.or(is_listed.then_some(50))?;
            let highest = if code.get() == 0xF9 { 255 } else { 100 };
            Some(Reading { level: Level(level), highest: Level(if is_listed { highest } else { 0 }) })
        };
        let (long, short) = vendors::names(&model, name, capabilities.model.as_deref());
        let standard = Description::standard(model, long, short, &capabilities, |code| Some(read(code)?.highest));
        let found = super::find(&standard, &capabilities, &mut read)?;
        assert_eq!(found.check(), Ok(()));
        let looks: Vec<&str> = found.looks.iter().map(|look| look.name.as_str()).collect();
        assert_eq!(looks, ["Neutral", "Brighter shadows", "Deeper blacks", "More contrast"]);
        Some(found)
    }

    fn asus(name: &str, answer: &str, levels: &[(u8, u16)]) -> Option<Description> {
        find("AUS0001", name, &format!("{ASUS}{answer}"), levels)
    }

    fn modes(description: &Description) -> Vec<u16> {
        description.picture_mode.as_ref().unwrap().modes.iter().map(|mode| mode.level.0).collect()
    }

    /// Each setting with its levels, or with its highest one.
    fn settings(description: &Description) -> Vec<String> {
        let line = |setting: &Setting| match &setting.scale {
            Scale::Choices(choices) => {
                let levels: Vec<String> = choices.iter().map(|choice| choice.level.0.to_string()).collect();
                format!("{} {}", setting.id.as_str(), levels.join(","))
            }
            Scale::Slider { highest, .. } => format!("{} to {}", setting.id.as_str(), highest.0),
        };
        description.settings.iter().map(line).collect()
    }

    fn notes(description: &Description) -> Vec<&str> {
        description.looks.iter().map(|look| look.note.as_str()).collect()
    }

    #[test]
    fn every_table_is_valid() {
        assert_eq!(FILES.len(), 5);
        for text in FILES {
            let family = toml::from_str::<Family>(text).unwrap();
            let masks = family.settings.iter().map(|setting| &setting.listing).chain([&family.picture_mode.listing]);
            for listing in masks {
                if let Listing::Masks { codes, bits } = listing {
                    assert!(bits.iter().all(|(bit, _)| bit / 16 < codes.len()), "a bit is in none of the codes");
                }
            }
        }
    }

    #[test]
    fn an_asus_gets_the_modes_and_levels_that_it_lists() {
        let levels = [(0xDC, 4), (0x72, 120), (0xE5, 0), (0x14, 11)];
        let found = asus("XG27AQ", NEW, &levels).unwrap();
        assert_eq!(modes(&found), [1, 2, 4, 5, 6, 7, 8, 9, 10], "10 replaces 3, as on the XG27ACMG");
        let rest = ["red to 100", "green to 100", "blue to 100", "brightness to 100", "contrast to 100"];
        let first =
            ["gamma 80,100,120,140,160", "shadow-boost 0,1,2,3,4", "saturation to 100", "temperature 3,4,5,6,7,8,9,11"];
        assert_eq!(settings(&found), [&first[..], &rest].concat());
        assert_eq!(notes(&found), ["sRGB mode", "Gamma 1.8, Shadow Boost 2", "Gamma 2.6", "Contrast 90"]);
        assert!(found.note.contains("Nobody has tested them"));

        // The PG32UCDP has fewer of them, and its answer has more settings than Toneflip knows.
        let few = "72(50 78 96) 8A DC(01 02 03 04 05 06 07 08 09) E5(00 01 02 03) EF F1))";
        let found = asus("PG32UCDP", few, &levels).unwrap();
        assert_eq!(modes(&found), (1..=9).collect::<Vec<u16>>());
        assert_eq!(settings(&found)[..2], ["gamma 80,120,150", "shadow-boost 0,1,2,3"]);
        assert_eq!(notes(&found)[2], "Gamma 2.5");

        // The VG34VQ3B does not list gamma, but answers it. A monitor without gamma does not.
        let no_gamma = "DC(01 02 03 04 05 06 07 08) E5(00 01 02 03)))";
        assert_eq!(settings(&asus("VG34VQ3B", no_gamma, &levels).unwrap())[0], "gamma 80,100,120,140,150,160");
        let found = asus("VG34VQ3B", no_gamma, &[(0xDC, 4), (0xE5, 0)]).unwrap();
        assert_eq!(settings(&found)[0], "shadow-boost 0,1,2,3");
        assert_eq!(notes(&found)[1..3], ["Shadow Boost 2", "Graphics card gamma 0.85"]);
    }

    #[test]
    fn an_asus_that_does_not_fit_keeps_the_standard_settings() {
        let fits = |name: &str, answer: &str, mode: u16| asus(name, answer, &[(0xDC, mode)]).is_some();
        assert!(fits("ROG XG27AQ", NEW, 4));
        assert!(!fits("VX2758", NEW, 4), "another line has other names for the same numbers");
        assert!(!fits("XG27AQ", NEW, 0x0104), "the upper half is the colour space");
        assert!(!fits("XG27ACDMS", "DC(0000 0100 0200 01 02 04 05 06 07 08 09 0A)))", 4));
        assert!(!fits("VG328QA1A", "DC(00 02 03 05 )))", 5), "Racing alone is not enough");
        assert!(!fits("XG27AQ", "E5(00 01)))", 4));
        assert!(find("XYZ0001", "XG27AQ", &format!("{ASUS}{NEW}"), &[(0xDC, 4)]).is_none());
        assert!(find("AUS0001", "", &format!("(model(XG27AQ){}{NEW}", &ASUS[1..]), &[(0xDC, 4)]).is_some());
    }

    #[test]
    fn an_older_asus_has_other_numbers() {
        let answer = "8A DC(0B 11 03 12 13 0D 14) E0 E5(00 01)))";
        let found = asus("VG27AQ", answer, &[(0xDC, 0x11), (0x72, 0x7800), (0x14, 11)]).unwrap();
        assert_eq!(modes(&found), [3, 11, 13, 17, 18, 19, 20]);
        assert_eq!(settings(&found)[..2], ["gamma 20480,25600,30720,35840,38400,40960", "saturation to 100"]);
        assert_eq!(notes(&found)[..2], ["sRGB mode", "Gamma 1.8"]);
        let answer = "72(50 78 96) DC(03 0B 0D 0E 11 12 13 14 20)))";
        let found = asus("PG49WCD", answer, &[(0xDC, 0x11), (0x72, 120)]).unwrap();
        assert_eq!(
            (modes(&found).len(), &settings(&found)[0][..]),
            (8, "gamma 80,120,150"),
            "nobody knows its mode 32"
        );
    }

    #[test]
    fn a_setting_with_only_one_level_is_no_choice() {
        let found = asus("XG27AQ", &NEW.replace("E5(00 01 02 03 04)", "E5(00)"), &[(0xDC, 10), (0xE5, 0)]).unwrap();
        assert_eq!(settings(&found)[0], "saturation to 100");
    }

    #[test]
    fn a_setting_that_is_off_right_now_needs_a_list() {
        let with = |level: u16| asus("XG27AQ", NEW, &[(0xDC, 10), (0xE5, level)]).unwrap();
        assert_eq!(settings(&with(0xFE))[0], "shadow-boost 0,1,2,3,4");
        assert_eq!(settings(&with(9))[0], "saturation to 100", "9 means something else on this monitor");
    }

    #[test]
    fn an_lg_has_its_modes_in_bit_masks() {
        let lg = |levels: &[(u8, u16)]| find("GSM5BBF", "27GN800", LG, levels);
        let found = lg(&LG_LEVELS).unwrap();
        assert_eq!(modes(&found), [45, 46, 30, 31, 49, 1, 39, 15]);
        let expected = ["gamma 25600,30720,35840,40960", "shadow-boost to 100", "temperature 3,5,9,11", "red to 100"];
        assert_eq!(settings(&found)[..4], expected);
        assert_eq!(notes(&found)[1], "Gamma mode 1, Black Stabilizer 70");

        let changed =
            |code: u8, level: u16| lg(&LG_LEVELS.map(|(known, old)| (known, if known == code { level } else { old })));
        assert_eq!(settings(&changed(0xF9, 255).unwrap())[1], "temperature 3,5,9,11", "255: it does not have it");
        let manual = changed(0x14, 65502).unwrap();
        let expected = ["gamma 25600,30720,35840,40960", "shadow-boost to 100", "brightness to 100", "contrast to 100"];
        assert_eq!(settings(&manual), expected, "red, green and blue need the custom temperature");
        assert!(changed(0x4F, 0).is_none(), "no Gamer 1");
        assert!(lg(&[(0x15, 45)]).is_none());
    }

    #[test]
    fn an_aoc_locks_brightness_in_its_game_modes() {
        let found = find("AOC2702", "CQ27G2", AOC, &[(0xDC, 0), (0x14, 11)]).unwrap();
        assert_eq!(modes(&found), [0, 11, 12, 13, 14, 15, 16]);
        let locks = |mode| found.mode(Level(mode)).unwrap().locks.iter().map(SettingId::as_str).collect::<Vec<_>>();
        assert_eq!((locks(0), locks(11)), (vec![], vec!["brightness", "contrast"]));
        assert_eq!(notes(&found)[..2], ["Game mode off", "Graphics card gamma 1.20"]);
        let no_contrast = find("AOC2702", "CQ27G2", &AOC.replace(" 12 ", " "), &[(0xDC, 0)]).unwrap();
        assert_eq!(no_contrast.mode(Level(11)).unwrap().locks.len(), 1);
    }

    #[test]
    fn a_samsung_must_answer_codes_that_it_does_not_list() {
        let samsung = |levels: &[(u8, u16)]| find("SAM7346", "Odyssey G60SD", SAMSUNG, levels);
        let found = samsung(&[(0xE4, 0), (0x2D, 8), (0x2F, 5), (0x14, 4)]).unwrap();
        assert_eq!(modes(&found), (0..=9).collect::<Vec<u16>>());
        assert_eq!(settings(&found)[..3], ["shadow-boost to 10", "temperature 3,4,5,7,8,11", "red to 100"]);
        assert_eq!(notes(&found)[1], "Black Equalizer 8");
        assert!(samsung(&[(0xE4, 1), (0x2D, 8)]).is_none(), "in AV mode, the numbers have other names");
        assert!(samsung(&[(0xE4, 0)]).is_none());
        assert!(samsung(&[]).is_none());
        let off = samsung(&[(0xE4, 0), (0x2D, 8), (0x2F, 0xFD)]).unwrap();
        assert_eq!(settings(&off)[0], "temperature 3,4,5,7,8,11");
    }
}
