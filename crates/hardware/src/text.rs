//! Windows' texts: UTF-16 that ends with a zero.

/// The text in a buffer, up to its zero.
pub fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&unit| unit == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

pub fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_survives_the_way_to_windows_and_back() {
        assert_eq!(from_wide(&to_wide("Señor")), "Señor");
        assert_eq!(from_wide(&[65, 66]), "AB");
        assert_eq!(from_wide(&[]), "");
    }
}
