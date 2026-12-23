//! The text file with which a user can help to add a monitor model.

use crate::capabilities::{Capabilities, Supported};
use crate::code::Code;
use crate::hardware::{Connected, Reading};
use std::fmt::Write;

/// Codes that a description file or a maker's table can use. Only these are read.
const USEFUL: [(u8, &str); 24] = [
    (0x10, "Brightness"),
    (0x12, "Contrast"),
    (0x14, "Colour temperature"),
    (0x16, "Red"),
    (0x18, "Green"),
    (0x1A, "Blue"),
    (0x15, "LG picture mode"),
    (0x2D, "Samsung mode"),
    (0x2F, "Samsung shadows"),
    (0x45, "LG mode list"),
    (0x47, "LG mode list"),
    (0x4D, "LG mode list"),
    (0x4E, "LG mode list"),
    (0x4F, "LG mode list"),
    (0x6A, "LG colour list"),
    (0x72, "Gamma"),
    (0x7A, "LG gamma list"),
    (0x87, "Sharpness"),
    (0x8A, "Saturation"),
    (0xDC, "Picture mode"),
    (0xE0, "Often overdrive"),
    (0xE5, "Often shadows"),
    (0xE6, "Often blue light"),
    (0xF9, "LG shadows"),
];

/// Useful codes that the monitors of a maker answer without listing them.
const UNLISTED: [(&str, &[u8]); 2] = [("GSM", &[0x6A, 0x72, 0x7A]), ("SAM", &[0x2D, 0x2F])];

/// Writes the report from the parsed answer only, so nothing unexpected gets into it.
pub fn write(
    connected: &Connected,
    capabilities: &Capabilities,
    read: &mut dyn FnMut(Code) -> Option<Reading>,
) -> String {
    let mut text = format!(
        "Toneflip monitor report\n\n\
         Hardware code: {}\nName: {}\nModel: {}\nStandard: MCCS {}\n\n\
         This is what the monitor says about itself. It has no serial number in it.\n\
         Toneflip has not sent it anywhere. Read it, and share it if you want this model to get full support.\n\n\
         Code  Now  Highest  Meaning             Values that the monitor lists\n",
        connected.model.as_str(),
        connected.name,
        capabilities.model.as_deref().unwrap_or("not given"),
        capabilities.version.as_deref().unwrap_or("not given"),
    );
    let maker = UNLISTED.iter().find(|(maker, _)| *maker == connected.model.maker());
    let unlisted =
        maker.into_iter().flat_map(|(_, codes)| *codes).filter(|code| capabilities.supports(**code).is_none());
    let unlisted: Vec<Supported> = unlisted.map(|&code| Supported { code, values: Vec::new() }).collect();
    for supported in capabilities.codes.iter().chain(&unlisted) {
        let meaning = USEFUL.iter().find(|(code, _)| *code == supported.code).map(|(_, name)| *name);
        let code = Code::try_from(supported.code).ok();
        let reading = meaning.and(code).and_then(&mut *read);
        let number = |value: Option<u16>| value.map_or(String::new(), |value| value.to_string());
        let (now, highest) = (reading.map(|found| found.level.0), reading.map(|found| found.highest.0));
        let meaning = if code.is_none() { "Never used" } else { meaning.unwrap_or_default() };
        let values: Vec<String> = supported.values.iter().map(|value| format!("{value:X}")).collect();
        let line = format!(
            "{:02X}    {:>3}  {:>7}  {meaning:<18}  {}",
            supported.code,
            number(now),
            number(highest),
            values.join(" ")
        );
        writeln!(text, "{}", line.trim_end()).expect("writing to a text can't fail");
    }
    if !unlisted.is_empty() {
        text.push_str("\nThe monitor does not list the last codes. Other models of its maker answer them.\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Level;
    use crate::names::ScreenId;

    #[test]
    fn lists_what_the_monitor_supports_without_its_serial_number() {
        let answer =
            include_str!("../../../monitors/captured/lenovo-t24h-20.txt").replace("mswhql(1)", "serial(V90ABCDE)");
        let screen = ScreenId::new(crate::fake::LENOVO);
        let connected =
            Connected { model: screen.model().unwrap(), screen, number: 2, name: "T24h-20".into(), hdr: false };
        let mut read = Vec::new();
        let report = write(&connected, &Capabilities::parse(&answer), &mut |code| {
            read.push(code.get());
            Some(Reading { level: Level(75), highest: Level(100) })
        });
        for line in [
            "Hardware code: LEN61F0\nName: T24h-20\nModel: ThinkVision T24h-20\nStandard: MCCS 2.2\n",
            "\n10     75      100  Brightness\n",
            "\n14     75      100  Colour temperature  1 5 6 8 B 12\n",
            "\nD6                  Never used          1 5\n",
            "\nDF\n",
        ] {
            assert!(report.contains(line), "{line:?} is missing in:\n{report}");
        }
        assert!(!report.contains("V90ABCDE") && !report.contains("UID"));
        assert_eq!(read, [0x10, 0x12, 0x14, 0x16, 0x18, 0x1A, 0xE0]);
        assert!(
            write(&connected, &Capabilities::default(), &mut |_| None)
                .contains("Model: not given\nStandard: MCCS not given")
        );
    }

    #[test]
    fn asks_an_lg_for_the_codes_that_it_does_not_list() {
        let screen = ScreenId::new(r"\\?\DISPLAY#GSM5BBF#5&1a2b&0&UID3#{e6f0}");
        let connected = Connected { model: screen.model().unwrap(), screen, number: 1, name: "LG".into(), hdr: false };
        let answer = Capabilities::parse("(vcp(10 15(01 06) 72 F9 FE))");
        let mut read = Vec::new();
        let report = write(&connected, &answer, &mut |code| {
            read.push(code.get());
            (code.get() != 0x7A).then_some(Reading { level: Level(45), highest: Level(255) })
        });
        assert_eq!(read, [0x10, 0x15, 0x72, 0xF9, 0x6A, 0x7A]);
        assert!(report.contains("\n15     45      255  LG picture mode     1 6\n"), "{report}");
        assert!(
            report.contains("\n7A                  LG gamma list\n\nThe monitor does not list the last codes."),
            "{report}"
        );
    }
}
