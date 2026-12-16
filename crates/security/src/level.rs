/// How demanding a check is, on the scale fwupd's HSI uses (1 to 3 here).
///
/// Lower levels are the basics every machine should meet before the
/// higher ones mean anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    One,
    Two,
    Three,
}

impl Level {
    /// Every level, lowest first.
    #[must_use]
    pub fn ladder() -> [Level; 3] {
        [Level::One, Level::Two, Level::Three]
    }

    /// The level as a number, 1 to 3.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Level::One => 1,
            Level::Two => 2,
            Level::Three => 3,
        }
    }
}
