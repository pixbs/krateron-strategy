//! Between two people: the planet is hidden, and it says whose turn it is until a tap.

use kit::character::{self, Character, Mood, Now, Speech, Who};
use kit::{Picture, Tone};
use planet::build::world::{Look, Race};
use rules::Side;

use super::hud::Zones;
use super::line;
use super::sheet::Sheet;
use crate::free::HERE;
use crate::match_::called;
use crate::space::draw_stars;
use crate::{Input, Key, ball};

/// Seconds in which a tap is still the last one of the person before.
const SEEN: f64 = 0.5;
/// How thick the colour of the side lies on the sheet.
const BAND: i32 = 6;

pub(super) struct Cover {
    side: Side,
    figure: Character,
    time: f64,
    held: bool,
}

/// Who stands for these people.
pub(crate) fn stands(race: Race) -> Who {
    match race {
        Race::Basalt => Who::Ring,
        Race::Shell => Who::Harp,
        Race::Saucer => Who::Lid,
        Race::Keep => Who::Hood,
        Race::Fortress => Who::Hat,
        Race::Tether => Who::Cap,
    }
}

impl Cover {
    pub fn new(side: Side, look: Look) -> Self {
        Self { side, figure: Character::new(stands(look.buildings)), time: 0., held: false }
    }

    /// Whether this input was the tap of the next person.
    pub fn taken(&mut self, input: Input) -> bool {
        match input {
            Input::Press { .. } => self.held = self.time > SEEN,
            Input::Release { .. } => return std::mem::take(&mut self.held),
            Input::Key(Key::Accept | Key::End) => return self.time > SEEN,
            _ => {}
        }
        false
    }

    pub fn draw(&mut self, picture: &mut Picture, zones: &Zones, seconds: f64) {
        self.time += seconds;
        draw_stars(picture, &HERE, self.time);
        let words = format!("{}, it is your turn.", line::side(called(self.side)).text);
        let sheet = Sheet::new(zones, &words);
        let radius = (zones.width.min(sheet.top) * 2 / 5).min(150);
        let middle = zones.width / 2;
        ball::draw(picture, &ball::closed(radius), [middle, sheet.top - radius * 4 / 5]);
        let now = Now { seconds: self.time, mood: Mood::Calm, speech: Speech::default(), still: false };
        let at = [middle - character::WIDTH / 2, sheet.top - character::HEIGHT.min(sheet.top - zones.top - 8)];
        self.figure.draw(picture, at, false, Tone::Night, &now);
        sheet.draw(picture, "Nobody else looks now", usize::MAX, "Play", self.time * 1000.);
        picture.fill(0, sheet.top, zones.width, BAND, Tone::side(self.side as u8));
    }
}
