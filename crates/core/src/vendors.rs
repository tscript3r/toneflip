//! Readable names for monitors that have no description file.

use crate::names::ModelId;

/// Makers by the first three letters of the hardware code.
const VENDORS: [(&str, &str); 24] = [
    ("ACI", "ASUS"),
    ("ACR", "Acer"),
    ("AOC", "AOC"),
    ("APP", "Apple"),
    ("AUS", "ASUS"),
    ("BNQ", "BenQ"),
    ("DEL", "Dell"),
    ("EIZ", "EIZO"),
    ("ENC", "EIZO"),
    ("GBT", "Gigabyte"),
    ("GSM", "LG"),
    ("HPN", "HP"),
    ("HWP", "HP"),
    ("IVM", "iiyama"),
    ("LEN", "Lenovo"),
    ("MED", "Medion"),
    ("MSI", "MSI"),
    ("NEC", "NEC"),
    ("PHL", "Philips"),
    ("SAM", "Samsung"),
    ("SHP", "Sharp"),
    ("SNY", "Sony"),
    ("VSC", "ViewSonic"),
    ("XMI", "Xiaomi"),
];

/// The long and the short name. `own` is the name the monitor gives itself, `answer` the one in its capabilities.
pub fn names(model: &ModelId, own: &str, answer: Option<&str>) -> (String, String) {
    let code = &model.as_str()[..3];
    let vendor = VENDORS.iter().find(|(known, _)| *known == code).map(|(_, name)| *name);
    let short = |name: &str| {
        let without = |start: &str| name.get(..start.len()).filter(|found| found.eq_ignore_ascii_case(start));
        let start = vendor.and_then(without).or_else(|| without(&format!("{code} "))).map_or(0, str::len);
        name[start..].trim().to_owned()
    };
    let (own, answer) = (short(own), short(answer.unwrap_or_default()));
    let short = [&own, &answer].into_iter().find(|name| !name.is_empty()).map_or(model.as_str(), String::as_str);
    // The answer is often longer, but only one that has the short name in it is about this model.
    let long = if answer.contains(short) { &answer } else { short };
    (vendor.map_or(long.to_owned(), |vendor| format!("{vendor} {long}")), short.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_monitor_gets_its_makers_name_once() {
        let long_and_short = |model: &str, own: &str, answer: Option<&str>| {
            let (long, short) = names(&ModelId::new(model).unwrap(), own, answer);
            format!("{long} / {short}")
        };
        for (model, own, answer, expected) in [
            ("LEN61F0", "T24h-20", Some("ThinkVision T24h-20"), "Lenovo ThinkVision T24h-20 / T24h-20"),
            ("LEN61F0", "LEN T24h-20", None, "Lenovo T24h-20 / T24h-20"),
            ("DEL41A8", "DELL U2720Q", Some("U2720Q"), "Dell U2720Q / U2720Q"),
            ("GSM5BBF", "LG ULTRAGEAR", Some("LCD"), "LG ULTRAGEAR / ULTRAGEAR"),
            ("SAM0F9C", "", Some("Odyssey G7"), "Samsung Odyssey G7 / Odyssey G7"),
            ("XYZ0001", "", None, "XYZ0001 / XYZ0001"),
            ("XYZ0001", "Écran", None, "Écran / Écran"),
        ] {
            assert_eq!(long_and_short(model, own, answer), expected);
        }
    }
}
