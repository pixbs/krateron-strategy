//! Whole matches on the screen of a phone, played with nothing but presses.

use rivals::Mind;
use rules::{Logic, Random, Rival, TileId, apply, legal};

use super::tests::Table;
use super::*;
use crate::save::Save;
use crate::title::Title;

const LEVEL: usize = 12;
/// The good bot of `cargo x play`.
const GOOD: Rival = Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy };

/// The part of the picture no column and no pause sign lies in.
fn free([x, y]: [i32; 2]) -> bool {
    (8..252).contains(&x) && (72..470).contains(&y)
}

impl Table {
    fn runs(&self) -> bool {
        self.shared.save.playing.is_some() && self.play.ending.is_none()
    }

    /// A finger goes from one pixel of the picture to another.
    fn drag(&mut self, from: [i32; 2], to: [i32; 2]) {
        let place = |[x, y]: [i32; 2]| (x as f32 * 3.0 + 1.0, y as f32 * 3.0 + 1.0 - 1.0);
        let ((x, y), (right, down)) = (place(from), place(to));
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
        for count in 0..60 {
            let stage = self.play.stage.as_ref().unwrap();
            if let Some([x, y]) = stage.find(at).filter(|place| free(*place)) {
                return self.tap(x, y);
            }
            // Around the planet and to the north, later to the south.
            let around = if count % 2 == 0 { [220, 250] } else { [130, if count < 30 { 330 } else { 170 }] };
            let to = stage.at(at, 0.0).map_or(around, |[x, y]| {
                let far = |from: i32, to: i32| if from < to { 30 } else { -30 };
                [130 + far(x, 130), 250 + far(y, 250)]
            });
            self.drag([130, 250], to);
        }
        panic!("tile {at} cannot be tapped");
    }

    /// Taps until the thing is in hand: a tile that is too small comes nearer first.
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

    /// The taps for a command, and what the rules say it does.
    fn give(&mut self, command: Command) {
        let wanted = apply(self.game().state(), command).expect("the bot gives legal commands").0;
        let buy = |table: &mut Table, name: &str, at: TileId| {
            let game = table.game();
            let base = game.answers().holding(at).and_then(|holding| holding.realm.base);
            table.choose(Chosen::Tile(base.expect("only a realm with a base buys")));
            table.column(name);
            table.seek(at);
        };
        match command {
            Command::Move { from, to } => {
                self.choose(Chosen::Unit(from));
                self.seek(to);
            }
            Command::Rank(at) => {
                self.choose(Chosen::Unit(at));
                self.column("Rank up");
            }
            Command::Unit(at) => buy(self, "Unit", at),
            Command::Panels(at) => buy(self, "Panels", at),
            Command::Drill(at) => buy(self, "Drill", at),
            Command::Learn(..) | Command::Again(_) => unreachable!("no level has skills yet"),
            Command::End => return self.column("End turn"),
        }
        if self.runs() {
            assert!(*self.game().state() == wanted, "{command:?} is done");
        }
    }
}

#[test]
fn level_12_is_won_by_a_good_player() {
    let mut table = Table::new(LEVEL);
    table.shared.save.settings.rival = 3;
    while table.runs() {
        let mut mind = Mind::new(table.game().state(), GOOD, 1);
        loop {
            let command = mind.choose(table.game().state());
            table.give(command);
            if command == Command::End || !table.runs() {
                break;
            }
        }
        assert!(table.taps < 1000, "a match has an end");
    }
    assert!(table.won(LEVEL as u32).is_some());
}

#[test]
fn level_12_is_lost_by_who_only_ends_turns() {
    let mut table = Table::new(LEVEL);
    table.shared.save.settings.rival = 3;
    while table.runs() {
        table.column("End turn");
        assert!(table.taps < 100, "a match has an end");
    }
    assert!(table.won(LEVEL as u32).is_none());
    assert!(table.game().state().winner.is_some_and(|side| side != PLAYER));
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
        Command::End | Command::Learn(..) | Command::Again(..) => false,
        _ => !ready.bases.is_empty() && dark(&apply(state, command).unwrap().0) <= dark(state),
    });
    if commands.is_empty() { Command::End } else { random.pick(&commands) }
}

/// From the title to the end of level 11, on one screen after the other.
#[test]
fn the_first_eleven_levels_are_won_in_a_row() {
    let mut table = Table::new(1);
    table.shared.save.settings.rival = 3;
    let mut title = Title::new(&table.shared);
    title.input(&mut table.shared, Input::Press { id: 1, x: 400.0, y: 800.0 });
    let begun = title.frame(&mut table.shared, 0.25, &mut table.picture).go;
    assert_eq!(begun, Some(Go::Play(0)), "the first start leads into level 1");
    let mut random = Random(1);
    for level in 1..=11 {
        for lost in 0.. {
            assert!(lost < 3, "level {level} is lost again and again");
            assert_eq!(table.game().level(), level);
            while table.runs() {
                let command = follow(table.game(), &mut random);
                table.give(command);
            }
            if table.won(level).is_some() {
                break;
            }
            table.column("Again");
        }
        table.column("Play");
    }
    assert_eq!(table.game().level(), 12, "the next level begins");
    assert_eq!(table.shared.save.won.len(), 11);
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
            *play = if shared.save.playing.is_some() { Play::left() } else { Play::start(2) };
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
            let stage = table.play.stage.as_ref()?;
            Some(table.play.hand.stops(game).into_iter().filter_map(|at| stage.find(at)).collect::<Vec<_>>())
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
            // Something that can be done, or a column if there is one.
            _ => match (sight(&self.table).filter(|places| !places.is_empty()), self.below(5)) {
                (Some(places), 1..) => {
                    let place = self.random.pick(&places);
                    self.finger(place, place);
                }
                _ => {
                    let columns = self.table.play.controls(&self.table.shared);
                    let columns: Vec<_> = columns.iter().filter(|column| column.on).collect();
                    if !columns.is_empty() {
                        let [x, y, ..] = self.random.pick(&columns).place;
                        self.finger([x + 26, y + 12], [x + 26, y + 12]);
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
    let base = table.game().answers().realms[0].realm.base.unwrap();
    let unit = table.game().answers().useful.units[0];
    table.seek(unit);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(unit)));
    table.seek(base);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(base)));
    assert!(table.game().state().tiles[unit].unit.is_some());
    // A unit that was just bought is in hand. When it is done the next tap is for the base.
    table.give(Command::Unit(base));
    assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(base)));
    table.give(Command::Rank(base));
    table.seek(base);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(base)));
}
