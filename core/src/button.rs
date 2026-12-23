#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    L1,
    L2,
    L3,
    R1,
    R2,
    R3,
}

impl Button {
    pub const COUNT: usize = 6;
    pub const ALL: [Self; Self::COUNT] =
        [Self::L1, Self::L2, Self::L3, Self::R1, Self::R2, Self::R3];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
        }
    }
}
