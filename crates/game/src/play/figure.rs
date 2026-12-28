//! Who stands beside the words, and the plate with his name. A figure that is not drawn has only the plate.

use kit::column::{self, Column};
use kit::sprite::Sheet;
use kit::{Picture, Tone, motion, plate, text};
use rules::{Figure, Mood, Say};

use super::hud::Zones;

/// Milliseconds until he has sunk, and until the next one stands.
const SINKS: f64 = 120.0;
const RISES: f64 = 160.0;
/// So low nothing of him is seen.
const AWAY: i32 = -80;

/// His name on the plate, and the drawing that stands for him: the closest one there is until he has his own.
fn known(who: Figure) -> (&'static str, &'static str) {
    match who {
        Figure::Whin => ("Whin", "whin"),
        Figure::Ring => ("Ring", "ring"),
        Figure::Hood => ("Hood", "hood"),
        Figure::Machine => ("Machine", "siren"),
        Figure::Officer => ("Officer", "pilot"),
        Figure::Lady => ("Lady", "siren"),
        Figure::Commander => ("Commander", "knight"),
    }
}

/// How wide his drawing is, None as long as the game does not have it.
fn wide(who: Figure) -> Option<i32> {
    match known(who).1 {
        "whin" => Some(column::WIDTH),
        _ => None,
    }
}

/// What a drawing is played by.
#[expect(dead_code, reason = "Whin is a still picture, the drawings of `kit::character` move")]
struct Now {
    seconds: f64,
    mood: Mood,
    speaks: bool,
    /// From 0 to 1.
    loud: f32,
}

/// A new drawing gets its line here and in [`wide`].
fn draw(picture: &mut Picture, zones: &Zones, who: Figure, now: &Now, high: i32) {
    if known(who).1 == "whin" {
        let face = match now.mood {
            Mood::Glad => "whin-glad",
            Mood::Low => "whin-low",
            _ => "whin",
        };
        let stands = Sheet::Figures.sprite(face).expect("he is drawn");
        Column::new(stands, zones.big).draw(picture, 0, high);
    }
}

pub(super) fn name(who: Figure) -> &'static str {
    known(who).0
}

/// The left edge of his plate.
pub(super) fn left(who: Figure) -> i32 {
    wide(who).map_or(4, |wide| wide + 3)
}

/// His plate from there: `low` is the row below it. `play`: the sign that a tap goes on.
pub(super) fn speech(picture: &mut Picture, say: &Say, low: i32, width: i32, play: bool) {
    let (x, y) = (left(say.who), low - high(&say.words, width));
    plate::speech(picture, [x, low, width], &say.words, usize::MAX, play);
    if wide(say.who).is_some() {
        plate::beak(picture, [x - plate::BEAK, y + 16], false);
    }
    let name = name(say.who);
    plate::framed(picture, [x + 4, y - ABOVE, text::width(name, false) + 8, 13], Tone::Night, Tone::Night);
    text::line(picture, name, x + 8, y - ABOVE + 2, false, Tone::Snow);
}

/// So far his name stands out above his plate.
pub(super) const ABOVE: i32 = 11;

/// How high the plate is without the name.
pub(super) fn high(words: &str, width: i32) -> i32 {
    plate::beak_rows(words, width) * text::line_height(false) + 11
}

/// Who speaks now and who spoke before him: one sinks, then the next one rises.
#[derive(Clone, Copy, Default)]
pub(super) struct Turns {
    before: Option<(Figure, Mood)>,
    /// Milliseconds since the turn went to him.
    ms: f64,
}

impl Turns {
    /// Nothing has to sink before him.
    pub fn first() -> Self {
        Self { before: None, ms: SINKS }
    }

    pub fn step(&mut self, seconds: f64, still: bool) {
        self.ms += seconds * 1000.0;
        if still {
            self.stand();
        }
    }

    /// At once, without the way there.
    pub fn stand(&mut self) {
        self.ms = self.ms.max(SINKS + RISES);
    }

    /// Who was there has sunk.
    pub fn is_gone(&self) -> bool {
        self.ms >= SINKS
    }

    /// Goes on from one plate to the next.
    pub fn next(&mut self, now: &Say, next: &Say) {
        if now.who == next.who {
            self.stand();
        } else {
            *self = Self { before: Some((now.who, now.mood)), ms: 0.0 };
        }
    }

    /// His words stand there.
    pub fn stands(&self) -> bool {
        self.ms >= SINKS + RISES
    }

    /// `goes`: he sinks himself.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones, (who, mood): (Figure, Mood), goes: bool) {
        let way = column::up(zones.big, zones.bottom) - AWAY;
        let sinks = if goes { Some((who, mood)) } else { self.before.filter(|_| !self.is_gone()) };
        let ((who, mood), high) = match sinks {
            Some(sinks) => (sinks, motion::sink(self.ms, way)),
            None => ((who, mood), motion::rise(self.ms - SINKS, way)),
        };
        let speaks = !goes && self.stands();
        let now = Now { seconds: self.ms / 1000.0, mood, speaks, loud: f32::from(u8::from(speaks)) };
        draw(picture, zones, who, &now, AWAY + high);
    }
}
