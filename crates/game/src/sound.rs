//! The sounds and when they are due.

use kit::character::{Mood, Who};
use rules::{Cover, Event};

use crate::Output;

/// No more at once.
const MOST: usize = 3;
/// No more of them for what happens in one picture.
const EVENTS: usize = 2;
/// How much higher or lower in percent the sounds of a touch come, one after the other.
const PITCHES: [i8; 9] = [0, 3, -4, 5, -2, 2, -5, 4, -3];
/// Who has a voice, its name in the files, and how many notes it has, from low to high.
const VOICES: &[(Who, &str, u8)] = &[
    (Who::Ring, "ring", HEIGHTS),
    (Who::Hood, "hood", HEIGHTS),
    (Who::Pilot, "pilot", HEIGHTS + 1),
    (Who::Siren, "siren", 2 * HEIGHTS),
    (Who::Knight, "knight", HEIGHTS),
    (Who::Lid, "lid", 14),
    (Who::Hat, "hat", HEIGHTS),
    (Who::Cap, "cap", HEIGHTS + 1),
    (Who::Ticket, "ticket", HEIGHTS + 1),
    (Who::Harp, "harp", HEIGHTS),
    (Who::Kettle, "kettle", HEIGHTS + 1),
    (Who::Lamp, "lamp", HEIGHTS + 1),
    (Who::Bellows, "bellows", HEIGHTS + 1),
    (Who::Level, "level", 2 * HEIGHTS),
    (Who::Needle, "needle", HEIGHTS + 1),
    (Who::Cage, "cage", HEIGHTS),
    (Who::Plug, "plug", HEIGHTS + 1),
];
/// How many heights a voice has. The siren has each twice: it glides down, and up. So has the level: wood, and glass.
/// The machine has two tones for seven of its own.
const HEIGHTS: u8 = 12;
/// The last note of some, no letter: the key of the radio, the stamp of the officer, the bell of the ticket machine,
/// the whistle of the kettle, the lens of the lamp as it clicks on, the hammer of the smith,
/// the jump of the record, the click of the plug.
const MARK: u8 = HEIGHTS;
/// After so many letters the needle is back where it was.
const JUMPS: usize = 14;
/// Which of five notes a letter has, from a to z. Any will do, but always the same.
const LETTERS: &[u8; 26] = b"00214002412341300222424134";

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
    /// One note of somebody who speaks, counted from 0.
    Voice(Who, u8),
}

impl Sound {
    /// One for each file but those of the voices.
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

    /// All notes of all voices.
    pub fn voices() -> impl Iterator<Item = Self> {
        VOICES.iter().flat_map(|&(who, _, notes)| (0..notes).map(move |note| Self::Voice(who, note)))
    }

    /// The name of its file, without the ending.
    pub fn name(self) -> String {
        let name = match self {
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
            Self::Voice(who, note) => {
                let name = VOICES.iter().find(|voice| voice.0 == who).map_or("", |voice| voice.1);
                return format!("voice-{name}-{}", note + 1);
            }
        };
        name.into()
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
        let fallen = any(|e| matches!(e, Event::Fell { units, .. } if !units.is_empty()));
        let taken = events.iter().any(built) || fallen || any(|e| matches!(e, Event::Taken { .. }));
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
        due.into_iter().filter(|(due, _)| *due).map(|(_, sound)| sound).take(EVENTS).collect()
    }
}

/// Whose notes `who` has, and how many heights lower: the other ring speaks with the voice of the ring.
fn voice(who: Who) -> (Who, i32) {
    if who == Who::Other { (Who::Ring, 1) } else { (who, 0) }
}

/// The note `who` gives to the letter at `index` of a text, if that one is heard.
fn note(who: Who, mood: Mood, text: &str, index: usize) -> Option<Sound> {
    let (who, lower) = voice(who);
    VOICES.iter().find(|voice| voice.0 == who)?;
    let letter = text.chars().nth(index)?.to_ascii_lowercase();
    let last = index + 1 == text.chars().count();
    let word = || text.chars().take(index).filter(|is| *is == ' ').count();
    let marks = match who {
        Who::Pilot | Who::Plug => index == 0 || last,
        Who::Cap | Who::Kettle | Who::Lamp => ".?!".contains(letter),
        Who::Ticket | Who::Bellows => last,
        Who::Needle => letter == ' ' && word() % 5 == 3,
        _ => false,
    };
    if marks {
        return Some(Sound::Voice(who, MARK));
    }
    if who == Who::Lid {
        return letter.is_ascii_alphanumeric().then(|| Sound::Voice(who, flat(mood, letter, word())));
    }
    let own = LETTERS.get((letter as usize).wrapping_sub('a' as usize))? - b'0';
    if !"aeiouy".contains(letter) && !index.is_multiple_of(3) {
        return None;
    }
    // Where the five notes of a mood begin, and how far the sentence rises or falls to its end.
    let (first, bow) = match mood {
        Mood::Calm => (4, 0.0),
        Mood::Glad => (6, 1.0),
        Mood::Low => (0, -1.0),
        Mood::Thinking => (3, 1.0),
        Mood::Surprised => (7, -2.0),
        Mood::Worried => (5, 0.0),
        Mood::Angry => (1, 0.0),
        Mood::Alarm => (5, 1.0),
    };
    let far = match who {
        // A record that jumps: the same few notes again and again.
        Who::Needle => (index % JUMPS) as f64 / JUMPS as f64,
        _ => index as f64 / text.chars().count() as f64,
    };
    let moved = match mood {
        // It shakes from letter to letter, and jumps every third.
        Mood::Worried => [0, -1][index % 2],
        Mood::Alarm => [0, 2][index / 3 % 2],
        _ => 0,
    };
    // Strings run up or down three notes in every mood, from a lower one, or the runs would end at the highest.
    let (first, run) = match who {
        Who::Harp | Who::Needle if bow > 0.0 => (first * 4 / 7, 3.0 * far),
        Who::Harp | Who::Needle => (first * 4 / 7, 3.0 * (1.0 - far)),
        // The kettle comes to the boil in every sentence, and whistles.
        Who::Kettle => (first - 1, 3.0 * through(text, index)),
        _ => (first, bow * far),
    };
    let note = first + i32::from(own) + run.round() as i32 + moved - lower;
    let note = note.clamp(0, i32::from(HEIGHTS) - 1) as u8;
    let second = match who {
        Who::Siren => !matches!(mood, Mood::Low | Mood::Worried | Mood::Angry),
        Who::Level => "aeiouy".contains(letter),
        _ => false,
    };
    Some(Sound::Voice(who, if second { note + HEIGHTS } else { note }))
}

/// How far the letter at `index` is through its sentence, 0 to 1.
fn through(text: &str, index: usize) -> f64 {
    let goes_on = |is: &char| !".?!".contains(*is);
    let (said, rest) = text.split_at(text.char_indices().nth(index).map_or(text.len(), |(at, _)| at));
    let said = said.chars().rev().take_while(goes_on).count() as f64;
    said / (said + rest.chars().take_while(goes_on).count() as f64).max(1.0)
}

/// A machine knows two tones in each mood, one for vowels and one for the rest: no rise and no fall.
fn flat(mood: Mood, letter: char, word: usize) -> u8 {
    let height = match mood {
        Mood::Low => 0,
        Mood::Angry => 1,
        Mood::Thinking => 2,
        Mood::Calm => 3,
        Mood::Worried => 4,
        Mood::Glad => 5,
        Mood::Surprised => 6,
        // Up and down from word to word.
        Mood::Alarm => [4, 6][word % 2],
    };
    height * 2 + u8::from("aeiouy".contains(letter))
}

impl Output {
    /// Somebody is about to speak: a shell loads the notes while they come.
    pub(crate) fn will_speak(&mut self, who: Who) {
        self.speaker = Some(voice(who).0);
    }

    /// The letters of `text` from `before` to `now` appear. However many they are, one is heard.
    pub(crate) fn speak(&mut self, who: Who, mood: Mood, text: &str, before: usize, now: usize) {
        self.voice = (before..now).rev().find_map(|index| note(who, mood, text, index)).or(self.voice);
    }

    /// What comes with every touch never sounds twice the same. `count`: the pictures with a sound before this one.
    pub(crate) fn vary(&mut self, count: usize) {
        self.pitch = PITCHES[count % PITCHES.len()];
    }

    /// Off means off, for the motor too. It answers only what the player did.
    pub(crate) fn settle(&mut self, on: bool) {
        self.sounds.truncate(if on { MOST } else { 0 });
        self.soft.truncate(if on { MOST - self.sounds.len() } else { 0 });
        if !on {
            (self.speaker, self.voice) = (None, None);
        }
        let strength = |sound: &Sound| match sound {
            Sound::Step | Sound::Claim(_) => Some(1),
            Sound::Take | Sound::BaseTaken => Some(2),
            Sound::Win => Some(3),
            _ => None,
        };
        self.tap = self.sounds.iter().filter_map(strength).max();
    }

    /// For a border: one name a line. Behind it "half" if it is half as loud, "load" if it is only to be loaded, and
    /// a number if it is higher or lower: 103 is 3 percent higher. They are gone after that. The names of voices begin with "voice-": those sound beside the others and never end one.
    pub fn sound_text(&mut self) -> String {
        let pitch = self.pitch;
        let varied = move |sound: Sound, how: &str| match sound {
            Sound::Tap | Sound::Step | Sound::Choose if pitch != 0 => {
                format!("{}{how} {}", sound.name(), 100 + i32::from(pitch))
            }
            _ => sound.name() + how,
        };
        let loud = std::mem::take(&mut self.sounds).into_iter().map(|sound| varied(sound, ""));
        let soft = std::mem::take(&mut self.soft).into_iter().map(|sound| varied(sound, " half"));
        let speaker = self.speaker.take();
        let load = Sound::voices()
            .filter(|sound| matches!(sound, Sound::Voice(who, _) if Some(*who) == speaker))
            .map(|sound| format!("{} load", sound.name()));
        let voice = self.voice.take().map(Sound::name);
        loud.chain(soft).chain(load).chain(voice).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use kit::character::{Mood, Who};

    use super::Sound;
    use crate::{Game, Input, Output, Screen};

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

    /// The notes of a sentence, a letter for each picture.
    fn sentence(mood: Mood) -> Vec<u8> {
        let text = "Hold the light.";
        let mut output = Output::default();
        let notes = (0..text.len()).filter_map(|at| {
            output.speak(Who::Ring, mood, text, at, at + 1);
            output.voice.take()
        });
        notes
            .map(|sound| if let Sound::Voice(_, note) = sound { note } else { panic!("{sound:?}") })
            .collect()
    }

    #[test]
    fn vowels_and_every_third_letter_are_heard_as_high_as_the_mood() {
        let sum = |mood| sentence(mood).into_iter().map(u32::from).sum::<u32>();
        // H, o, d, h, e, l, i, h.
        assert_eq!(sentence(Mood::Calm).len(), 8);
        assert!(sum(Mood::Glad) > sum(Mood::Calm) && sum(Mood::Surprised) > sum(Mood::Calm));
        assert!(sum(Mood::Calm) > sum(Mood::Angry) && sum(Mood::Angry) > sum(Mood::Low));
    }

    #[test]
    fn the_radio_clicks_when_it_begins_and_when_it_ends() {
        let text = "Hold the light.";
        let click = Some(Sound::Voice(Who::Pilot, super::MARK));
        let clicks = |at: &usize| super::note(Who::Pilot, Mood::Glad, text, *at) == click;
        assert_eq!((0..text.len()).filter(clicks).collect::<Vec<_>>(), [0, text.len() - 1]);
    }

    #[test]
    fn the_plug_clicks_into_its_socket_and_out_again() {
        let clicks = |at: &usize| {
            super::note(Who::Plug, Mood::Calm, "One moment.", *at)
                == Some(Sound::Voice(Who::Plug, super::MARK))
        };
        assert_eq!((0..11).filter(clicks).collect::<Vec<_>>(), [0, 10]);
    }

    #[test]
    fn the_siren_glides_with_the_mood() {
        let note = |mood| super::note(Who::Siren, mood, "a", 0);
        assert_eq!(note(Mood::Calm), Some(Sound::Voice(Who::Siren, 16)));
        assert_eq!(note(Mood::Low), Some(Sound::Voice(Who::Siren, 0)));
    }

    #[test]
    fn the_machine_has_two_tones_and_no_more() {
        let text = "Weed on field 12.";
        let tones = |mood| {
            let mut tones: Vec<_> = (0..text.len())
                .filter_map(|at| super::note(Who::Lid, mood, text, at))
                .map(Sound::name)
                .collect();
            assert_eq!(tones.len(), 13);
            tones.sort();
            tones.dedup();
            tones
        };
        assert_eq!(tones(Mood::Calm), ["voice-lid-7", "voice-lid-8"]);
        assert_eq!(tones(Mood::Low), ["voice-lid-1", "voice-lid-2"]);
    }

    #[test]
    fn a_stamp_falls_at_each_full_stop_and_a_bell_rings_at_the_end() {
        let text = "Two stamps. Next.";
        let marks = |who| {
            let is =
                |at: &usize| super::note(who, Mood::Calm, text, *at) == Some(Sound::Voice(who, super::MARK));
            (0..text.len()).filter(is).collect::<Vec<_>>()
        };
        assert_eq!([Who::Cap, Who::Lamp].map(marks), [[10, 16]; 2]);
        assert_eq!([Who::Ticket, Who::Bellows].map(marks), [[16]; 2]);
    }

    #[test]
    fn the_harp_runs_up_or_down_with_the_mood() {
        let run = |mood| [0, 28].map(|at| super::note(Who::Harp, mood, &"a".repeat(29), at));
        let notes = |from, to| [from, to].map(|note| Some(Sound::Voice(Who::Harp, note)));
        assert_eq!((run(Mood::Glad), run(Mood::Low)), (notes(3, 6), notes(3, 0)));
    }

    #[test]
    fn the_kettle_boils_up_and_whistles_in_every_sentence() {
        let text = "aaaaaaaaaaaa. aaaaaaaaaaaa.";
        let notes = [0, 11, 12, 14, 25, 26].map(|at| super::note(Who::Kettle, Mood::Calm, text, at));
        let sentence = [3, 6, super::MARK].map(|note| Some(Sound::Voice(Who::Kettle, note)));
        assert_eq!((&notes[..3], &notes[3..]), (&sentence[..], &sentence[..]));
    }

    #[test]
    fn the_other_ring_is_the_ring_a_step_lower() {
        let note = |who| super::note(who, Mood::Calm, "a", 0);
        let notes = [4, 3].map(|note| Some(Sound::Voice(Who::Ring, note)));
        assert_eq!([note(Who::Ring), note(Who::Other)], notes);
    }

    #[test]
    fn the_level_taps_glass_for_a_vowel_and_wood_for_the_rest() {
        let note = |letter| super::note(Who::Level, Mood::Calm, letter, 0);
        assert_eq!(note("a"), Some(Sound::Voice(Who::Level, 16)));
        assert_eq!(note("b"), Some(Sound::Voice(Who::Level, 4)));
    }

    #[test]
    fn the_record_jumps_after_four_words_and_plays_the_same_again() {
        let note = |text: &str, at| super::note(Who::Needle, Mood::Calm, text, at);
        let text = "One two six ten old";
        let jumps = |at: &usize| note(text, *at) == Some(Sound::Voice(Who::Needle, super::MARK));
        assert_eq!((0..text.len()).filter(jumps).collect::<Vec<_>>(), [15]);
        let same = "a".repeat(3 * super::JUMPS);
        assert!(
            note(&same, 0) != note(&same, super::JUMPS - 1) && note(&same, 0) == note(&same, super::JUMPS)
        );
    }

    #[test]
    fn a_voice_is_loaded_and_heard_only_with_sound_on() {
        let lines = |on| {
            let mut output = Output { sounds: vec![Sound::Tap, Sound::Win], ..Output::default() };
            output.will_speak(Who::Ring);
            output.speak(Who::Ring, Mood::Calm, "a", 0, 1);
            output.settle(on);
            output.sound_text()
        };
        assert_eq!(lines(false), "");
        let heard = lines(true);
        assert!(
            heard.starts_with("tap\nwin\nvoice-ring-1 load\n") && heard.ends_with("\nvoice-ring-5"),
            "{heard}"
        );
    }

    #[test]
    fn a_touch_never_sounds_twice_the_same() {
        let heard = |count| {
            let mut output =
                Output { sounds: vec![Sound::Tap, Sound::Win], soft: vec![Sound::Step], ..Output::default() };
            output.vary(count);
            output.sound_text()
        };
        assert_eq!(heard(0), "tap\nwin\nstep half");
        assert_eq!(heard(1), "tap 103\nwin\nstep half 103");
        assert!((0..20).all(|count| heard(count) != heard(count + 1)));
    }

    #[test]
    fn a_tap_ends_the_voice() {
        let mut game = Game::scene("talk").unwrap();
        game.input(Input::Screen(Screen { width: 780, height: 1688, ..Screen::default() }));
        let speaks = |game: &mut Game| {
            let heard = game.frame(1.0 / 60.0).sound_text();
            heard.lines().any(|line| line.starts_with("voice-") && !line.ends_with("load"))
        };
        assert!((0..600).any(|_| speaks(&mut game)));
        assert!((0..30).any(|_| speaks(&mut game)));
        game.input(Input::Press { id: 1, x: 390.0, y: 900.0 });
        game.input(Input::Release { id: 1, x: 390.0, y: 900.0 });
        assert!(!(0..90).any(|_| speaks(&mut game)));
    }

    #[test]
    fn a_rival_is_half_as_loud_and_never_felt() {
        let (heard, taps) = attack();
        assert_eq!(heard, ["rival half", "take half", "claim-1 half", "turn"]);
        assert!(taps.is_empty());
    }
}
