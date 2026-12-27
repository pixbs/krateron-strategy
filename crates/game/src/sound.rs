//! The sounds and when they are due.

/// One sound. A shell plays the file with its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Tap,
    No,
    Choose,
    Step,
    /// The claims of one turn, counted from 0: five pitches that make a small tune.
    Claim(u8),
    Build,
    Rank,
    Take,
    Dark,
    BaseTaken,
    Turn,
    Rival,
    Win,
    Loss,
}

impl Sound {
    /// One for each file.
    pub const ALL: [Self; 18] = [
        Self::Tap,
        Self::No,
        Self::Choose,
        Self::Step,
        Self::Claim(0),
        Self::Claim(1),
        Self::Claim(2),
        Self::Claim(3),
        Self::Claim(4),
        Self::Build,
        Self::Rank,
        Self::Take,
        Self::Dark,
        Self::BaseTaken,
        Self::Turn,
        Self::Rival,
        Self::Win,
        Self::Loss,
    ];

    /// The name of its file, without the ending.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tap => "tap",
            Self::No => "no",
            Self::Choose => "choose",
            Self::Step => "step",
            Self::Claim(count) => ["claim-1", "claim-2", "claim-3", "claim-4", "claim-5"][count as usize % 5],
            Self::Build => "build",
            Self::Rank => "rank",
            Self::Take => "take",
            Self::Dark => "dark",
            Self::BaseTaken => "base-taken",
            Self::Turn => "turn",
            Self::Rival => "rival",
            Self::Win => "win",
            Self::Loss => "loss",
        }
    }
}
