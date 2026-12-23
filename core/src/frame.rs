#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// The content of the 8x8 LED matrix, row by row from the top left.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frame([[Rgb; Self::SIZE]; Self::SIZE]);

impl Frame {
    pub const SIZE: usize = 8;
    pub const BYTES: usize = Self::SIZE * Self::SIZE * 3;

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::BYTES {
            return None;
        }
        let mut frame = Self::default();
        for (i, &[r, g, b]) in bytes.as_chunks().0.iter().enumerate() {
            frame.0[i / Self::SIZE][i % Self::SIZE] = Rgb(r, g, b);
        }
        Some(frame)
    }

    pub fn get(&self, x: usize, y: usize) -> Rgb {
        self.0[y][x]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_row_major() {
        let mut bytes = [0; Frame::BYTES];
        bytes[(2 * Frame::SIZE + 5) * 3] = 200;
        let frame = Frame::from_bytes(&bytes).unwrap();
        assert_eq!(frame.get(5, 2), Rgb(200, 0, 0));
        assert_eq!(frame.get(2, 5), Rgb::default());
    }

    #[test]
    fn rejects_wrong_length() {
        assert_eq!(Frame::from_bytes(&[0; 3]), None);
    }
}
