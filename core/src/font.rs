use font8x8::{BASIC_FONTS, LATIN_FONTS, UnicodeFonts};

/// The 8x8 bitmap of a character, one byte per row, least significant bit left.
pub fn glyph(c: char) -> Option<[u8; 8]> {
    BASIC_FONTS.get(c).or_else(|| LATIN_FONTS.get(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_ascii_and_umlauts() {
        assert!(('!'..='~').all(|c| glyph(c).is_some_and(|rows| rows != [0; 8])));
        assert!("äöüÄÖÜ".chars().all(|c| glyph(c).is_some()));
        assert_eq!(glyph('漢'), None);
    }
}
