//! The sounds and when they are due.

use rules::{Cover, Event};

use crate::Output;

/// No more at once.
const MOST: usize = 2;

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

/// Hears what happens in a match, for one side.
#[derive(Default)]
pub(crate) struct Ear {
    /// Claims of this turn that were heard.
    claims: u8,
}

impl Ear {
    /// The sounds of one picture, the most important first. Several claims are one.
    pub fn hear(&mut self, events: &[Event]) -> Vec<Sound> {
        let any = |found: fn(&Event) -> bool| events.iter().any(found);
        let base = any(|e| matches!(e, Event::BaseTaken { .. }));
        let built = |e: &Event| {
            let Event::Cleared { cover, .. } = e else { return false };
            matches!(cover, Cover::Panels | Cover::Drill | Cover::Tower | Cover::High)
        };
        let taken = events.iter().any(built) || any(|e| matches!(e, Event::Taken { .. }));
        let claimed = any(|e| matches!(e, Event::Claimed { .. }));
        let due = [
            (base, Sound::BaseTaken),
            (taken && !base, Sound::Take),
            (any(|e| matches!(e, Event::Dark { .. })), Sound::Dark),
            (any(|e| matches!(e, Event::Ranked { .. })), Sound::Rank),
            (any(|e| matches!(e, Event::Made { .. })), Sound::Build),
            (claimed, Sound::Claim(self.claims)),
            (!claimed && any(|e| matches!(e, Event::Moved { .. })), Sound::Step),
        ];
        self.claims = (self.claims + u8::from(claimed)) % 5;
        if any(|e| matches!(e, Event::Turn { .. })) {
            self.claims = 0;
        }
        due.into_iter().filter(|(due, _)| *due).map(|(_, sound)| sound).take(MOST).collect()
    }
}

impl Output {
    /// Off means off, for the motor too. It answers only what the player did.
    pub(crate) fn settle(&mut self, on: bool) {
        self.sounds.truncate(if on { MOST } else { 0 });
        self.soft.truncate(if on { MOST - self.sounds.len() } else { 0 });
        let strength = |sound: &Sound| match sound {
            Sound::Step | Sound::Claim(_) => Some(1),
            Sound::Take | Sound::BaseTaken => Some(2),
            Sound::Win => Some(3),
            _ => None,
        };
        self.tap = self.sounds.iter().filter_map(strength).max();
    }

    /// For a border: one name a line, and "half" behind it if it is half as loud. They are gone after that.
    pub fn sound_text(&mut self) -> String {
        let loud = std::mem::take(&mut self.sounds).into_iter().map(|sound| sound.name().to_string());
        let soft = std::mem::take(&mut self.soft).into_iter().map(|sound| format!("{} half", sound.name()));
        loud.chain(soft).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use crate::{Game, Input, Screen};

    /// What is heard while blue attacks, and the taps of the motor.
    fn attack() -> (Vec<String>, Vec<u8>) {
        let mut game = Game::scene("rival").unwrap();
        game.input(Input::Screen(Screen { width: 780, height: 1688, ..Screen::default() }));
        let (mut heard, mut taps) = (Vec::new(), Vec::new());
        for _ in 0..100 {
            let mut output = game.frame(0.1);
            taps.extend(output.tap);
            assert!(output.sounds.len() + output.soft.len() <= super::MOST);
            heard.extend(output.sound_text().lines().map(String::from));
        }
        (heard, taps)
    }

    #[test]
    fn a_rival_is_half_as_loud_and_never_felt() {
        let (heard, taps) = attack();
        assert_eq!(heard, ["rival half", "take half", "claim-1 half", "turn"]);
        assert!(taps.is_empty());
    }
}
