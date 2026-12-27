//! Choosing a level: 23 pipes under a finger and one for free play, the planets above them.

use std::collections::BTreeMap;

use kit::column::{self, Column};
use kit::sprite::{Sheet, Sprite};
use kit::{Picture, Tone, motion, text};
use planet::Frame as Space;
use planet::build::marks::Marks;
use rules::{Cover, FREE, Free, Level, Side, State, campaign};

use crate::free::{Did, Item, Setup};
use crate::match_::PLAYER;
use crate::place::{Frame, Go, Place, Shared};
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::save::Save;
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// Pictures a second of what follows a finger.
const QUICK: f64 = 60.;
/// Degrees a second: once around in a minute.
const TURN: f64 = 6.;
/// Radius of a planet that is seen whole, as a part of the square it lies in.
const RADIUS: f64 = 0.46;
/// Milliseconds until the chosen planet lies as the match opens.
const NEARER: f64 = 600.;
/// Points a finger may move and it is still a tap.
const SLACK: f32 = 8.;
/// So far below the edge a column has nothing left to see.
const GONE: i32 = 50;

/// A level in the row.
struct Seen {
    level: Level,
    open: bool,
    won: Option<State>,
    stage: Option<Stage>,
    /// How it looks at first, beside the one in hand and in hand.
    shots: [Option<Shot>; 2],
}

/// A planet that is painted once and kept.
struct Shot {
    /// Of the square, and what stands out above it.
    size: i32,
    above: i32,
    picture: Picture,
    sky: Vec<bool>,
}

struct Finger {
    id: u32,
    from: (i32, i32),
    drags: bool,
}

pub(crate) struct Levels {
    row: Vec<Seen>,
    /// The level in hand, 0 is the first.
    hand: usize,
    /// Where the finger is in the row, also between two.
    at: f64,
    /// How high the columns stand.
    highs: Vec<f64>,
    /// Parts of a picture and of a notch that are left over.
    rest: f64,
    notches: f32,
    finger: Option<Finger>,
    over: bool,
    /// Pixels in hand and beside it that the planets have turned: right, left, in hand.
    turned: [Option<(i32, Shot)>; 3],
    /// Seconds since this level came into the hand.
    time: f64,
    /// Milliseconds since play was tapped.
    leaves: Option<f64>,
    begun: bool,
    /// The finger moved since the last picture.
    busy: bool,
    /// The columns of free play, when its pipe was tapped.
    setup: Option<Setup>,
}

impl Levels {
    /// In hand is the level that was left, or the first one that is not won yet.
    pub fn new(levels: &[Level], save: &Save) -> Self {
        let place = |id: u32| levels.iter().position(|level| level.id == id);
        let next = || levels.iter().position(|level| !save.won.contains_key(&level.id));
        let hand = save.playing.as_ref().and_then(|left| place(left.level())).or_else(next);
        // A free match leads back to where it was set up, with the next planet if it was won.
        let played = levels.last().and_then(|level| Free::of(level.id));
        let left =
            played.filter(|free| save.playing.as_ref().is_some_and(|game| game.level() == free.number()));
        let free = left.unwrap_or(save.free);
        let levels: Vec<Level> = levels.iter().filter(|level| level.id < FREE).cloned().collect();
        let mut new = Self::at(&levels, &save.won, hand.unwrap_or(levels.len()), free);
        if played.is_some() {
            new.hand = levels.len();
            new.setup = Some(Setup::new(free));
        }
        new
    }

    fn at(levels: &[Level], won: &BTreeMap<u32, State>, hand: usize, free: Free) -> Self {
        let mut before = true;
        let row: Vec<Seen> = levels
            .iter()
            .chain([&free.level()])
            .map(|level| {
                let won = won.get(&level.id).cloned();
                let open = before || won.is_some();
                before = won.is_some();
                Seen { level: level.clone(), open, won, stage: None, shots: [None, None] }
            })
            .collect();
        Self {
            highs: vec![-f64::from(GONE); row.len()],
            row,
            hand,
            at: hand as f64,
            rest: 0.,
            notches: 0.,
            finger: None,
            over: false,
            turned: [None, None, None],
            time: 0.,
            leaves: None,
            begun: false,
            busy: false,
            setup: None,
        }
    }

    fn choose(&mut self, level: usize, shared: &mut Shared) {
        if level != self.hand {
            self.hand = level;
            self.time = 0.;
            self.turned = [None, None, None];
            shared.output.sounds.push(Sound::Choose);
        }
    }

    /// One further or back, by a wheel or a key.
    fn go(&mut self, way: isize, shared: &mut Shared) {
        self.choose(self.hand.saturating_add_signed(way).min(self.row.len() - 1), shared);
        self.at = self.hand as f64;
    }

    fn play(&mut self, shared: &mut Shared) {
        let seen = &mut self.row[self.hand];
        if !seen.open {
            shared.output.sounds.push(Sound::No);
            return;
        }
        shared.output.sounds.push(Sound::Tap);
        let free = Free::of(seen.level.id);
        if let (Some(free), None) = (free, &self.setup) {
            self.setup = Some(Setup::new(free));
            self.turned = [None, None, None];
            return;
        }
        seen.begin();
        shared.set_free(free);
        // What comes next is kept with the match that begins.
        shared.save.free = free.map_or(shared.save.free, Setup::next);
        self.finger = None;
        self.leaves = Some(0.);
    }

    /// What a tap or a key did in free play.
    fn did(&mut self, did: Did, shared: &mut Shared) {
        let Some(setup) = &self.setup else { return };
        match did {
            Did::Nothing => {}
            Did::Closed => shared.output.sounds.push(Sound::No),
            Did::Chose => shared.output.sounds.push(Sound::Choose),
            Did::Other => {
                shared.output.sounds.push(Sound::Choose);
                let free = setup.free;
                let Some(seen) = self.row.last_mut() else { return };
                *seen = Seen { level: free.level(), open: true, won: None, stage: None, shots: [None, None] };
                self.turned = [None, None, None];
                self.time = 0.;
            }
            Did::Play => self.play(shared),
            Did::Levels => {
                shared.output.sounds.push(Sound::Tap);
                self.setup = None;
                self.highs.fill(-f64::from(GONE));
            }
        }
    }

    /// What of free play lies under a place.
    fn item(&self, zones: &Zones, spot: (i32, i32)) -> Option<Item> {
        let items = self.setup.as_ref()?.items(zones);
        items.into_iter().find(|(_, place)| inside(*place, spot)).map(|(item, _)| item)
    }

    /// The level of a slot: right, left, in hand.
    fn slot(&self, slot: usize) -> Option<usize> {
        match slot {
            0 | 1 if self.setup.is_some() => None,
            0 => Some(self.hand + 1).filter(|level| *level < self.row.len()),
            1 => self.hand.checked_sub(1),
            _ => Some(self.hand),
        }
    }

    /// Left edge of a column.
    fn left(&self, zones: &Zones, level: usize) -> i32 {
        let (first, wide) = self.slim(zones);
        first + level as i32 * wide + if level > self.hand { column::WIDTH - wide } else { 0 }
    }

    /// Left edge of the first column, and how wide all but one are.
    fn slim(&self, zones: &Zones) -> (i32, i32) {
        let others = self.row.len() as i32 - 1;
        let wide = (zones.width - column::WIDTH) / others;
        ((zones.width - column::WIDTH - wide * others) / 2, wide)
    }

    fn wanted(&self, zones: &Zones, level: usize) -> f64 {
        let size = self.row[level].level.first.n as i32;
        f64::from(zones.bottom) + motion::wave(zones.upright, size, level as f64 - self.at)
    }

    /// The column under a place, to its full height.
    fn column(&self, zones: &Zones, (x, y): (i32, i32)) -> Option<usize> {
        (0..self.row.len()).find(|level| inside(self.place(zones, *level), (x, y)))
    }

    /// Where a finger hits a column that has come to rest.
    fn place(&self, zones: &Zones, level: usize) -> [i32; 4] {
        let (x, high) = (self.left(zones, level), whole(self.wanted(zones, level)));
        if level == self.hand {
            return column::place(&Picture::new(0, zones.height as usize, Tone::Glacier), x, high);
        }
        [x, zones.height - high - 8, self.slim(zones).1, high + 8]
    }

    fn tap(&mut self, zones: &Zones, spot: (i32, i32), shared: &mut Shared) {
        if self.setup.is_some() {
            let item = self.item(zones, spot);
            if let (Some(setup), Some(item)) = (&mut self.setup, item) {
                let did = setup.tap(item, zones);
                self.did(did, shared);
            }
            return;
        }
        let planet = (0..3).rev().find(|slot| {
            let [x, y, size] = square(zones, *slot);
            let (across, down) = (2 * (spot.0 - x) - size, 2 * (spot.1 - y) - size);
            across * across + down * down < size * size
        });
        let hit = self.column(zones, spot).or(planet.and_then(|slot| self.slot(slot)));
        match hit {
            Some(level) if level == self.hand => self.play(shared),
            Some(level) => {
                self.choose(level, shared);
                self.at = level as f64;
            }
            None => {}
        }
    }

    /// The columns go a third of the way in each picture. True if one of them moved.
    fn follow(&mut self, zones: &Zones, seconds: f64, still: bool) -> bool {
        self.rest = (self.rest + seconds * QUICK).min(QUICK);
        let steps = (self.rest + 1e-6).floor();
        self.rest = (self.rest - steps).max(0.);
        let mut moved = false;
        for level in 0..self.row.len() {
            let (wanted, before) = (self.wanted(zones, level), self.highs[level]);
            let high = &mut self.highs[level];
            if still {
                *high = wanted;
            }
            for _ in 0..steps as u32 {
                *high = motion::follow(*high, wanted);
            }
            moved |= *high != before;
        }
        moved
    }

    /// Paints what is missing, one planet at a time so that a finger never waits. True if something new is in sight.
    fn paint(&mut self, zones: &Zones, all: bool) -> bool {
        let mut fresh = false;
        for slot in [2, 1, 0] {
            let Some(level) = self.slot(slot) else { continue };
            let [.., size] = square(zones, slot);
            fresh |= (all || !fresh) && self.row[level].prepare(slot / 2, size, zones);
        }
        fresh
    }

    /// The nearest level that has no picture yet gets one, before a finger asks for it. False if all have.
    fn ahead(&mut self, zones: &Zones) -> bool {
        let mut levels: Vec<usize> = (0..self.row.len()).collect();
        levels.sort_by_key(|level| level.abs_diff(self.hand));
        levels.into_iter().any(|level| {
            (0..2).any(|large| {
                let [.., size] = square(zones, large * 2);
                self.row[level].prepare(large, size, zones)
            })
        })
    }

    /// Paints one planet that has turned by a pixel. True if there was one.
    fn turn(&mut self, zones: &Zones) -> bool {
        for slot in 0..3 {
            let Some(level) = self.slot(slot) else { continue };
            let [.., size] = square(zones, slot);
            let pixels = (self.time * speed(size)) as i32;
            if pixels != self.turned[slot].as_ref().map_or(0, |(before, _)| *before) {
                let east = f64::from(pixels) / speed(size) * TURN;
                self.turned[slot] = Some((pixels, self.row[level].shot(size, east % 360., zones)));
                return true;
            }
        }
        false
    }

    /// Seconds until the first planet has turned by a pixel.
    fn next(&self, zones: &Zones) -> f64 {
        let left = |slot| {
            let [.., size] = square(zones, slot);
            ((self.time * speed(size)).floor() + 1.) / speed(size) - self.time
        };
        left(0).min(left(2)).max(0.001)
    }

    fn draw(&self, picture: &mut Picture, zones: &Zones) {
        picture.tones.fill(Tone::Glacier);
        for slot in 0..3 {
            let shot = self.slot(slot).and_then(|level| self.row[level].shots[slot / 2].as_ref());
            if let Some(shot) = self.turned[slot].as_ref().map(|(_, shot)| shot).or(shot) {
                let [x, y, _] = square(zones, slot);
                shot.draw(picture, x, y);
            }
        }
        let [_, y, size] = square(zones, 2);
        let below = if zones.upright { 24 } else { 6 };
        if let Some(setup) = &self.setup {
            let held = self.finger.as_ref().filter(|finger| !finger.drags);
            setup.draw(picture, zones, held.and_then(|finger| self.item(zones, finger.from)), None);
            if let Some(ms) = setup.sinks().filter(|_| setup.begins()) {
                self.columns(picture, zones, Some(ms));
            }
            return;
        }
        let title = &self.row[self.hand].level.title;
        text::centred(picture, title, zones.width / 2, y + size + below, true, Tone::Night);
        self.columns(picture, zones, None);
    }

    /// `leaves`: milliseconds since they began to sink.
    fn columns(&self, picture: &mut Picture, zones: &Zones, leaves: Option<f64>) {
        for (level, seen) in self.row.iter().enumerate() {
            let (x, mut high) = (self.left(zones, level), whole(self.highs[level]));
            if let Some(ms) = leaves {
                high = motion::sink(ms, high + GONE) - GONE;
            }
            let light = if seen.won.is_some() { high } else { 0 };
            if level != self.hand {
                let slim =
                    column::Slim { width: self.slim(zones).1, closed: !seen.open, light, side: PLAYER as u8 };
                slim.draw(picture, x, high);
                continue;
            }
            if self.over {
                high += column::OVER;
            }
            let pressed = |finger: &Finger| !finger.drags && self.column(zones, finger.from) == Some(level);
            if seen.open && self.finger.as_ref().is_some_and(pressed) {
                high += column::PRESSED;
            }
            Column {
                sign: seen.open.then(|| sprite(Sheet::SignsBig, "play")),
                state: if seen.open { column::State::Ready } else { column::State::Dark },
                ring: seen.open,
                light,
                ..Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
            }
            .draw(picture, x, high);
        }
    }

    /// The columns sink, the planets beside it go aside, and this one comes to where the match has it.
    fn leave(&mut self, picture: &mut Picture, zones: &Zones, ms: f64) {
        let part = (ms / NEARER).min(1.);
        let part = part * part * (3. - 2. * part);
        let [x, y, size] = square(zones, 2);
        let (from, to) = (room(size, zones), Room::of(zones));
        let way = |a: f64, b: f64| a + (b - a) * part;
        let pixels = |a: usize, b: usize| way(a as f64, b as f64).round() as usize;
        let shown = Room {
            frame: Space {
                width: pixels(from.frame.width, to.frame.width),
                height: pixels(from.frame.height, to.frame.height),
                above: way(from.frame.above, to.frame.above).round(),
                below: way(from.frame.below, to.frame.below).round(),
            },
            ..to
        };
        let left = way(x.into(), to.x.into()).round() as i32;
        let top = way(f64::from(y) - from.frame.above, to.y.into()).round() as i32;
        let east = (self.time * TURN + 180.).rem_euclid(360.) - 180.;
        picture.tones.fill(Tone::Glacier);
        for (slot, aside) in [(0, 1.), (1, -1.)] {
            let Some(level) = self.slot(slot) else { continue };
            let still = self.row[level].shots[0].as_ref();
            if let Some(shot) = self.turned[slot].as_ref().map(|(_, shot)| shot).or(still) {
                let [x, y, size] = square(zones, slot);
                shot.draw(picture, x + (aside * part * f64::from(zones.width / 2 + size)) as i32, y);
            }
        }
        if let Some(stage) = &mut self.row[self.hand].stage {
            stage.aside(east * (1. - part), part);
            Shot::take(stage, shown).draw(picture, left, top + shown.frame.above as i32);
        }
        match &self.setup {
            Some(setup) => setup.draw(picture, zones, None, Some(ms)),
            None => self.columns(picture, zones, Some(ms)),
        }
    }
}

impl Seen {
    /// Whether the end that was saved has the land this level has today.
    fn fits(&self) -> bool {
        let land = |state: &State| state.tiles.iter().map(|tile| tile.land).collect::<Vec<_>>();
        self.won.as_ref().is_none_or(|won| land(won) == land(&self.level.first))
    }

    /// A planet that was won lies as the level opens, so nothing turns when it begins again.
    fn stage(&mut self) -> &mut Stage {
        let fits = self.fits();
        let (first, won, open) = (&self.level.first, &self.won, self.open);
        self.stage.get_or_insert_with(|| match won {
            _ if !open => Stage::closed(first.n),
            Some(won) if !fits => Stage::new(won),
            Some(won) => {
                let mut stage = Stage::new(first);
                stage.show(won, &Marks::default());
                stage
            }
            None => Stage::new(first),
        })
    }

    /// From here on it shows how the level begins.
    fn begin(&mut self) {
        if self.fits() {
            let first = self.level.first.clone();
            self.stage().show(&first, &Marks::default());
        } else {
            self.stage = Some(Stage::new(&self.level.first));
        }
    }

    /// Paints the first look if there is none of this size. True if it did.
    fn prepare(&mut self, large: usize, size: i32, zones: &Zones) -> bool {
        let there = self.shots[large].as_ref().is_some_and(|shot| shot.size == size);
        if !there {
            self.shots[large] = Some(self.shot(size, 0., zones));
        }
        !there
    }

    fn shot(&mut self, size: i32, east: f64, zones: &Zones) -> Shot {
        let stage = self.stage();
        stage.aside(east, 0.);
        Shot::take(stage, room(size, zones))
    }
}

impl Shot {
    fn take(stage: &mut Stage, room: Room) -> Shot {
        stage.step(0., room, true);
        let mut picture = Picture::new(room.frame.width, room.frame.height, Tone::Glacier);
        stage.draw(&mut picture);
        let sky = sky(&picture);
        Shot { size: picture.width as i32, above: room.frame.above as i32, picture, sky }
    }

    /// `x`, `y`: of the square.
    fn draw(&self, picture: &mut Picture, x: i32, y: i32) {
        for (i, tone) in self.picture.tones.iter().enumerate().filter(|(i, _)| !self.sky[*i]) {
            let (across, down) = ((i % self.picture.width) as i32, (i / self.picture.width) as i32);
            picture.set(x + across, y - self.above + down, *tone);
        }
    }
}

/// Which pixels are the sky around a planet: all of its tone that lead to the edge.
fn sky(picture: &Picture) -> Vec<bool> {
    let (wide, high) = (picture.width, picture.height);
    let mut sky = vec![false; wide * high];
    let edge =
        |i: &usize| i.is_multiple_of(wide) || i % wide == wide - 1 || i / wide == 0 || i / wide == high - 1;
    let mut open: Vec<usize> = (0..sky.len()).filter(edge).collect();
    while let Some(i) = open.pop() {
        if sky[i] || picture.tones[i] != Tone::Glacier {
            continue;
        }
        sky[i] = true;
        let (x, y) = (i % wide, i / wide);
        let beside = [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < wide, i + 1),
            (y > 0, i.wrapping_sub(wide)),
            (y + 1 < high, i + wide),
        ];
        open.extend(beside.into_iter().filter(|(there, _)| *there).map(|(_, i)| i));
    }
    sky
}

/// Left, top and size of the square a planet lies in: right, left, in hand.
pub(crate) fn square(zones: &Zones, slot: usize) -> [i32; 3] {
    let Zones { width, height, top, bottom, upright, .. } = *zones;
    let part = |size: i32, percent: i32| (size * percent + 50) / 100;
    let size = if upright { (width - 60).min(height - top - bottom - 250) } else { height - 130 };
    let first = if upright { top + 34 } else { 6 };
    let small = part(size, if upright { 50 } else { 74 });
    let y = first + size - part(small, if upright { 20 } else { 80 });
    match (slot, upright) {
        (0, true) => [width - part(small, 58), y, small],
        (0, false) => [width / 2 + part(size, 62), y, small],
        (1, true) => [-part(small, 42), y, small],
        (1, false) => [width / 2 - part(size, 62) - small, y, small],
        _ => [width / 2 - size / 2, first, size],
    }
}

/// The picture of a planet that is seen whole, with a third more above it for what stands there.
pub(crate) fn room(size: i32, zones: &Zones) -> Room {
    let above = size / 3;
    let frame =
        Space { width: size as usize, height: (size + above) as usize, above: above.into(), below: 0. };
    Room { x: 0, y: 0, frame, point: zones.points.into() }
}

/// Pixels a second that the middle of a planet of this size goes.
fn speed(size: i32) -> f64 {
    TURN.to_radians() * RADIUS * f64::from(size)
}

fn whole(high: f64) -> i32 {
    high.round() as i32
}

fn inside([left, top, width, height]: [i32; 4], (x, y): (i32, i32)) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

impl Place for Levels {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        if self.leaves.is_some() {
            return;
        }
        match input {
            Input::Screen(_) => self.turned = [None, None, None],
            Input::Press { id, x, y } if self.finger.is_none() => {
                self.finger = Some(Finger { id, from: zones.pixel(x, y), drags: false });
            }
            Input::Move { id, x, y } => {
                let Some(finger) = self.finger.as_mut().filter(|finger| finger.id == id) else { return };
                let (x, y) = zones.pixel(x, y);
                let far = (x - finger.from.0).abs().max((y - finger.from.1).abs());
                finger.drags |= far as f32 * zones.points > SLACK;
                if finger.drags && self.setup.is_none() {
                    self.busy = true;
                    let (count, last) = (self.row.len() as f64, self.row.len() - 1);
                    let along = (f64::from(x) + 0.5) / f64::from(zones.width) * count;
                    self.at = (along - 0.5).clamp(0., last as f64);
                    self.choose((along.max(0.) as usize).min(last), shared);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some(finger) = self.finger.take_if(|finger| finger.id == id) else { return };
                self.at = self.hand as f64;
                if !finger.drags && matches!(input, Input::Release { .. }) {
                    self.tap(&zones, finger.from, shared);
                }
            }
            Input::Key(key) if let Some(setup) = &mut self.setup => {
                let did = setup.key(key, &zones);
                self.did(did, shared);
            }
            Input::Hover { .. } | Input::Wheel { .. } if self.setup.is_some() => {}
            Input::Hover { x, y } => {
                self.over = self.column(&zones, zones.pixel(x, y)) == Some(self.hand);
            }
            Input::Wheel { notches, .. } => {
                self.notches += notches;
                let steps = self.notches.trunc();
                self.notches -= steps;
                if steps != 0. {
                    self.go(-steps as isize, shared);
                }
            }
            Input::Key(Key::Left | Key::Down) => self.go(-1, shared),
            Input::Key(Key::Right | Key::Up) => self.go(1, shared),
            Input::Key(Key::Accept) => self.play(shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        if let Some(ms) = &mut self.leaves {
            *ms = if still { NEARER } else { *ms + seconds * 1000. };
            let ms = *ms;
            self.leave(picture, &zones, ms);
            let go = (ms >= NEARER).then_some(Go::Play(self.hand));
            return Frame { fresh: true, next: Some(0.), go };
        }
        let moved = match &mut self.setup {
            Some(setup) => setup.step(seconds, still),
            None => self.follow(&zones, seconds, still),
        };
        let first = !std::mem::replace(&mut self.begun, true);
        // To build a planet takes as long as a few pictures: it waits until the finger rests.
        let busy = std::mem::take(&mut self.busy);
        let painted = !busy && self.paint(&zones, still || first);
        let mut fresh = shared.stale || moved || painted;
        let mut next = (fresh || busy).then_some(0.);
        if !moved && !painted && self.finger.is_none() {
            // The setup of free play shows no other planet.
            if self.setup.is_none() && self.ahead(&zones) {
                next = Some(0.);
            } else if !still {
                self.time += seconds;
                fresh |= self.turn(&zones);
                next = Some(self.next(&zones));
            }
        }
        if fresh {
            self.draw(picture, &zones);
        }
        Frame { fresh, next, go: None }
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        if let Some(setup) = &self.setup {
            return vec![setup.said()];
        }
        let Seen { level, open, won, .. } = &self.row[self.hand];
        let state = if won.is_some() {
            "won"
        } else if *open {
            "open"
        } else {
            "closed"
        };
        if level.id >= FREE {
            return vec![format!("Free play, {}, {state}", level.title)];
        }
        vec![format!("Level {}, {}, {state}", level.id, level.title)]
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if let Some(setup) = &self.setup {
            return setup.controls(&zones);
        }
        let control = |(level, seen): (usize, &Seen)| Control {
            name: if level == self.hand { "Play".into() } else { seen.level.title.clone() },
            place: self.place(&zones, level),
            on: seen.open || level != self.hand,
        };
        self.row.iter().enumerate().map(control).collect()
    }
}

/// So many levels are won, and this one is in the hand.
fn scene(won: usize, hand: usize) -> Box<dyn Place> {
    let levels = campaign();
    let ends = levels[..won].iter().map(|level| (level.id, end(level))).collect();
    Box::new(Levels::at(&levels, &ends, hand, FIRST))
}

/// What the scenes and the tests set up.
const FIRST: Free = Free { size: 5, rivals: 2, sharp: 3, planet: 471 };

/// Free play is set up, or a number is typed in and has these digits so far.
fn free(typed: Option<&[u32]>) -> Box<dyn Place> {
    let levels = campaign();
    let ends = levels.iter().map(|level| (level.id, end(level))).collect();
    let mut place = Levels::at(&levels, &ends, levels.len(), FIRST);
    place.setup = Some(Setup::typing(FIRST, typed));
    Box::new(place)
}

/// An end as a player could leave it: all land red, with panels and drills on it.
fn end(level: &Level) -> State {
    let mut state = level.first.clone();
    let mut free = 0;
    for tile in state.tiles.iter_mut().filter(|tile| tile.land) {
        if tile.cover != Cover::Base || tile.side != Some(Side::Red) {
            free += 1;
            tile.cover = [Cover::Panels, Cover::Empty, Cover::Drill, Cover::Empty][free % 4];
            tile.unit = tile.unit.filter(|unit| unit.side == Side::Red);
        }
        tile.side = Some(Side::Red);
    }
    state
}

pub(crate) const SCENES: &[Scene] = &[
    ("levels", || scene(3, 3)),
    ("levels-won", || scene(13, 10)),
    ("levels-closed", || scene(3, 12)),
    ("levels-last", || scene(22, 22)),
    ("free", || free(None)),
    ("free-number", || free(Some(&[5, 2]))),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen};

    const PHONE: Screen = Screen { width: 1170, height: 2532, density: 3., covered: [47., 0., 34., 0.] };

    fn begin(won: usize, hand: usize) -> (Levels, Shared, Picture) {
        let levels = campaign();
        let ends = levels[..won].iter().map(|level| (level.id, end(level))).collect();
        let mut shared = Shared::new(None);
        shared.screen = PHONE;
        (Levels::at(&levels, &ends, hand, FIRST), shared, PHONE.picture())
    }

    #[test]
    fn a_finger_passes_all_levels_without_a_jump() {
        let (mut place, mut shared, mut picture) = begin(3, 0);
        place.frame(&mut shared, 1., &mut picture);
        let y = PHONE.height as f32 / 2.;
        place.input(&mut shared, Input::Press { id: 1, x: 0., y });
        let mut passed = vec![0];
        for x in 0..PHONE.width / 10 {
            place.input(&mut shared, Input::Move { id: 1, x: x as f32 * 10., y });
            let before = place.highs.clone();
            place.frame(&mut shared, 1. / QUICK, &mut picture);
            assert!(place.highs.iter().zip(&before).all(|(now, before)| (now - before).abs() < 6.));
            if passed.last() != Some(&place.hand) {
                passed.push(place.hand);
            }
        }
        assert_eq!(passed, (0..24).collect::<Vec<_>>());
        place.input(&mut shared, Input::Release { id: 1, x: 0., y });
        assert_eq!((place.hand, place.at), (23, 23.));
    }

    #[test]
    fn the_match_begins_on_the_planet_that_was_chosen() {
        let (mut place, mut shared, mut picture) = begin(14, 11);
        for _ in 0..90 {
            place.frame(&mut shared, 1. / QUICK, &mut picture);
        }
        assert!(place.time > 0.);
        place.input(&mut shared, Input::Key(Key::Accept));
        let mut go = None;
        for _ in 0..40 {
            go = go.or(place.frame(&mut shared, 1. / QUICK, &mut picture).go);
        }
        assert_eq!(go, Some(Go::Play(11)));
        let mut stage = Stage::new(&campaign()[11].first);
        stage.step(0., Room::of(&Zones::new(&PHONE)), true);
        let mut opens = PHONE.picture();
        stage.draw(&mut opens);
        // The camera comes to rest within a pixel, so some edges differ.
        let other = picture.tones.iter().zip(&opens.tones).filter(|(now, then)| now != then).count();
        assert!(other * 100 < 3 * opens.tones.len(), "{other}");
    }

    #[test]
    fn a_level_opens_with_the_win_before_it() {
        for (level, open) in [(2, true), (3, true), (4, false)] {
            let (mut place, mut shared, _) = begin(3, level);
            place.input(&mut shared, Input::Key(Key::Accept));
            assert_eq!(place.leaves.is_some(), open, "level {}", level + 1);
        }
    }

    #[test]
    fn a_tap_on_a_column_or_a_planet_chooses_it() {
        let zones = Zones::new(&PHONE);
        let tap = |place: &mut Levels, spot, shared: &mut Shared| place.tap(&zones, spot, shared);
        for (hand, level) in [(3, 9), (9, 0), (9, 16)] {
            let (mut place, mut shared, _) = begin(3, hand);
            let [x, y, wide, _] = place.place(&zones, level);
            tap(&mut place, (x + wide / 2, y + 20), &mut shared);
            assert_eq!(place.hand, level);
        }
        let (mut place, mut shared, _) = begin(3, 3);
        let [x, y, size] = square(&zones, 0);
        tap(&mut place, (x + size / 3, y + size / 2), &mut shared);
        assert_eq!(place.hand, 4);
    }

    #[test]
    fn a_planet_that_was_won_shows_its_end() {
        let (mut place, ..) = begin(3, 3);
        let zones = Zones::new(&PHONE);
        let mut stage = Stage::new(&place.row[1].level.first);
        stage.show(&end(&place.row[1].level), &Marks::default());
        stage.aside(0., 0.);
        let shown = place.row[1].shot(100, 0., &zones);
        assert!(shown.picture.tones == Shot::take(&mut stage, room(100, &zones)).picture.tones);
    }

    #[test]
    fn a_picture_is_only_made_when_something_moves() {
        let mut game = Game::scene("levels").unwrap();
        game.input(Input::Still(true));
        while game.frame(0.1).fresh {}
        assert!((0..50).all(|_| !game.frame(0.1).fresh));
    }
}
