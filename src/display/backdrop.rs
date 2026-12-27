use crate::device::Rgb;
use terminal_colorsaurus::{QueryOptions, background_color};

/// What is behind the LEDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    /// A dark terminal with this color
    Terminal(Rgb),
    /// A black board, because bright LEDs would be invisible on a light terminal.
    Board,
}

impl Backdrop {
    /// Asks the terminal for its color. Not all of them answer.
    pub fn detect() -> Option<Self> {
        const MAX_LIGHTNESS: f32 = 0.35;

        let color = background_color(QueryOptions::default()).ok()?;
        if color.perceived_lightness() > MAX_LIGHTNESS {
            return Some(Self::Board);
        }
        let (r, g, b) = color.scale_to_8bit();
        Some(Self::Terminal(Rgb(r, g, b)))
    }

    pub fn color(self) -> Rgb {
        match self {
            Self::Terminal(color) => color,
            Self::Board => Rgb::default(),
        }
    }

    /// The color of LEDs that are off
    pub fn unlit(self) -> Rgb {
        const STEP: u8 = 22;

        match self {
            Self::Terminal(Rgb(r, g, b)) => {
                let [r, g, b] = [r, g, b].map(|value| value.saturating_add(STEP));
                Rgb(r, g, b)
            }
            Self::Board => Rgb(38, 38, 42),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leds_that_are_off_are_always_lighter_by_the_same_amount() {
        let unlit = |r, g, b| Backdrop::Terminal(Rgb(r, g, b)).unlit();
        assert_eq!(unlit(0, 0, 0), Rgb(22, 22, 22));
        assert_eq!(unlit(40, 44, 52), Rgb(62, 66, 74));
    }
}
