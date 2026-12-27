//! The win and the loss.

use std::f64::consts::TAU;

use kit::column::{self, Column, Piece, Slim, State as Look, Tag, finger};
use kit::sprite::{Paint, Sheet, Sprite};
use kit::{Picture, Tone, motion, text};
use planet::Frame as Free;
use planet::build::marks::Marks;
use rules::{Cover, FREE, Level, Rank, Side, State, TileId, neighbours};

use super::hud::Zones;
use super::stage::{Room, Stage};
use crate::match_::{Match, PLAYER, begin, find};
use crate::place::{Frame, Go, Place, Shared};
use crate::scenes::Scene;
use crate::sound::Sound;
use crate::{Control, Input, Key};

/// Milliseconds until the light of the realm reaches the next tiles.
const RING: f64 = 83.0;
/// Milliseconds in which the planet turns once.
const TURN: f64 = 16_000.0;
/// Low enough that nothing of a column is seen.
const AWAY: i32 = -70;
/// From this level on a loss offers more ore.
const EASIER: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Next,
    Again,
    Easier,
    Pause,
}

/// What the match does after an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ended {
    /// It is for the planet.
    Past,
    Held,
    /// Another match stands in `shared.save.playing`.
    Begun,
    Go(Go),
    Pause,
}

/// The end of a match, over the planet as it stood then.
pub(crate) struct Ending {
    /// `Level::id`.
    level: u32,
    name: String,
    winner: Side,
    state: State,
    /// The own land by its way from a base.
    rings: Vec<Vec<TileId>>,
    /// The ring that is lit. None: the planet has not been told yet.
    lit: Option<usize>,
    /// The last level is won.
    last: bool,
    /// Milliseconds since it began, and how long the planet has turned.
    ms: f64,
    turned: f64,
    turns: bool,
    held: Option<(u32, Item, bool)>,
    over: Option<Item>,
}

/// A column and where it stands.
struct Stand {
    x: i32,
    height: i32,
    /// How many columns begin before it.
    after: usize,
    look: Shape,
    item: Option<Item>,
}

enum Shape {
    Wide(Column),
    Slim(Slim),
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("the file has this sprite")
}

/// The part of the picture that is left for the planet: a base at its upper edge stays below the line.
pub(crate) fn room(zones: &Zones) -> Room {
    let (above, below) =
        if zones.upright { (zones.top + 104, column::up(zones.big, zones.bottom) + 60) } else { (34, 34) };
    let (width, height) = (zones.width as usize, zones.height as usize);
    let frame = Free { width, height, above: above.into(), below: below.into() };
    Room { frame, ..Room::of(zones) }
}

/// What the player has built and raised: a base, then in turns panels, a drill, a unit.
fn built(state: &State) -> Vec<&'static Sprite> {
    let own = || state.tiles.iter().filter(|tile| tile.side == Some(PLAYER));
    let covers = |cover, name| (sprite(Sheet::Tiles, name), own().filter(|tile| tile.cover == cover).count());
    let units = |rank, name| {
        let units = own().filter_map(|tile| tile.unit).filter(|unit| unit.side == PLAYER);
        (sprite(Sheet::Units, name), units.filter(|unit| unit.rank == rank).count())
    };
    let kinds = [covers(Cover::Panels, "panels"), covers(Cover::Drill, "drill")];
    let ranks = [units(Rank::Three, "unit-3"), units(Rank::Two, "unit-2"), units(Rank::One, "unit-1")];
    let mut raised =
        (0..4).flat_map(|round| ranks.iter().filter(move |(_, count)| *count > round).map(|(name, _)| *name));
    let mut list = vec![sprite(Sheet::Tiles, "base")];
    for round in 0..4 {
        list.extend(kinds.iter().filter(|(_, count)| *count > round).map(|(name, _)| *name));
        list.extend(raised.next());
    }
    list
}

/// The own land, by its way from the nearest base.
fn rings(state: &State) -> Vec<Vec<TileId>> {
    let own = |at: &TileId| state.tiles[*at].side == Some(PLAYER);
    let base = |at: &TileId| own(at) && state.tiles[*at].cover == Cover::Base;
    let mut seen = vec![false; state.tiles.len()];
    let mut rings = Vec::new();
    let mut ring: Vec<TileId> = (0..state.tiles.len()).filter(base).collect();
    while !ring.is_empty() {
        ring.iter().for_each(|&at| seen[at] = true);
        let mut next = Vec::new();
        for near in ring.iter().flat_map(|&at| neighbours(state.n, at)) {
            if own(near) && !std::mem::replace(&mut seen[*near], true) {
                next.push(*near);
            }
        }
        rings.push(std::mem::replace(&mut ring, next));
    }
    rings
}

impl Ending {
    /// The end of the match that is played, None as long as nobody has won. A win is saved here.
    pub fn of(shared: &mut Shared) -> Option<Self> {
        let game = shared.save.playing.as_ref()?;
        let winner = game.winner()?;
        let (level, state) = (game.level(), game.state().clone());
        let name = find(&shared.levels, level)?.title.clone();
        let free = level >= FREE;
        let last = !free && shared.levels.iter().all(|known| known.id <= level || known.id >= FREE);
        let won = winner == PLAYER;
        if won {
            if !free && shared.save.won.get(&level).is_none_or(|before| state.turn < before.turn) {
                shared.save.won.insert(level, state.clone());
            }
            shared.save.playing = None;
            shared.output.save = Some(shared.save.to_string());
        }
        shared.output.sounds.push(if won { Sound::Win } else { Sound::Loss });
        Some(Self {
            level,
            name,
            winner,
            rings: if won { rings(&state) } else { Vec::new() },
            state,
            lit: None,
            last: won && last,
            ms: 0.0,
            turned: 0.0,
            turns: won,
            held: None,
            over: None,
        })
    }

    fn won(&self) -> bool {
        self.winner == PLAYER
    }

    /// The columns from left to right.
    fn stands(&self, zones: &Zones) -> Vec<Stand> {
        match () {
            () if self.last => self.organ(zones),
            () if self.won() => self.valley(zones),
            () => self.dark(zones),
        }
    }

    fn plain(&self, zones: &Zones) -> Column {
        Column::new(sprite(Sheet::Tiles, "plain"), zones.big)
    }

    fn carries(&self, zones: &Zones, sign: &str) -> Column {
        Column { sign: Some(sprite(Sheet::SignsBig, sign)), ..self.plain(zones) }
    }

    /// The lowest column of a win.
    fn low(zones: &Zones) -> i32 {
        if zones.upright { column::down(zones.big, zones.bottom) - 10 } else { zones.bottom + 18 }
    }

    /// Play in the middle, and on both sides what was built, higher and higher.
    fn valley(&self, zones: &Zones) -> Vec<Stand> {
        let built = built(&self.state);
        // The places left, below 0, and right of play in the order of what was built.
        let (rises, order): (&[i32], &[i32]) = if zones.upright {
            (&[0, 22, 62], &[2, -1, -2, 1])
        } else {
            (&[0, 8, 24, 52, 92], &[4, -3, -4, -2, 3, 1, 2, -1])
        };
        let most = rises.len() as i32 - 1;
        let stand = |place: i32| {
            let away = place.unsigned_abs() as usize;
            let column = match order.iter().position(|&other| other == place) {
                None => Column { ring: true, ..self.carries(zones, "play") },
                Some(i) => built.get(i).map_or(self.plain(zones), |thing| Column::new(thing, zones.big)),
            };
            Stand {
                x: (zones.width + 1) / 2 - 26 + place * column::WIDTH,
                height: Self::low(zones) + rises[away],
                after: most as usize - away,
                look: Shape::Wide(column),
                item: (place == 0).then_some(Item::Next),
            }
        };
        (-most..=most).map(stand).collect()
    }

    /// All levels, each with its light.
    fn organ(&self, zones: &Zones) -> Vec<Stand> {
        let width = (zones.width - column::WIDTH) / 16;
        let left = (zones.width - column::WIDTH - 16 * width) / 2;
        let most = if zones.upright { 62 } else { 92 };
        let stand = |i: i32| {
            let away = (i - 8).abs();
            let (look, item) = if away == 0 {
                let play = Column { ring: true, ..self.carries(zones, "play") };
                (Shape::Wide(play), Some(Item::Next))
            } else {
                (Shape::Slim(Slim { width, ..Slim::default() }), None)
            };
            Stand {
                x: left + i * width + if i > 8 { column::WIDTH - width } else { 0 },
                // A slim one is as high as its back, play as its front.
                height: Self::low(zones) + 26 + most * away * away / 64,
                after: 8 - away as usize,
                look,
                item,
            }
        };
        (0..17).map(stand).collect()
    }

    /// Dark columns, again in the middle.
    fn dark(&self, zones: &Zones) -> Vec<Stand> {
        let most = (zones.width + 103) / 104;
        let up = column::up(zones.big, zones.bottom);
        let stand = |i: i32| {
            let (height, column, item) = match i {
                0 => (up, Column { ring: true, ..self.carries(zones, "again") }, Some(Item::Again)),
                1 if self.level >= EASIER => {
                    let more = vec![Piece::sign(sprite(Sheet::Signs, "ore")), Piece::text("+5")];
                    let tag = Some(Tag { price: more, change: Vec::new() });
                    (up, Column { tag, ..self.carries(zones, "again") }, Some(Item::Easier))
                }
                _ => {
                    let height = zones.bottom + [2, 9, 4, 12, 0, 7, 3][(i + 7).rem_euclid(7) as usize] + 4;
                    (height, Column { state: Look::Dark, ..self.plain(zones) }, None)
                }
            };
            Stand {
                x: (zones.width + 1) / 2 - 26 + i * column::WIDTH,
                height,
                after: (i + most) as usize,
                look: Shape::Wide(column),
                item,
            }
        };
        (-most..=most).map(stand).collect()
    }

    /// Milliseconds until all stands there.
    fn long(&self, zones: &Zones) -> f64 {
        let after = self.stands(zones).iter().map(|stand| stand.after).max().unwrap_or(0) as f64;
        let risen = 160.0 + motion::RISE_NEXT * after;
        let light = if self.won() { motion::CLIMB_NEXT * after + 400.0 } else { 0.0 };
        (risen + light).max(RING * self.rings.len() as f64)
    }

    /// Goes on by some seconds. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, shared: &Shared, stage: &mut Stage) -> bool {
        let zones = Zones::new(&shared.screen);
        let long = self.long(&zones);
        let rises = self.ms <= long;
        let over = (self.ms + seconds * 1000.0 - long).clamp(0.0, seconds * 1000.0);
        self.ms = if shared.still { f64::INFINITY } else { self.ms + seconds * 1000.0 };
        let ring = (self.ms / RING) as usize;
        let ring = ring.min(self.rings.len());
        if self.lit != Some(ring) {
            self.lit = Some(ring);
            let flash = self.rings.get(ring).cloned().unwrap_or_default();
            stage.show(&self.state, &Marks { flash, ..Marks::default() });
        }
        self.turns &= !shared.still && self.turned < TURN;
        if self.turns {
            // Slow at both ends.
            let way = |ms: f64| (ms / TURN) - (ms / TURN * TAU).sin() / TAU;
            let before = way(self.turned);
            self.turned = (self.turned + over).min(TURN);
            stage.turn((way(self.turned) - before) * 360.0);
        }
        stage.step(seconds, room(&zones), shared.still) || rises
    }

    /// Seconds until the next step is wanted.
    pub fn next(&self, shared: &Shared, stage: &Stage) -> Option<f64> {
        match () {
            () if self.ms <= self.long(&Zones::new(&shared.screen)) => Some(1.0 / 60.0),
            () if self.turns => Some(1.0 / 30.0),
            () => stage.next(),
        }
    }

    /// The line and the columns, over the planet.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones) {
        let (middle, y) = ((zones.width + 1) / 2, if zones.upright { zones.top + 58 } else { 10 });
        let line = self.line();
        if text::width(&line, true) <= zones.width - 20 {
            text::centred(picture, &line, middle, y, true, Tone::Night);
        } else {
            text::centred(picture, &self.name, middle, y - 26, true, Tone::Night);
            text::centred(picture, self.rest(), middle, y, true, Tone::Night);
        }
        if !self.won() {
            let [x, y, ..] = pause(zones);
            let ink = Paint { ink: Some(Tone::Night), ..Paint::default() };
            pause_sign(zones).draw(picture, x, y, ink);
        }
        for Stand { x, height, after, look, item } in self.stands(zones) {
            let risen = self.ms - motion::RISE_NEXT * after as f64;
            let touch = match self.held {
                _ if item.is_none() => 0,
                Some((_, held, true)) if item == Some(held) => column::PRESSED,
                _ if self.over == item => column::OVER,
                _ => 0,
            };
            let at = AWAY + motion::rise(risen, height - AWAY) + touch;
            // The light climbs when the outermost column stands.
            let climbed = self.ms - 160.0 - motion::CLIMB_NEXT * after as f64;
            let light = if self.won() { motion::climb(climbed, height) } else { 0 };
            match look {
                Shape::Wide(column) if item.is_some() => column.draw(picture, x, at),
                Shape::Wide(column) => Column { light, ..column }.draw(picture, x, at),
                Shape::Slim(slim) => {
                    Slim { light, ..slim }.draw(picture, x, at);
                }
            }
        }
    }

    fn items(&self, zones: &Zones) -> Vec<(Item, column::Place)> {
        let floor = Picture::new(0, zones.height as usize, Tone::Glacier);
        let columns = self.stands(zones).into_iter();
        let mut items: Vec<_> = columns
            .filter_map(|stand| Some((stand.item?, column::place(&floor, stand.x, stand.height))))
            .collect();
        if !self.won() {
            items.push((Item::Pause, finger(pause(zones), zones.points)));
        }
        items
    }

    pub fn input(&mut self, shared: &mut Shared, input: Input) -> Ended {
        let zones = Zones::new(&shared.screen);
        let items = self.items(&zones);
        let under = |x, y| {
            let (x, y) = zones.pixel(x, y);
            let inside = |&&(_, [left, top, width, height]): &&(Item, column::Place)| {
                (left..left + width).contains(&x) && (top..top + height).contains(&y)
            };
            items.iter().find(inside).map(|(item, _)| *item)
        };
        let long = self.long(&zones);
        if self.ms <= long && matches!(input, Input::Press { .. } | Input::Key(_)) {
            // The first tap shows all at once and does nothing else.
            self.ms = long + 1.0;
            return Ended::Held;
        }
        match input {
            Input::Press { id, x, y } => {
                self.over = None;
                self.turns = false;
                match under(x, y) {
                    Some(item) if self.held.is_none() => self.held = Some((id, item, true)),
                    Some(_) => {}
                    None => return Ended::Past,
                }
            }
            Input::Move { id, x, y } => match &mut self.held {
                Some((finger, item, on)) if *finger == id => *on = under(x, y) == Some(*item),
                _ => return Ended::Past,
            },
            Input::Release { id, x, y } => match self.held.take_if(|(finger, ..)| *finger == id) {
                Some((_, item, _)) if under(x, y) == Some(item) => return self.tap(shared, item),
                Some(_) => {}
                None => return Ended::Past,
            },
            Input::Cancel { id } => {
                if self.held.take_if(|(finger, ..)| *finger == id).is_none() {
                    return Ended::Past;
                }
            }
            Input::Hover { x, y } => {
                self.over = under(x, y);
                return Ended::Past;
            }
            Input::Key(Key::Next) => {
                let now = items.iter().position(|(item, _)| self.over == Some(*item));
                self.over = Some(items[now.map_or(0, |now| (now + 1) % items.len())].0);
            }
            Input::Key(Key::Accept) => {
                let first = if self.won() { Item::Next } else { Item::Again };
                return self.tap(shared, self.over.unwrap_or(first));
            }
            Input::Key(Key::Back) => return if self.won() { Ended::Go(Go::Map) } else { Ended::Pause },
            _ => return Ended::Past,
        }
        Ended::Held
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) -> Ended {
        shared.output.sounds.push(Sound::Tap);
        let hard = shared.save.playing.as_ref().is_some_and(Match::is_hard);
        let begun = match item {
            Item::Pause => return Ended::Pause,
            Item::Next => {
                let next = shared.levels.iter().skip_while(|level| level.id != self.level).nth(1);
                next.map(|level| level.id).is_some_and(|next| begin(shared, next, false, false))
            }
            Item::Again | Item::Easier => begin(shared, self.level, hard, item == Item::Easier),
        };
        if begun { Ended::Begun } else { Ended::Go(Go::Map) }
    }

    /// What has the focus, and who has won.
    pub fn said(&self, zones: &Zones) -> Vec<String> {
        let now = self.items(zones).iter().position(|(item, _)| self.over == Some(*item));
        vec![now.map_or(String::new(), |now| self.controls(zones).swap_remove(now).name), self.line()]
    }

    fn rest(&self) -> &'static str {
        ["is yours", "is yellow", "is green", "is blue"][self.winner as usize]
    }

    fn line(&self) -> String {
        format!("{} {}", self.name, self.rest())
    }

    pub fn controls(&self, zones: &Zones) -> Vec<Control> {
        let name = |item| match item {
            Item::Next => "Play",
            Item::Again => "Again",
            Item::Easier => "Again, ore +5",
            Item::Pause => "Pause",
        };
        let items = self.items(zones).into_iter();
        items.map(|(item, place)| Control { name: name(item).into(), place, on: true }).collect()
    }
}

fn pause_sign(zones: &Zones) -> &'static Sprite {
    sprite(if zones.big { Sheet::SignsBig } else { Sheet::Signs }, "pause")
}

/// Where the pause sign stands, as in a match.
fn pause(zones: &Zones) -> column::Place {
    let sign = pause_sign(zones);
    let y = if zones.upright { zones.top + 30 } else { 7 } + if zones.big { 0 } else { 1 };
    [zones.width - 10 - sign.width, y, sign.width, sign.height]
}

/// An end that was not played: its level, and the state it came to.
struct Shown {
    level: u32,
    state: &'static str,
    end: Option<(Ending, Stage)>,
}

impl Place for Shown {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if self.end.is_none() {
            let first = self.state.parse().expect("a scene has a state that can be read");
            let level = find(&shared.levels, self.level).expect("a scene names a level").clone();
            let level = Level { first, ..level };
            shared.save.playing = Some(Match::start(&level));
            let stage = Stage::new(&level.first);
            self.end = Ending::of(shared).map(|ending| (ending, stage));
        }
        if let Some((ending, _)) = &mut self.end {
            ending.input(shared, input);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let Some((ending, stage)) = &mut self.end else { return Frame::default() };
        let fresh = ending.step(seconds, shared, stage) || shared.stale;
        if fresh {
            picture.tones.fill(Tone::Glacier);
            stage.draw(picture);
            ending.draw(picture, &Zones::new(&shared.screen));
        }
        Frame { fresh, next: ending.next(shared, stage), go: None::<Go> }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        self.end.as_ref().map_or(Vec::new(), |(ending, _)| ending.controls(&zones))
    }
}

const WON: &str = "planet 3\nsides red\nwinner red\nland 2 3 5-9 15 34-43 66 68 73 87 88\n\
                   red 2 3 5-9 15 34-43 66 68 73 87 88\nbase 40\ndrill 37 9 87\n\
                   panels 6 38 34 36 66 73\nspires 5 88\nred rank3 15\nred rank2 42\nred rank1 8";
const LOST: &str = "planet 3\nsides red blue\nwinner blue\nland 2 3 5-9 15 34-43 66 68 73 87 88\n\
                    blue 6 8 15 34 35 37 38 40-42 68\nbase 34\nspires 5 88\nblue rank2 41";

pub(crate) const SCENES: &[Scene] = &[
    ("win", || Box::new(Shown { level: 1, state: WON, end: None })),
    ("win-last", || Box::new(Shown { level: rules::campaign().len() as u32, state: WON, end: None })),
    ("loss", || Box::new(Shown { level: 10, state: LOST, end: None })),
];

#[cfg(test)]
mod tests {
    use rules::campaign;

    use super::*;
    use crate::Screen;

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// A level that has just ended so.
    fn ended(level: usize, state: &str) -> (Shared, Ending) {
        let mut shared = Shared::new(None);
        shared.screen = PHONE;
        let level = Level { first: state.parse().unwrap(), ..campaign().swap_remove(level - 1) };
        shared.save.playing = Some(Match::start(&level));
        let ending = Ending::of(&mut shared).unwrap();
        (shared, ending)
    }

    fn press(ending: &mut Ending, shared: &mut Shared, item: Item) -> Ended {
        let items = ending.items(&Zones::new(&PHONE));
        let [x, y, width, _] = items.iter().find(|(known, _)| *known == item).unwrap().1;
        // Three screen pixels for each of the picture, whose first row lies above the screen.
        let (x, y) = (((x + width / 2) * 3) as f32, ((y + 12) * 3) as f32);
        assert_eq!(ending.input(shared, Input::Press { id: 1, x, y }), Ended::Held);
        ending.input(shared, Input::Release { id: 1, x, y })
    }

    #[test]
    fn a_win_is_saved_at_once_and_only_a_quicker_one_after_it() {
        let (mut shared, _) = ended(1, &format!("{WON}\nturn 7 red"));
        assert_eq!(shared.save.won[&1].turn, 7);
        assert!(shared.output.save.as_ref().unwrap().starts_with(&shared.save.to_string()));
        assert!(shared.save.playing.is_none());
        for (turn, kept) in [(9, 7), (4, 4)] {
            let first = format!("{WON}\nturn {turn} red").parse().unwrap();
            shared.save.playing = Some(Match::start(&Level { first, ..campaign().swap_remove(0) }));
            Ending::of(&mut shared).unwrap();
            assert_eq!(shared.save.won[&1].turn, kept);
        }
    }

    #[test]
    fn the_first_tap_skips_the_show_and_the_second_plays_the_next_level() {
        let (mut shared, mut ending) = ended(1, WON);
        assert_eq!(press(&mut ending, &mut shared, Item::Next), Ended::Past, "it only skips");
        assert!(ending.ms > ending.long(&Zones::new(&PHONE)));
        assert_eq!(press(&mut ending, &mut shared, Item::Next), Ended::Begun);
        assert_eq!(shared.save.playing.unwrap().level(), 2);

        let (mut shared, mut ending) = ended(campaign().len(), WON);
        ending.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!(ending.input(&mut shared, Input::Key(Key::Accept)), Ended::Go(Go::Map));
    }

    #[test]
    fn a_loss_begins_again_and_from_level_10_on_with_more_ore() {
        let ore = |shared: &Shared| {
            let state = shared.save.playing.as_ref().unwrap().state().clone();
            let own = |at: &TileId| state.tiles[*at].side == Some(PLAYER);
            state.stores.iter().filter(|(at, _)| own(at)).map(|(_, store)| store.ore).sum::<i32>()
        };
        let mut found = Vec::new();
        for item in [Item::Again, Item::Easier] {
            let (mut shared, mut ending) = ended(10, LOST);
            assert!(shared.save.won.is_empty());
            ending.ms = 10_000.0;
            assert_eq!(press(&mut ending, &mut shared, item), Ended::Begun);
            assert!(shared.save.playing.as_ref().unwrap().state().winner.is_none());
            found.push(ore(&shared));
        }
        assert_eq!(found[1], found[0] + 5);
        let (_, ending) = ended(9, LOST);
        assert!(ending.controls(&Zones::new(&PHONE)).iter().all(|control| control.name != "Again, ore +5"));
    }

    #[test]
    fn who_has_no_base_has_lost_though_two_rivals_go_on() {
        let state = "planet 3\nsides red yellow blue\nland 6 8 15 34 35 37 38 40-42 68\nred 68\nspires 68\n\
                     yellow 6 8\nblue 15 34 35\nbase 34 6\nturn 9 yellow";
        let (shared, ending) = ended(16, state);
        assert_eq!(ending.line(), format!("{} is blue", shared.levels[15].title));
    }

    #[test]
    fn the_planet_turns_once_and_all_is_still_with_less_motion() {
        let (mut shared, mut ending) = ended(1, WON);
        let mut stage = Stage::new(&ending.state);
        ending.step(0.0, &shared, &mut stage);
        assert_eq!(ending.lit, Some(0), "the base is lit first");
        for _ in 0..20 {
            ending.step(1.0, &shared, &mut stage);
        }
        assert!(!ending.turns && ending.turned == TURN);
        shared.still = true;
        let (_, mut ending) = ended(1, WON);
        let mut stage = Stage::new(&ending.state);
        assert!(ending.step(0.0, &shared, &mut stage));
        assert!(!ending.step(1.0, &shared, &mut stage) && ending.next(&shared, &stage).is_none());
    }
}
