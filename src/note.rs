const C: f64 = 261.626; // Hz

/// Converts a note such as `C#`, `c` or `c2#` to hertz. A rest is 0.
pub fn frequency(note: &str) -> Option<f64> {
    if note == "r" {
        return Some(0.0);
    }
    let mut chars = note.chars();
    let name = chars.next()?;
    let semitone = match name.to_ascii_lowercase() {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'h' => 11,
        _ => return None,
    };
    let suffix = chars.as_str();
    let (octave, sharp) = match suffix.strip_suffix('#') {
        Some(octave) => (octave, 1),
        None => (suffix, 0),
    };
    let octave = match octave {
        "" | "2" | "3" if name.is_ascii_uppercase() => -1,
        "" => 0,
        "2" => 1,
        "3" => 2,
        _ => return None,
    };
    Some(C * 2_f64.powf(f64::from(octave) + f64::from(semitone + sharp) / 12.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_frequencies() {
        let notes = ["C", "c", "a", "c2", "c2#", "h2", "c3", "r"];
        let frequencies = notes.map(|note| frequency(note).unwrap().round());
        assert_eq!(
            frequencies,
            [131.0, 262.0, 440.0, 523.0, 554.0, 988.0, 1047.0, 0.0]
        );
        for unknown in ["", "x", "c4", "c##", "ä"] {
            assert_eq!(frequency(unknown), None, "{unknown}");
        }
    }
}
