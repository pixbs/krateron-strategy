//! Who speaks: the figure at the left or at the right edge, behind the sheet with its words.

use kit::character::{self, Character, Now, Speech, Who};
use kit::{Picture, Tone};
use rules::{Figure, Mood};

use super::hud::Zones;
use super::sheet::{Sheet, draw_skip};
use crate::Output;
use crate::story::Page;
use crate::words::word;

/// Milliseconds until a new one has come in from his side, and from how far.
const COMES: f64 = 280.0;
const WAY: f64 = 96.0;
/// Seconds from one picture to the next while somebody stands there: as many as a drawing has poses.
const MOVES: f64 = 1.0 / 12.0;
/// So much of him is seen above the sheet. Upright he stands so far over the side of the screen.
const ABOVE: i32 = 226;
pub(crate) const OVER: i32 = 10;
/// So wide is what is drawn of most of them, from the side of the screen.
const REACH: i32 = 176;

/// The name on the sheet, and the drawing. Without one the sheet is there alone.
fn known(who: Figure) -> (&'static str, Option<Who>) {
    match who {
        Figure::Ring => (word!("who.ring"), Some(Who::Ring)),
        Figure::Other => (word!("who.ring"), Some(Who::Other)),
        Figure::Hood => (word!("who.hood"), Some(Who::Hood)),
        Figure::Machine => (word!("who.machine"), Some(Who::Lid)),
        Figure::Officer => (word!("who.officer"), Some(Who::Cap)),
        Figure::Ticket => (word!("who.ticket"), Some(Who::Ticket)),
        Figure::Lady => (word!("who.lady"), Some(Who::Harp)),
        Figure::Commander => (word!("who.commander"), Some(Who::Hat)),
        Figure::Siren => (word!("who.siren"), Some(Who::Siren)),
        Figure::Knight => (word!("who.knight"), Some(Who::Knight)),
        Figure::Pilot => (word!("who.pilot"), Some(Who::Pilot)),
        Figure::Kettle => (word!("who.kettle"), Some(Who::Kettle)),
        Figure::Lamp => (word!("who.lamp"), Some(Who::Lamp)),
        Figure::Bellows => (word!("who.bellows"), Some(Who::Bellows)),
        Figure::Level => (word!("who.level"), Some(Who::Level)),
        Figure::Needle => (word!("who.needle"), Some(Who::Needle)),
        Figure::Cage => (word!("who.cage"), Some(Who::Cage)),
        Figure::Plug => (word!("who.plug"), Some(Who::Plug)),
    }
}

pub(crate) fn name(who: Figure) -> &'static str {
    known(who).0
}

/// Somebody who stands there and says nothing just now.
#[derive(Default)]
pub(crate) struct Portrait(Option<(Who, Character)>);

impl Portrait {
    /// With his upper left corner there. Without a mood only his shape. `seconds`: any clock that goes on.
    pub fn draw(
        &mut self,
        picture: &mut Picture,
        [x, y]: [i32; 2],
        who: Figure,
        mood: Option<Mood>,
        seconds: Option<f64>,
    ) {
        let Some(who) = known(who).1 else { return };
        let (_, figure) = match self.0.take_if(|(is, _)| *is == who) {
            Some(drawn) => self.0.insert(drawn),
            None => self.0.insert((who, Character::new(who))),
        };
        let now = Now {
            seconds: seconds.unwrap_or(0.0),
            mood: drawn(mood.unwrap_or(Mood::Calm)),
            speech: Speech::default(),
            still: mood.is_none() || seconds.is_none(),
        };
        if mood.is_some() {
            return figure.draw(picture, [x, y], false, picture.sky, &now);
        }
        let (width, height) = (character::WIDTH, character::HEIGHT);
        let mut shape = Picture::new(width as usize, height as usize, Tone::Glacier);
        figure.draw(&mut shape, [0; 2], false, Tone::Glacier, &now);
        close(&mut shape);
        for (at, _) in (0..).zip(&shape.tones).filter(|(_, tone)| **tone != Tone::Glacier) {
            picture.set(x + at % width, y + at / width, Tone::Shade);
        }
    }
}

/// A gap in a drawing smaller than this is no part of its shape.
const GAP: usize = 400;

/// Fills the small gaps through which one sees the sky.
fn close(shape: &mut Picture) {
    let (width, height) = (shape.width as i32, shape.height as i32);
    let mut met = vec![false; shape.tones.len()];
    for from in 0..met.len() {
        if met[from] || shape.tones[from] != Tone::Glacier {
            continue;
        }
        let (mut gap, mut next) = (vec![from], 0);
        met[from] = true;
        while let Some(&at) = gap.get(next) {
            next += 1;
            let (x, y) = (at as i32 % width, at as i32 / width);
            for (x, y) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let at = (y * width + x) as usize;
                let inside = (0..width).contains(&x) && (0..height).contains(&y);
                if inside && !met[at] && shape.tones[at] == Tone::Glacier {
                    met[at] = true;
                    gap.push(at);
                }
            }
        }
        if gap.len() < GAP {
            gap.into_iter().for_each(|at| shape.tones[at] = Tone::Shade);
        }
    }
}

/// Whether the one who says the last of these stands at the right. Who comes first stands at the left, who answers at
/// the right. A third one takes the place of the one who spoke longer ago.
pub(super) fn is_right(says: &[Page]) -> bool {
    let (mut stand, mut last) = ([None; 2], 1);
    for say in says {
        last = stand.iter().position(|who| *who == Some(say.who)).unwrap_or(1 - last);
        stand[last] = Some(say.who);
    }
    last == 1
}

/// The upper left corner of a drawing behind this sheet: the one place that says where it stands. At the right its head
/// stays below the pause, at the left just below the edge, or a low window would hide the wave.
fn stands(zones: &Zones, sheet: &Sheet, right: bool) -> [i32; 2] {
    let over = if zones.upright { OVER } else { 0 };
    let x = if right { zones.width - character::WIDTH + over } else { -over };
    [x, (sheet.top - ABOVE).max(zones.top + if right { 30 } else { 4 })]
}

/// From where to where one sees past him.
pub(super) fn free(zones: &Zones, right: bool) -> [i32; 2] {
    let reach = REACH - if zones.upright { OVER } else { 0 };
    if right { [0, zones.width - reach] } else { [reach, zones.width] }
}

/// Who speaks now: he comes, then the letters come.
#[derive(Default)]
pub(super) struct Turns {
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
    /// Goes on by some seconds, while this is said. True if there is a new picture.
    pub fn step(&mut self, output: &mut Output, seconds: f64, still: bool, say: &Page) -> bool {
        // While one comes there is time to load the voice.
        let who = known(say.who).1;
        if !still && self.called != who {
            self.called = who;
            who.into_iter().for_each(|who| output.will_speak(who));
        }
        let stood = self.stands();
        self.ms += seconds * 1000.0;
        self.seconds += seconds;
        if still {
            self.stand();
        }
        let spoke = self.said;
        if self.stands() {
            self.said += if still { f64::INFINITY } else { seconds };
            let now = speech(say, self.said);
            self.letter = now.next;
            if let Some(who) = who.filter(|_| self.tells()) {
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
    fn stand(&mut self) {
        self.ms = self.ms.max(COMES);
    }

    /// Whether letters still come.
    pub fn tells(&self) -> bool {
        self.said.is_finite()
    }

    /// All letters at once.
    pub fn tell(&mut self) {
        (self.said, self.changed) = (f64::INFINITY, true);
    }

    /// Goes on from one message to the next.
    pub fn go_on(&mut self, now: &Page, next: &Page) {
        (self.said, self.changed) = (0.0, true);
        if now.who == next.who {
            self.stand();
        } else {
            self.ms = 0.0;
        }
    }

    /// Whoever speaks now is there.
    pub fn stands(&self) -> bool {
        self.ms >= COMES
    }

    /// Who says one of these, the sheet before him, and the sign to skip the rest.
    pub fn draw(&mut self, picture: &mut Picture, zones: &Zones, (says, at): (&[Page], usize), still: bool) {
        let (say, last) = (&says[at], at + 1 == says.len());
        let sheet = Sheet::new(zones, &say.words);
        let speech = if self.said > 0.0 { speech(say, self.said) } else { Speech::default() };
        if let Some(who) = known(say.who).1 {
            let right = is_right(&says[..=at]);
            let now = Now { seconds: self.seconds, mood: drawn(say.mood), speech, still };
            let (_, figure) = match self.drawn.take_if(|(is, _)| *is == who) {
                Some(drawn) => self.drawn.insert(drawn),
                None => self.drawn.insert((who, Character::new(who))),
            };
            let [x, y] = stands(zones, &sheet, right);
            let aside = ((1.0 - (self.ms / COMES).min(1.0)).powi(3) * WAY).round() as i32;
            figure.draw(picture, [x + if right { aside } else { -aside }, y], right, picture.sky, &now);
        }
        let ms = if still { 0.0 } else { self.seconds * 1000.0 };
        let star = match () {
            () if say.is_news() => word!("key.map"),
            () if last => word!("key.go-on"),
            () => word!("key.next-line"),
        };
        sheet.draw(picture, name(say.who), speech.letters, star, ms);
        if !last || say.is_news() {
            draw_skip(picture, zones);
        }
    }
}

fn speech(say: &Page, seconds: f64) -> Speech {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_answers_stands_opposite() {
        use Figure::{Hood, Lady, Ring};
        let says = [Ring, Ring, Hood, Ring, Lady, Hood].map(|who| Page {
            moment: "start".into(),
            who,
            mood: Mood::Calm,
            about: None,
            words: String::new(),
        });
        let sides: Vec<_> = (1..=says.len()).map(|until| is_right(&says[..until])).collect();
        assert_eq!(sides, [false, false, true, false, true, false]);
    }
}
