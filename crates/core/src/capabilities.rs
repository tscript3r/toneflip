//! What a monitor says about itself: one text with brackets inside brackets.

/// The parts of a monitor's answer that Toneflip uses. Anything else, such as a serial number, is dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub model: Option<String>,
    pub version: Option<String>,
    pub codes: Vec<Supported>,
}

/// A code the monitor knows, with the values it lists. Not every value works on every monitor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supported {
    pub code: u8,
    pub values: Vec<u16>,
}

impl Capabilities {
    /// Monitors often break the format a little, so this takes what it can read and skips the rest.
    pub fn parse(text: &str) -> Capabilities {
        let text = text.trim();
        let inside = text.strip_prefix('(').map_or(text, |rest| rest.strip_suffix(')').unwrap_or(rest));
        let mut found = Capabilities::default();
        for (name, content) in groups(inside) {
            match name {
                "model" => found.model = Some(content.trim().to_owned()).filter(|model| !model.is_empty()),
                "mccs_ver" => found.version = Some(content.trim().to_owned()),
                "vcp" => found.codes = codes(content),
                _ => {}
            }
        }
        found
    }

    pub fn supports(&self, code: u8) -> Option<&Supported> {
        self.codes.iter().find(|supported| supported.code == code)
    }
}

/// Splits `a(1)b c(2(3))` into `a`+`1`, `b`+nothing and `c`+`2(3)`.
fn groups(text: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let end = rest.find(|c: char| c == '(' || c == ')' || c.is_whitespace()).unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        let after = after.trim_start();
        let (content, after) =
            if after.starts_with('(') { bracket(after) } else { ("", after.trim_start_matches(')')) };
        found.push((name, content));
        rest = after.trim_start();
    }
    found
}

/// Takes the bracket that `text` starts with: what is inside, and what follows.
fn bracket(text: &str) -> (&str, &str) {
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return (&text[1..at], &text[at + 1..]);
        }
    }
    (&text[1..], "")
}

fn codes(text: &str) -> Vec<Supported> {
    let number = |name: &str| u16::from_str_radix(name, 16).ok();
    let code = |(name, content)| {
        let values = groups(content).into_iter().filter_map(|(value, _)| number(value)).collect();
        Some(Supported { code: u8::try_from(number(name)?).ok()?, values })
    };
    groups(text).into_iter().filter_map(code).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASUS: &str = include_str!("../../../monitors/captured/asus-xg27acmg.txt");
    const LENOVO: &str = include_str!("../../../monitors/captured/lenovo-t24h-20.txt");

    #[test]
    fn reads_what_the_two_real_monitors_answer() {
        let asus = Capabilities::parse(ASUS);
        assert_eq!((asus.model.as_deref(), asus.version.as_deref()), (Some("XG27ACMG"), Some("2.2")));
        assert_eq!(asus.supports(0xDC).unwrap().values, (1..=10).collect::<Vec<u16>>());
        assert!(asus.supports(0x10).unwrap().values.is_empty());
        assert_eq!(asus.supports(0xFC).unwrap().values, [0x4Fu16]);
        assert_eq!(asus.supports(0x99), None);

        let lenovo = Capabilities::parse(LENOVO);
        assert_eq!(lenovo.model.as_deref(), Some("ThinkVision T24h-20"));
        assert_eq!(lenovo.supports(0x14).unwrap().values, [1u16, 5, 6, 8, 11, 18]);
        assert_eq!(lenovo.supports(0xF7).unwrap().values, [4u16, 11]);
        assert_eq!(lenovo.codes.last().unwrap().code, 0xFD);
    }

    #[test]
    fn takes_what_it_can_from_a_broken_answer() {
        assert_eq!(Capabilities::parse(""), Capabilities::default());
        assert_eq!(Capabilities::parse("(model()vcp(").codes, []);
        let cut_off = Capabilities::parse("prot(monitor) model(X1)) vcp(10 zz 12(01 xx 02");
        assert_eq!(cut_off.model.as_deref(), Some("X1"));
        assert_eq!(cut_off.supports(0x12).unwrap().values, [1u16, 2]);
        assert_eq!(cut_off.codes.len(), 2);
    }
}
