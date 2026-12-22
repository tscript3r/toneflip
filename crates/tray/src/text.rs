//! Texts for Windows: UTF-16 that ends with a zero.

pub fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
