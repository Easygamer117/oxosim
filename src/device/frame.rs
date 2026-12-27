#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Self = Self(0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255);

    /// Converts a color number such as `0xff8000`.
    pub fn from_number(number: i64) -> Self {
        let [.., r, g, b] = number.to_be_bytes();
        Self(r, g, b)
    }

    pub fn number(self) -> u32 {
        u32::from_be_bytes([0, self.0, self.1, self.2])
    }

    /// Divides all components by `factor`, keeping those above 0 at least at 1.
    pub fn reduced(self, factor: f64) -> Self {
        let reduce = |component: u8| match component {
            0 => 0,
            _ => ((f64::from(component) / factor) as u8).max(1),
        };
        Self(reduce(self.0), reduce(self.1), reduce(self.2))
    }
}

/// The content of the 8x8 LED matrix, row by row from the top left.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frame([[Rgb; Self::SIZE]; Self::SIZE]);

impl Frame {
    pub const SIZE: usize = 8;

    pub const fn black() -> Self {
        Self([[Rgb::BLACK; Self::SIZE]; Self::SIZE])
    }

    pub fn from_fn(mut color: impl FnMut(usize, usize) -> Rgb) -> Self {
        Self(std::array::from_fn(|y| {
            std::array::from_fn(|x| color(x, y))
        }))
    }

    pub fn get(&self, x: usize, y: usize) -> Rgb {
        self.0[y][x]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_colors_convert_to_each_other() {
        assert_eq!(Rgb::from_number(0x0a0b0c), Rgb(10, 11, 12));
        assert_eq!(Rgb::from_number(0x1ff0000), Rgb(255, 0, 0));
        assert_eq!(Rgb(10, 11, 12).number(), 0x0a0b0c);
    }

    #[test]
    fn reducing_keeps_colors_visible() {
        assert_eq!(Rgb(200, 5, 0).reduced(20.0), Rgb(10, 1, 0));
        assert_eq!(Rgb(200, 5, 0).reduced(0.5), Rgb(255, 10, 0));
    }
}
