/// The notes of the board from C to c3 in hertz, with `c2#` as low as it is there.
const NOTES: [(&str, u16); 38] = [
    ("r", 0),
    ("C", 131),
    ("C#", 139),
    ("D", 147),
    ("D#", 156),
    ("E", 165),
    ("F", 175),
    ("F#", 185),
    ("G", 196),
    ("G#", 208),
    ("A", 220),
    ("A#", 233),
    ("H", 247),
    ("c", 262),
    ("c#", 277),
    ("d", 294),
    ("d#", 313),
    ("e", 330),
    ("f", 349),
    ("f#", 370),
    ("g", 392),
    ("g#", 415),
    ("a", 440),
    ("a#", 466),
    ("h", 494),
    ("c2", 523),
    ("c2#", 524),
    ("d2", 587),
    ("d2#", 622),
    ("e2", 659),
    ("f2", 698),
    ("f2#", 740),
    ("g2", 784),
    ("g2#", 831),
    ("a2", 880),
    ("a2#", 932),
    ("h2", 988),
    ("c3", 1046),
];

/// Converts a note such as `C#`, `c` or `c2#` to hertz. A rest is 0.
pub fn frequency(note: &str) -> Option<f64> {
    let (_, frequency) = NOTES.iter().find(|(name, _)| *name == note)?;
    Some((*frequency).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_frequencies() {
        assert_eq!(frequency("a"), Some(440.0));
        assert_eq!(frequency("r"), Some(0.0));
        for unknown in ["", "x", "c4", "C2", "c##", " c", "ä"] {
            assert_eq!(frequency(unknown), None, "{unknown}");
        }
    }
}
