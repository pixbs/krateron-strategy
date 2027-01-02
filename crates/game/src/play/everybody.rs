//! The last picture of the game. Over its last planet all lights go on, from the base of the player outwards, and
//! everybody is there: `docs/interface.md`, "The end".

use std::collections::VecDeque;

use kit::column;
use kit::key::{ALONE, Form, Key as Cap, State as Ready, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, motion};
use planet::build::marks::Marks;
use planet::build::world::{Looks, Race};
use rules::{Cover, Figure, Mood, Rank, State, TileId, Unit, neighbours};

use super::hud::Zones;
use super::stage::{Room, Stage};
use crate::free::Finger;
use crate::match_::PLAYER;
use crate::near;
use crate::place::{Main, Row, places};
use crate::sound::Sound;
use crate::story::Page;
use crate::title::{Laid, draw_name};
use crate::trails::Trails;
use crate::words::word;
use crate::{Control, Input};

/// Seconds from the lights of one ring of tiles to those of the next.
const NEXT: f64 = 0.16;
/// Milliseconds until the planet lies under the name, and until the letters begin to fall.
const COMES: f64 = 700.;
/// As on the title of who has won everything.
const TRAILS: usize = 168;
/// Around a base, in this order.
const HOUSES: [Cover; 4] = [Cover::Drill, Cover::Tower, Cover::Panels, Cover::High];

pub(super) struct Everybody {
    /// The line that turns the lights on, by its place in the talk.
    pub at: usize,
    /// How many steps each tile lies from the base of the player, and the longest way.
    steps: Vec<usize>,
    far: usize,
    /// Seconds since the first light, and so many rings have theirs.
    lit: Option<f64>,
    rings: usize,
    looks: Looks,
    /// Milliseconds since the last word, and whether a tap has ended it.
    stands: f64,
    over: bool,
    finger: Option<Finger>,
}

impl Everybody {
    /// None where nobody turns the lights on.
    pub fn of(state: &State, says: &[Page], mut looks: Looks) -> Option<Self> {
        let at = says.iter().position(|page| (page.who, page.mood) == (Figure::Machine, Mood::Glad))?;
        let base = |at: &TileId| {
            let tile = state.tiles[*at];
            tile.cover == Cover::Base && tile.side == Some(PLAYER)
        };
        let mut steps = vec![usize::MAX; state.tiles.len()];
        let mut next: VecDeque<TileId> = (0..steps.len()).filter(base).collect();
        next.iter().for_each(|at| steps[*at] = 0);
        while let Some(at) = next.pop_front() {
            for &beside in neighbours(state.n, at) {
                if state.tiles[beside].land && steps[beside] == usize::MAX {
                    steps[beside] = steps[at] + 1;
                    next.push_back(beside);
                }
            }
        }
        let far = steps.iter().filter(|steps| **steps < usize::MAX).max().copied()?;
        looks[PLAYER as usize] = Race::Every.into();
        Some(Self { at, steps, far, lit: None, rings: 0, looks, stands: 0., over: false, finger: None })
    }

    /// The planet with the lights of so many rings on: all land is the player's, houses stand around each base, and
    /// somebody on every tile that is left.
    fn show(&self, state: &State) -> State {
        let mut full = state.clone();
        for (at, tile) in full.tiles.iter_mut().enumerate().filter(|(at, _)| self.steps[*at] < self.rings) {
            tile.side = Some(PLAYER);
            if let Some(unit) = &mut tile.unit {
                (unit.side, unit.acted) = (PLAYER, false);
            } else if tile.cover == Cover::Empty {
                let rank = [Rank::One, Rank::Two, Rank::Three][self.steps[at] % 3];
                tile.unit = Some(Unit { side: PLAYER, rank, born: 0, acted: false, ember: false });
            }
        }
        for base in (0..state.tiles.len()).filter(|at| state.tiles[*at].cover == Cover::Base) {
            let free = neighbours(state.n, base).iter().filter(|at| state.tiles[**at].cover == Cover::Empty);
            for (&at, house) in free.filter(|at| self.steps[**at] < self.rings).zip(HOUSES) {
                (full.tiles[at].cover, full.tiles[at].unit) = (house, None);
            }
        }
        full
    }

    /// Goes on by some seconds, with so many lines said. True if there is a new picture.
    pub fn step(
        &mut self,
        seconds: f64,
        (said, all): (usize, usize),
        state: &State,
        stage: &mut Stage,
        sounds: &mut Vec<Sound>,
        still: bool,
    ) -> bool {
        if said < self.at {
            return false;
        }
        if said == all {
            self.stands += if still { f64::INFINITY } else { seconds * 1000. };
        }
        let lit = self.lit.insert(self.lit.map_or(0., |lit| lit + seconds));
        // Who goes on before all are on sees them all.
        let rings = if still || said == all { self.far + 2 } else { (*lit / NEXT) as usize + 1 };
        let rings = rings.min(self.far + 2);
        if rings == self.rings {
            return said == all && !still;
        }
        if self.rings == 0 {
            stage.wear(self.looks);
        }
        if !still && rings <= self.far + 1 {
            sounds.push(Sound::Claim((rings - 1).min(4) as u8));
        }
        self.rings = rings;
        let flash = (0..self.steps.len()).filter(|at| self.steps[*at] == rings - 1).collect();
        stage.show(&self.show(state), &Marks { flash, ..Marks::default() });
        true
    }

    /// Whether something moves with so many lines said.
    pub fn runs(&self, said: usize) -> bool {
        said >= self.at && !self.over
    }

    /// Whether it stands there alone: all is said, and no tap has ended it.
    pub fn is_there(&self, (said, all): (usize, usize)) -> bool {
        said == all && !self.over
    }

    /// The planet goes from where it was while they spoke to its place under the name, and when that is over on to the
    /// receipt. `done`: the part of that second way.
    pub fn room(&self, beside: Room, zones: &Zones, done: f64) -> Room {
        let Laid { middle, radius, .. } = Laid::new(zones);
        let part = if self.over { 1. - done.min(1.) } else { (self.stands / COMES).min(1.) };
        near::between(beside, near::full(middle, radius, zones), part * part * (3. - 2. * part))
    }

    /// Behind the planet, which is there already.
    pub fn draw_trails(
        &self,
        picture: &mut Picture,
        zones: &Zones,
        seconds: f64,
        is_sky: impl Fn(i32, i32) -> bool,
    ) {
        let Laid { middle, radius, .. } = Laid::new(zones);
        let corner = f64::from(zones.width).hypot(zones.height.into());
        let trails = Trails {
            middle: middle.map(f64::from),
            radius: radius + 26.,
            many: TRAILS,
            seconds,
            within: corner * (self.stands / COMES).min(1.),
            ..Trails::default()
        };
        let width = picture.width;
        let mut sky = Picture::new(width, picture.height, Tone::Night);
        trails.draw(&mut sky);
        for (at, (tone, trail)) in picture.tones.iter_mut().zip(&sky.tones).enumerate() {
            if *trail != Tone::Night && is_sky((at % width) as i32, (at / width) as i32) {
                *tone = *trail;
            }
        }
    }

    pub fn draw(&self, picture: &mut Picture, zones: &Zones, still: bool) {
        let ms = if still { f64::MAX } else { self.stands - COMES };
        if ms > 0. {
            draw_name(picture, Laid::new(zones).name, ms, None);
        }
        let held = self.finger.as_ref().is_some_and(|finger| !finger.drags);
        let key = Cap {
            sign: "",
            word: word!("key.next-line"),
            room: ALONE,
            form: Form::Star,
            state: Ready::Next,
            touch: if held { Touch::Pressed } else { Touch::None },
            ms: if still { 0. } else { self.stands },
            ..Cap::default()
        };
        key.appear(picture, star(zones), ms - COMES - motion::FLAP_NEXT);
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let place = column::finger(star(zones), zones.points);
        vec![Control { name: word!("key.next-line").into(), place, on: true }]
    }

    /// A tap anywhere goes on, a drag turns the planet. True if it went on.
    pub fn input(&mut self, input: Input, zones: &Zones) -> bool {
        match input {
            Input::Press { id, x, y } => {
                self.finger = Some(Finger { id, from: zones.pixel(x, y), drags: self.finger.is_some() });
            }
            Input::Move { id, x, y } => {
                if let Some(finger) = self.finger.as_mut().filter(|finger| finger.id == id) {
                    finger.go(zones.pixel(x, y), zones);
                }
            }
            Input::Release { id, .. } => {
                let finger = self.finger.take_if(|finger| finger.id == id);
                return finger.is_some_and(|finger| !finger.drags) && self.leave();
            }
            Input::Cancel { .. } => self.finger = None,
            Input::Key(crate::Key::Accept | crate::Key::Back) => return self.leave(),
            _ => {}
        }
        false
    }

    fn leave(&mut self) -> bool {
        self.over = true;
        true
    }
}

/// Where the star of the title is.
fn star(zones: &Zones) -> [i32; 4] {
    places(zones, Main::Outside(1), Row::None, &Told::default()).main[0]
}
