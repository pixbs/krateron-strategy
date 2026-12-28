//! Who speaks: the figure at the lower left edge, and the plate with its name and its words.

use kit::character::{self, Character, Now, Speech, Who};
use kit::column::Place;
use kit::{Picture, Tone, motion, plate, text};
use rules::{Figure, Mood, Say};

use super::hud::Zones;
use crate::Output;

/// Milliseconds until one has sunk, and until the next one stands.
const SINKS: f64 = 120.0;
const RISES: f64 = 160.0;
/// Seconds from one picture to the next while somebody stands there: as many as a drawing has poses.
const MOVES: f64 = 1.0 / 12.0;
/// From the upper edge of a drawing to the middle of the wave of the ring, and to its upper rim at its highest.
const WAVE: i32 = 45;
const RIM: i32 = 7;
/// From the edges of the screen to a plate.
const EDGE: i32 = 4;
/// So far a name stands out above its plate.
pub(super) const ABOVE: i32 = 11;

/// The name on the plate, and the drawing: the closest one there is until everybody has an own one.
fn known(who: Figure) -> (&'static str, Who) {
    match who {
        Figure::Ring => ("Ring", Who::Ring),
        Figure::Hood => ("Hood", Who::Hood),
        Figure::Machine => ("Machine", Who::Siren),
        Figure::Officer | Figure::Ticket => ("Officer", Who::Pilot),
        Figure::Lady => ("Lady", Who::Siren),
        Figure::Commander => ("Commander", Who::Knight),
    }
}

/// The upper left corner of a drawing: the one place that says where it stands.
fn stands(zones: &Zones) -> [i32; 2] {
    [0, zones.height - character::HEIGHT]
}

pub(super) fn name(who: Figure) -> &'static str {
    known(who).0
}

/// Whether the plate stands over the drawing and the columns beside it. Lying, the planet needs that room.
fn is_over(zones: &Zones, end: bool) -> bool {
    end && zones.upright
}

/// Where the plate stands. `end`: at the end of a match, where columns stand beside the drawing.
pub(super) fn place(zones: &Zones, say: &Say, end: bool) -> Place {
    let [left, top] = stands(zones);
    let over = is_over(zones, end);
    let x = if over { EDGE } else { left + character::WIDTH + plate::BEAK };
    let width = match () {
        () if zones.upright => zones.width - EDGE - x,
        () if end => 204,
        () => 152,
    };
    let high = plate::beak_rows(&say.words, width) * text::line_height(false) + 11;
    if over {
        return [x, top + RIM - plate::BEAK - high, width, high];
    }
    // Beside the wave, but never on what the device covers.
    let y = (top + WAVE - 16).min(zones.height - zones.bottom - EDGE - high);
    [x, y, width, high]
}

/// The upper edge of all that stands there while this is said.
pub(super) fn top(zones: &Zones, say: &Say) -> i32 {
    stands(zones)[1].min(place(zones, say, false)[1] - ABOVE)
}

/// Who speaks now and who spoke before: one sinks, then the next one rises, then the letters come.
#[derive(Default)]
pub(super) struct Turns {
    before: Option<(Figure, Mood)>,
    /// Milliseconds since the turn went to this one.
    ms: f64,
    /// Seconds since the words began. Infinite: they are all there, and it is silent again.
    said: f64,
    /// Seconds a drawing moves by, and the drawing.
    seconds: f64,
    drawn: Option<(Who, Character)>,
    /// Whose voice was asked for.
    called: Option<Who>,
    /// Seconds until the next letter.
    letter: Option<f64>,
    /// A tap has changed something.
    changed: bool,
}

impl Turns {
    /// Nothing has to sink before the first one.
    pub fn first() -> Self {
        Self { ms: SINKS, ..Self::default() }
    }

    /// Goes on by some seconds. `words`: what is said now, None as long as it has to wait. True if there is a new
    /// picture.
    pub fn step(
        &mut self,
        output: &mut Output,
        seconds: f64,
        still: bool,
        who: Figure,
        words: Option<&Say>,
    ) -> bool {
        // While one rises there is time to load the voice.
        let who = known(who).1;
        if !still && self.called != Some(who) {
            self.called = Some(who);
            output.will_speak(who);
        }
        let stood = self.stands();
        self.ms += seconds * 1000.0;
        self.seconds += seconds;
        if still {
            self.stand();
        }
        let spoke = self.said;
        if let Some(say) = words.filter(|_| self.stands()) {
            self.said += if still { f64::INFINITY } else { seconds };
            let now = speech(say, self.said);
            self.letter = now.next;
            if self.tells() {
                let before = speech(say, spoke).letters;
                output.speak(who, drawn(say.mood), &say.words, before, now.letters);
            }
            if now.loud.is_none() {
                self.said = f64::INFINITY;
            }
        }
        std::mem::take(&mut self.changed) || !stood || spoke != self.said || !still
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, still: bool) -> Option<f64> {
        match () {
            () if !self.stands() => Some(1.0 / 60.0),
            () if still => None,
            // Each letter in its own picture, or its note comes late.
            () if self.tells() => Some(self.letter.map_or(MOVES, |letter| letter.min(MOVES))),
            () => Some(MOVES),
        }
    }

    /// At once, without the way there.
    pub fn stand(&mut self) {
        self.ms = self.ms.max(SINKS + RISES);
    }

    /// Whether letters still come.
    pub fn tells(&self) -> bool {
        self.said.is_finite()
    }

    /// All letters at once.
    pub fn tell(&mut self) {
        (self.said, self.changed) = (f64::INFINITY, true);
    }

    /// Who was there has sunk.
    pub fn is_gone(&self) -> bool {
        self.ms >= SINKS
    }

    /// Goes on from one plate to the next.
    pub fn go_on(&mut self, now: &Say, next: &Say) {
        (self.said, self.changed) = (0.0, true);
        if now.who == next.who {
            self.stand();
        } else {
            (self.before, self.ms) = (Some((now.who, now.mood)), 0.0);
        }
    }

    /// Whoever speaks now is there.
    pub fn stands(&self) -> bool {
        self.ms >= SINKS + RISES
    }

    /// The drawing. `goes`: it sinks itself.
    pub fn draw(
        &mut self,
        picture: &mut Picture,
        zones: &Zones,
        (who, mood): (Figure, Mood),
        words: Option<&Say>,
        [goes, still]: [bool; 2],
    ) {
        let sinks = if goes { Some((who, mood)) } else { self.before.filter(|_| !self.is_gone()) };
        let ((who, mood), high) = match sinks {
            Some(sinks) => (sinks, motion::sink(self.ms, character::HEIGHT)),
            None => ((who, mood), motion::rise(self.ms - SINKS, character::HEIGHT)),
        };
        let who = known(who).1;
        let speech =
            words.filter(|_| self.said > 0.0).map_or(Speech::default(), |say| speech(say, self.said));
        let now = Now { seconds: self.seconds, mood: drawn(mood), speech, still };
        let [x, y] = stands(zones);
        let (_, figure) = match self.drawn.take_if(|(is, _)| *is == who) {
            Some(drawn) => self.drawn.insert(drawn),
            None => self.drawn.insert((who, Character::new(who))),
        };
        figure.draw(picture, x, y + character::HEIGHT - high, &now);
    }

    /// The plate at its [`place`]. `play`: the sign that a tap goes on, once all letters are there.
    pub fn say(&self, picture: &mut Picture, zones: &Zones, say: &Say, end: bool, play: bool) {
        let ([x, y, width, high], over) = (place(zones, say, end), is_over(zones, end));
        let [left, top] = stands(zones);
        let letters = speech(say, self.said).letters;
        plate::speech(picture, [x, y + high, width], &say.words, letters, play && !self.tells());
        let tip = if over {
            [left + character::WIDTH / 2, y + high - 1 + plate::BEAK]
        } else {
            [x - plate::BEAK, top + WAVE]
        };
        plate::beak(picture, tip, over);
        let name = name(say.who);
        plate::framed(
            picture,
            [x + 4, y - ABOVE, text::width(name, false) + 8, 13],
            Tone::Night,
            Tone::Night,
        );
        text::line(picture, name, x + 8, y - ABOVE + 2, false, Tone::Snow);
    }
}

fn speech(say: &Say, seconds: f64) -> Speech {
    Speech::of(&say.words, drawn(say.mood), seconds)
}

fn drawn(mood: Mood) -> character::Mood {
    match mood {
        Mood::Calm => character::Mood::Calm,
        Mood::Glad => character::Mood::Glad,
        Mood::Low => character::Mood::Low,
        Mood::Thinking => character::Mood::Thinking,
        Mood::Surprised => character::Mood::Surprised,
        Mood::Worried => character::Mood::Worried,
        Mood::Angry => character::Mood::Angry,
        Mood::Alarm => character::Mood::Alarm,
    }
}
