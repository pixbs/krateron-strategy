//! Whole matches on the screen of a phone, played with nothing but presses.

use rivals::Mind;
use rules::{Logic, Random, Rival, TileId, apply, legal, sky};

use super::table::{PHONE, Table};
use super::*;
use crate::Screen;
use crate::controls::tests::Blind;
use crate::save::Save;

const LEVEL: usize = 12;
/// The good bot of `cargo x play`.
const GOOD: Rival = Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy };

impl Table {
    fn runs(&self) -> bool {
        self.shared.save.playing.is_some() && self.play.ending.is_none()
    }

    /// A finger goes from one pixel of the picture to another.
    fn drag(&mut self, from: [i32; 2], to: [i32; 2]) {
        let ((x, y), (right, down)) = (self.place(from), self.place(to));
        self.play.input(&mut self.shared, Input::Press { id: 1, x, y });
        for step in 1..=5 {
            let part = |from: f32, to: f32| from + (to - from) * step as f32 / 5.0;
            let (x, y) = (part(x, right), part(y, down));
            self.play.input(&mut self.shared, Input::Move { id: 1, x, y });
        }
        self.play.input(&mut self.shared, Input::Release { id: 1, x: right, y: down });
        self.wait();
    }

    /// Turns the planet until the tile can be tapped, then taps it.
    fn seek(&mut self, at: TileId) {
        let zones = Zones::new(&self.shared.screen);
        let [x, y] = [zones.width / 2, zones.height * 2 / 5];
        for _ in 0..20 {
            let stage = self.play.stage.as_ref().unwrap();
            // No key and no sign lies there.
            let tiles = controls::stops(self.game(), &self.play.hand).len();
            let mut keys: Vec<_> = self.play.controls(&self.shared).drain(tiles..).map(|c| c.place).collect();
            let hits = self.play.view(self.game()).hits(&zones);
            keys.extend(hits.into_iter().map(|(_, place)| place));
            keys.extend(self.play.lesson(self.game(), &zones));
            let free = |&[x, y]: &[i32; 2]| {
                let under = |[left, top, width, height]: &[i32; 4]| {
                    (left - 4..left + width + 4).contains(&x) && (top - 12..top + height + 4).contains(&y)
                };
                (4..zones.width - 4).contains(&x)
                    && (4..zones.height - 4).contains(&y)
                    && !keys.iter().any(under)
            };
            if let Some([x, y]) = self.find(at).filter(free) {
                return self.tap(x, y);
            }
            let [east, north] = stage.far(at).map(|way| way.clamp(-60.0, 60.0) as i32);
            self.drag([x, y], [x - east, y + north]);
        }
        panic!("tile {at} cannot be tapped");
    }

    /// Taps until something is done there: a tile that is too small comes nearer first.
    fn send(&mut self, at: TileId) {
        let before = self.game().state().clone();
        for _ in 0..4 {
            self.seek(at);
            if !self.runs() || *self.game().state() != before {
                return;
            }
        }
    }

    /// Taps until the thing is in hand.
    fn choose(&mut self, what: Chosen) {
        let (Chosen::Unit(at) | Chosen::Tile(at)) = what;
        for _ in 0..4 {
            if self.play.hand.chosen == Some(what) {
                return;
            }
            self.seek(at);
        }
        panic!("{what:?} is not in hand, but {:?}", self.play.hand.chosen);
    }

    /// Buys what stands on its own tile from then on.
    fn build(&mut self, name: &str, at: TileId) {
        // With a unit in hand a tap there would send it.
        if let Some(Chosen::Unit(unit)) = self.play.hand.chosen.filter(|chosen| *chosen != Chosen::Unit(at)) {
            self.seek(unit);
        }
        self.choose(Chosen::Tile(at));
        self.press(name);
    }

    /// The taps for a command, and what the rules say it does.
    fn give(&mut self, command: Command) {
        // Not as the player knows it: in fog a step shows more than the rules can tell from what he knew.
        let wanted = apply(self.game().truth(), command).expect("the bot gives legal commands").0;
        match command {
            Command::Move { from, to } => {
                self.choose(Chosen::Unit(from));
                self.send(to);
            }
            Command::Rank(at) => {
                self.choose(Chosen::Unit(at));
                self.press("Rank up");
            }
            Command::Unit(at) => {
                let base = self.game().answers().holding(at).and_then(|holding| holding.realm.base);
                let base = base.expect("only a realm with a base buys");
                self.choose(Chosen::Tile(base));
                self.send(at);
            }
            Command::Beyond { base, at } => {
                self.choose(Chosen::Tile(base));
                self.send(at);
            }
            Command::Panels(at) => self.build("Panels", at),
            Command::Drill(at) => self.build("Drill", at),
            Command::Tower(at) => self.build("Tower", at),
            Command::High(at) => self.build("High tower", at),
            // Their taps have tests of their own.
            Command::Learn(..) | Command::Again(_) | Command::Barter(_) => {
                self.play.act(&mut self.shared, Some(command));
                self.wait();
            }
            Command::End => return self.end(),
        }
        if self.runs() {
            assert!(*self.game().truth() == wanted, "{command:?} is done");
        }
    }
}

#[test]
fn level_12_is_lost_by_who_only_ends_turns() {
    let mut table = Table::new(LEVEL);
    table.shared.save.settings.rival = 3;
    while table.runs() {
        table.press("End turn");
        assert!(table.taps < 100, "a match has an end");
    }
    assert!(table.won(LEVEL as u32).is_none());
    assert!(table.game().winner().is_some_and(|side| side != PLAYER));
}

/// The title by itself, the ring, the first planet, its win, the map, the second one: with the names of the controls and with keys.
#[test]
fn the_first_start_leads_over_the_first_planet_to_the_map_and_the_second() {
    for keys in [false, true] {
        let mut blind = Blind::new(crate::Game::new(None), keys);
        assert!(blind.wins("First steps"));
        blind.press("Map");
        let said = blind.game.said();
        assert!(said.starts_with("The closed gate, open, gives Panels"), "{said}");
        for name in [
            "First steps, won, gives Rank 2",
            "The other leader, final, closed, gives Drill",
            "Coins, 1, Store",
        ] {
            assert!(blind.game.controls().iter().any(|control| control.name == name), "{name}");
        }
        blind.press("The closed gate");
        blind.press("Play");
        assert!(blind.find("End turn").is_some(), "the match stands there");
    }
}

/// Something that is ready does something it can, at random. `End` when nothing is.
fn follow(game: &Match, random: &mut Random) -> Command {
    let state = game.state();
    let ready = &game.answers().useful;
    let gains = |to: TileId| state.tiles[to].side != Some(PLAYER) || state.tiles[to].unit.is_some();
    let dark = |state: &State| {
        rules::forecast(state).events.iter().filter(|event| matches!(event, Event::Dark { .. })).count()
    };
    let mut commands = legal(state);
    commands.retain(|&command| match command {
        Command::Move { from, to } => ready.units.contains(&from) && gains(to),
        Command::Rank(at) => ready.units.contains(&at),
        Command::Learn(..) => true,
        Command::End | Command::Again(..) | Command::Barter(_) => false,
        _ => !ready.bases.is_empty() && dark(&apply(state, command).unwrap().0) <= dark(state),
    });
    if commands.is_empty() { Command::End } else { random.pick(&commands) }
}

/// Somebody who taps without looking, on a game that is left and comes back at any moment.
struct Wild {
    table: Table,
    random: Random,
    /// The last text that was handed out to be kept.
    kept: String,
}

impl Wild {
    fn new(level: usize) -> Self {
        let mut table = Table::new(level);
        let kept = table.shared.output.save.take().expect("a match is kept from its start");
        Self { table, random: Random(level as i32), kept }
    }

    fn below(&mut self, end: i32) -> i32 {
        self.random.pick(&(0..end).collect::<Vec<_>>())
    }

    /// One frame, as `Game` gives it. Seconds until the next one.
    fn frame(&mut self, seconds: f64) -> Option<f64> {
        let Table { shared, play, picture, .. } = &mut self.table;
        if shared.away {
            return None;
        }
        let frame = play.frame(shared, seconds, picture);
        if frame.go.is_some() {
            *play = if shared.save.playing.is_some() { Play::left() } else { Play::start(3, false) };
        }
        self.kept = shared.output.save.take().unwrap_or(std::mem::take(&mut self.kept));
        if frame.go.is_some() { Some(0.0) } else { frame.next }
    }

    fn input(&mut self, input: Input) {
        self.table.play.input(&mut self.table.shared, input);
    }

    /// Down at one pixel of the picture, up at another.
    fn finger(&mut self, from: [i32; 2], to: [i32; 2]) {
        let place = |[x, y]: [i32; 2]| (x as f32 * 3.0 + 1.0, y as f32 * 3.0);
        let ((x, y), (right, down)) = (place(from), place(to));
        self.input(Input::Press { id: 1, x, y });
        self.frame(0.05);
        self.input(Input::Move { id: 1, x: right, y: down });
        self.input(Input::Release { id: 1, x: right, y: down });
    }

    fn anywhere(&mut self) -> [i32; 2] {
        [self.below(260), self.below(563)]
    }

    fn away(&mut self, away: bool) {
        self.table.shared.away = away;
        self.input(Input::Away(away));
    }

    fn deed(&mut self) {
        let sight = |table: &Table| {
            let game = table.shared.save.playing.as_ref()?;
            Some(table.play.hand.stops(game).into_iter().filter_map(|at| table.find(at)).collect::<Vec<_>>())
        };
        let (one, other) = (self.anywhere(), self.anywhere());
        match self.below(12) {
            0 => self.finger(one, one),
            1 | 2 => self.finger(one, other),
            3 => {
                self.away(true);
                self.finger(one, one);
                self.away(false);
            }
            4 => self.input(Input::Key(Key::Undo)),
            5 => self.input(Input::Key(Key::End)),
            6 => {
                let key = self.random.pick(&[Key::Back, Key::Next, Key::Accept]);
                self.input(Input::Key(key));
            }
            // Something that can be done, or a key if there is one.
            _ => match (sight(&self.table).filter(|places| !places.is_empty()), self.below(5)) {
                (Some(places), 1..) => {
                    let place = self.random.pick(&places);
                    self.finger(place, place);
                }
                _ => {
                    let keys = self.table.play.controls(&self.table.shared);
                    let keys: Vec<_> = keys.iter().filter(|key| key.on).collect();
                    if !keys.is_empty() {
                        let [x, y, ..] = self.random.pick(&keys).place;
                        self.finger([x + 12, y + 12], [x + 12, y + 12]);
                    }
                }
            },
        }
    }

    /// All comes to rest, and what was kept leads to what is there.
    fn rest(&mut self) {
        // With motion the signs hop as long as the player waits.
        let still = std::mem::replace(&mut self.table.shared.still, true);
        let end = (0..400).find(|_| self.frame(0.25).is_none());
        assert!(end.is_some(), "something moves for ever");
        self.table.shared.still = still;
        let kept = Save::read(&self.kept, &self.table.shared.levels);
        let [kept, there] =
            [&kept, &self.table.shared.save].map(|save| save.playing.as_ref().map(Match::state));
        if there.is_some_and(|state| state.side != PLAYER && state.winner.is_none()) {
            assert!(self.table.play.pause.is_open(), "only the pause holds a rival");
        } else {
            assert!(kept == there, "the kept text knows the match");
        }
    }
}

#[test]
#[ignore = "the end of a milestone"]
fn nothing_stops_whoever_taps_without_looking() {
    for level in [1, 3, 10, 12] {
        let mut wild = Wild::new(level);
        for _ in 0..50 {
            for _ in 0..3 {
                wild.deed();
                let frames = wild.below(3);
                for _ in 0..frames {
                    wild.frame(0.1);
                }
            }
            wild.rest();
        }
    }
}

#[test]
fn one_tap_is_enough_for_a_unit_and_for_the_base() {
    // Here the ore of the start pays for both.
    let mut table = Table::new(17);
    // Near each tile is large enough for a finger.
    table.play.input(&mut table.shared, Input::Key(Key::Whole));
    table.wait();
    let base = table.game().answers().realms[0].realm.base.unwrap();
    let unit = table.game().answers().useful.units[0];
    table.seek(unit);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(unit)));
    table.seek(base);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(base)));
    assert!(table.game().state().tiles[unit].unit.is_some());
    // A unit that was just bought is in hand, and the next tap on the base is for the base.
    let free = table.play.hand.marks(table.game()).reach[0];
    table.give(Command::Unit(free));
    assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(free)));
    table.seek(base);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(base)));
}

/// Seconds without the match on the way through the campaign: pause, another app, a new start, a command taken back.
fn between(table: &mut Table, count: u32) {
    let before = table.game().state().clone();
    match count % 40 {
        9 => {
            table.press("Pause");
            assert!(table.control("End turn").is_none(), "the pause holds the match");
            table.press("Play");
        }
        19 => {
            table.play.input(&mut table.shared, Input::Away(true));
            table.play.input(&mut table.shared, Input::Away(false));
            table.wait();
        }
        29 => {
            let (kept, screen) = (table.shared.save.to_string(), table.shared.screen);
            assert_eq!(crate::title::start(&Shared::new(Some(&kept))), Go::Left);
            *table = Table::on(screen, Some(&kept), Play::left());
        }
        _ => {}
    }
    assert!(*table.game().state() == before, "nothing is lost in between");
}

/// Planets of the map one after the other on one screen: Tuff by who follows the lights, then by the good bot.
fn campaign(screen: Screen, levels: &[u32]) {
    campaign_from("rival 3", screen, levels);
}

/// The same with a save that has come farther.
fn campaign_from(saved: &str, screen: Screen, levels: &[u32]) {
    let mut table = Table::on(screen, Some(saved), Play::start(levels[0], false));
    let (mut count, mut random) = (0, Random(1));
    for (i, &level) in levels.iter().enumerate() {
        for lost in 0.. {
            assert!(lost < 6, "level {level} is lost again and again");
            assert_eq!(table.game().level(), level);
            let mut mind = Mind::new(table.game().state(), GOOD, 1 + lost);
            while table.runs() {
                let before = table.game().state().clone();
                // Two who hold each other back: another match.
                if before.turn == 60 {
                    break;
                }
                let command = match level {
                    ..=33 => follow(table.game(), &mut random),
                    _ => mind.choose(&before),
                };
                table.give(command);
                count += 1;
                if !table.runs() {
                    break;
                }
                if command == Command::End {
                    mind = Mind::new(table.game().state(), GOOD, 1 + lost);
                    continue;
                }
                if count % 40 == 5 {
                    // What is still in hand has Close in the place of Undo.
                    if table.play.hand.chosen.is_some() {
                        table.press("Close");
                    }
                    table.press("Undo");
                    assert!(*table.game().state() == before, "undo takes {command:?} back");
                    table.give(command);
                }
                between(&mut table, count);
            }
            if table.is_won(level) {
                break;
            }
            if table.runs() {
                table.start(level);
            } else {
                // Who has won speaks first.
                while table.control("Go on").is_some() {
                    table.press("Go on");
                }
                table.press("Easier, ore +5");
            }
        }
        if let Some(&next) = levels.get(i + 1) {
            table.start(next);
        }
    }
}

/// The campaign in parts that run side by side, on each kind of screen.
macro_rules! campaigns {
    ($($screen:ident: $size:expr;)*) => {$(
        mod $screen {
            use super::*;

            campaigns!(@ $size, tuff [31, 32, 33], obsidian [47, 34, 48, 49], galena [38, 39, 50],
                amber [51, 36, 37, 35], entrance [52], garden [42], terrace [43], view [45], granite [40, 44, 41]);

            /// Each galaxy behind these six.
            #[test]
            #[ignore = "the end of a milestone"]
            fn all_others() {
                std::thread::scope(|scope| {
                    for galaxy in &rules::galaxies()[6..] {
                        // So a fault says where it is.
                        let thread = std::thread::Builder::new().name(galaxy.id.clone());
                        thread.spawn_scoped(scope, || campaign($size, &galaxy.planets)).unwrap();
                    }
                });
            }

            /// The second galaxy of the open sky: all its planets are made from their numbers.
            #[test]
            #[ignore = "the end of a milestone"]
            fn open_sky() {
                std::thread::scope(|scope| {
                    for system in 0..sky::SYSTEMS {
                        let of = move |place: &sky::Place| place.system == system;
                        let levels: Vec<u32> = sky::Place::all(1).filter(of).map(sky::Place::id).collect();
                        let thread = std::thread::Builder::new().name(format!("system {system} of the sky"));
                        let play = move || campaign_from("rival 3\nsky 1", $size, &levels);
                        thread.spawn_scoped(scope, play).unwrap();
                    }
                });
            }
        }
    )*};
    (@ $size:expr, $($name:ident $levels:tt),*) => {$(
        #[test]
        #[ignore = "the end of a milestone"]
        fn $name() {
            campaign($size, &$levels);
        }
    )*};
}

campaigns! {
    phone: PHONE;
    tablet: Screen { width: 1640, height: 2360, density: 2.0, covered: [24.0, 0.0, 20.0, 0.0] };
    desktop: Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };
}
