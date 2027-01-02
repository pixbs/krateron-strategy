//! A match on a screen, played with nothing but presses, and the tests of a match that need it.

use rules::{Cover, Level, Logic, Rank, Rival, campaign, neighbours};

use super::rival::places;
use super::*;
use crate::Screen;

pub const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

/// A match on a screen, played with nothing but presses.
pub struct Table {
    pub shared: Shared,
    pub play: Play,
    pub picture: Picture,
    pub taps: u32,
    /// Every sound since the start, as a border gets it.
    heard: Vec<String>,
    claims: usize,
}

impl Table {
    pub fn new(level: usize) -> Self {
        Self::on(PHONE, None, Play::start(level as u32, false))
    }

    /// On any screen, with a text that was kept.
    pub fn on(screen: Screen, saved: Option<&str>, play: Play) -> Self {
        let mut shared = Shared::new(saved);
        (shared.calm, shared.still) = (true, true);
        shared.screen = screen;
        let picture = shared.screen.picture();
        let mut table = Self { shared, play, picture, taps: 0, heard: Vec::new(), claims: 0 };
        table.wait();
        table
    }

    /// Another level begins.
    pub fn start(&mut self, level: u32) {
        (self.play, self.claims) = (Play::start(level, false), 0);
        self.wait();
    }

    /// The level is won and kept, and the end stands on the screen.
    pub fn won(&self, level: u32) -> Option<&State> {
        self.play.ending.as_ref().and_then(|_| self.shared.save.won.get(&level))
    }

    /// The same for a planet of the open sky, of which no state is kept.
    pub fn is_won(&self, level: u32) -> bool {
        self.won(level).is_some() || self.play.ending.is_some() && self.shared.save.best.contains_key(&level)
    }

    /// A unit that still has something to do.
    fn unit(&self) -> Option<TileId> {
        self.shared.save.playing.as_ref()?.answers().useful.units.first().copied()
    }

    pub fn game(&self) -> &Match {
        self.shared.save.playing.as_ref().unwrap()
    }

    /// Until it is the player's turn and nothing moves. The ring is heard out.
    pub fn wait(&mut self) {
        for _ in 0..200 {
            if self.play.talk.speaks() {
                self.play.input(&mut self.shared, Input::Key(Key::Accept));
                self.shared.output.sounds.clear();
            }
            if self.frame().is_none() && !self.play.talk.speaks() {
                return;
            }
        }
        panic!("something moves for ever");
    }

    fn frame(&mut self) -> Option<f64> {
        let next = self.play.frame(&mut self.shared, 0.25, &mut self.picture).next;
        self.shared.output.settle(true);
        let heard = self.shared.output.sound_text();
        self.heard.extend(heard.lines().filter(|line| !line.starts_with("voice-")).map(String::from));
        next
    }

    /// Where a pixel of the picture lies on the screen.
    pub fn place(&self, [x, y]: [i32; 2]) -> (f32, f32) {
        Control { name: String::new(), place: [x, y, 1, 1], on: true }.finger(&self.shared.screen)
    }

    /// At a pixel of the picture.
    pub fn tap(&mut self, x: i32, y: i32) {
        let (x, y) = self.place([x, y]);
        self.play.input(&mut self.shared, Input::Press { id: 1, x, y });
        self.frame();
        let (before, heard) =
            (self.shared.save.playing.as_ref().map(Match::kept).map(<[_]>::len), self.heard.len());
        let first = self.shared.save.playing.as_ref().map(|game| game.truth().clone());
        self.play.input(&mut self.shared, Input::Release { id: 1, x, y });
        self.wait();
        self.taps += 1;
        // What was done since is heard, all of it and nothing twice.
        let cut = self.shared.save.playing.as_ref().is_some_and(|game| game.winner() != game.state().winner);
        if cut {
            // The turn in which the player's last base fell has no end, so it is not kept.
            self.claims = 0;
            return;
        }
        if let (Some(before), Some(first), Some(game)) = (before, first, &self.shared.save.playing)
            && let Some(done) = game.kept().get(before..).filter(|done| !done.is_empty())
        {
            assert_eq!(self.heard[heard..], sounds(first, done, &mut self.claims));
        }
    }

    pub fn tile(&mut self, at: TileId) {
        // Near, not every tile of a ring is in the picture.
        if self.find(at).is_none() {
            self.play.stage.as_mut().unwrap().turn_to(at);
            self.wait();
        }
        let [x, y] = self.find(at).expect("the tile is in sight");
        self.tap(x, y);
    }

    /// A pixel where a tap means this tile, as near to its middle as can be. None if it is hidden.
    pub fn find(&self, at: TileId) -> Option<[i32; 2]> {
        let Play { stage, hand, teach, .. } = &self.play;
        let stage = stage.as_ref()?;
        let means = |spot: &[i32; 2]| {
            means(self.game(), stage, hand, teach, Tap { spot: *spot, tile: Some(at) }) == Some(at)
        };
        stage.spots(at).into_iter().find(means)
    }

    pub fn control(&self, name: &str) -> Option<[i32; 4]> {
        let controls = self.play.controls(&self.shared);
        controls.into_iter().find(|control| control.name == name && control.on).map(|c| c.place)
    }

    pub fn press(&mut self, name: &str) {
        let place = self.control(name).unwrap_or_else(|| panic!("{name} can be pressed"));
        self.tap(place[0] + place[2] / 2, place[1] + (place[3] / 2).min(12));
    }

    /// Ends the match if it can be won, else the turn.
    pub fn end(&mut self) {
        self.press(if self.control("Win").is_some() { "Win" } else { "End turn" });
    }

    /// The unit goes where it takes something, else nearer to what is not red.
    fn go(&mut self, unit: TileId) {
        self.tile(unit);
        self.go_from(unit);
    }

    /// The same, with the unit in hand.
    fn go_from(&mut self, unit: TileId) {
        let state = self.game().state();
        let ways = self.game().answers().ways(unit).unwrap();
        let to = ways.fight.first().or_else(|| {
            let foreign = |at: &TileId| state.tiles[*at].side.is_some_and(|side| side != PLAYER);
            let far = |to: &&TileId| steps(state, **to, &foreign);
            ways.claim.iter().min_by_key(far)
        });
        if let Some(&to) = to {
            self.tile(to);
            if let Some(game) = &self.shared.save.playing {
                assert_eq!(game.state().tiles[to].side, Some(PLAYER), "the tap on {to} counts");
            }
        }
    }
}

/// How commands sound, told from the tiles before each of them. `claims`: those of the player's turn so far.
fn sounds(mut state: State, commands: &[Command], claims: &mut usize) -> Vec<String> {
    let (mut heard, mut rival) = (Vec::new(), 0);
    let mut announced = false;
    for (i, &command) in commands.iter().enumerate() {
        let side = state.side;
        let (mut next, mut events) = rules::apply(&state, command).unwrap();
        // The match went on, so the win was left.
        if next.winner.is_some() && i + 1 < commands.len() {
            (next, events) = rules::go_on(&state);
        }
        // In fog only what is in sight is heard.
        let mut events = fog::shown(&state, events);
        // What the level lets happen comes after all else, in the turn of the player.
        let midway = events.iter().position(|e| matches!(e, Event::Midway { .. }));
        let comes = midway.map_or(Vec::new(), |at| events.split_off(at));
        let any = |found: fn(&Event) -> bool| events.iter().any(found);
        let dark = any(|e| matches!(e, Event::Dark { .. }));
        let fallen = any(|e| matches!(e, Event::Fell { units, .. } if !units.is_empty()));
        let grown = any(|e| matches!(e, Event::Spread { .. }));
        let count = if side == PLAYER { &mut *claims } else { &mut rival };
        let (mut now, mut learnt) = (Vec::new(), false);
        let is_hidden = side != PLAYER && state.fog.is_some();
        match command {
            // What he learns is told only if the player has met him.
            Command::Learn(_, skill) if is_hidden => {
                learnt = fog::known(&next).learnt[side as usize].contains(&skill);
            }
            _ if is_hidden => {
                now = told(&events, count);
                learnt = !places(&events).is_empty();
            }
            Command::Move { to, .. } => {
                let tile = state.tiles[to];
                let foreign = tile.side != Some(side);
                match tile.cover {
                    Cover::Base if foreign => now.push("base-taken".into()),
                    Cover::Panels | Cover::Drill | Cover::Tower | Cover::High if foreign => {
                        now.push("take".into())
                    }
                    _ if tile.unit.is_some() || fallen => now.push("take".into()),
                    _ => {}
                }
                if foreign {
                    now.push(format!("claim-{}", *count % 5 + 1));
                    *count += 1;
                } else {
                    now.push("step".into());
                }
            }
            // One picture has two sounds at most, so the claim gives way to what was taken.
            Command::Beyond { at, .. } => {
                if fallen || state.tiles[at].cover == Cover::Panels {
                    now.extend(["take".into(), "build".into()]);
                } else {
                    now.extend(["build".into(), format!("claim-{}", *count % 5 + 1)]);
                }
                *count += 1;
            }
            Command::Rank(_) => now.push("rank".into()),
            Command::End if dark => now.push("dark".into()),
            Command::End if side == PLAYER && next.side != PLAYER => now.push("tap".into()),
            Command::End => {}
            Command::Again(_) | Command::Barter(_) if side == PLAYER => now.push("choose".into()),
            Command::Again(_) | Command::Barter(_) => {}
            // What a rival learns is only seen, on his edge.
            Command::Learn(..) if side != PLAYER => learnt = true,
            // The star falls, it hits, the skill turns white.
            Command::Learn(..) => now.extend(["claim-5", "build", "rank"].map(String::from)),
            _ => now.push("build".into()),
        }
        if side == PLAYER {
            heard.append(&mut now);
        } else {
            // Who does nothing that can be seen is not heard.
            if !announced && (!now.is_empty() || grown || learnt) {
                heard.push("rival half".into());
                announced = true;
            }
            heard.extend(now.iter().map(|name| format!("{name} half")));
        }
        if command == Command::End {
            *count = 0;
            announced = false;
            if next.side == PLAYER {
                heard.push("turn".into());
            }
        }
        if next.side == PLAYER {
            heard.append(&mut told(&comes, claims));
        }
        state = next;
    }
    if state.winner.is_some_and(|side| side != PLAYER) {
        heard.push("loss".into());
    }
    heard
}

/// How events sound that no command of the player tells: what happens midway, and what is seen of a rival in fog.
fn told(events: &[Event], claims: &mut usize) -> Vec<String> {
    let any = |found: fn(&Event) -> bool| events.iter().any(found);
    let taken = any(|e| match e {
        Event::Cleared { cover, .. } => {
            matches!(cover, Cover::Panels | Cover::Drill | Cover::Tower | Cover::High)
        }
        Event::Fell { units, .. } => !units.is_empty(),
        Event::Taken { .. } => true,
        _ => false,
    });
    let claimed = any(|e| matches!(e, Event::Claimed { .. }));
    let base = any(|e| matches!(e, Event::BaseTaken { .. }));
    let claim = format!("claim-{}", *claims % 5 + 1);
    *claims += usize::from(claimed);
    // One picture has two sounds at most.
    let all = [
        (base, "base-taken"),
        (taken && !base, "take"),
        (any(|e| matches!(e, Event::Dark { .. })), "dark"),
        (any(|e| matches!(e, Event::Ranked { .. })), "rank"),
        (any(|e| matches!(e, Event::Made { .. })), "build"),
        (claimed, claim.as_str()),
        (!claimed && any(|e| matches!(e, Event::Moved { .. })), "step"),
    ];
    all.iter().filter(|(due, _)| *due).map(|(_, name)| (*name).to_owned()).take(2).collect()
}

fn steps(state: &State, from: TileId, there: &dyn Fn(&TileId) -> bool) -> usize {
    let mut seen = vec![from];
    for next in 0.. {
        let Some(&at) = seen.get(next) else { break };
        if there(&at) {
            return next;
        }
        let more = neighbours(state.n, at).iter().filter(|at| state.tiles[**at].land);
        let more: Vec<TileId> = more.copied().filter(|at| !seen.contains(at)).collect();
        seen.extend(more);
    }
    usize::MAX
}

#[test]
fn level_1_is_won_with_twenty_taps() {
    let mut table = Table::new(1);
    while table.won(1).is_none() && table.taps < 40 {
        if let Some(unit) = table.unit() {
            table.go(unit);
        }
        if table.won(1).is_none() {
            table.end();
        }
    }
    assert!(table.won(1).is_some());
    assert!(table.taps <= 20, "{} taps", table.taps);
    table.start(2);
    table.press("End turn");
    let left = table.game().state().clone();
    table.play = Play::left();
    table.wait();
    assert_eq!((table.game().level(), table.game().state()), (2, &left));
    table.press("End turn");
    assert!(table.game().state().turn > left.turn);
}

/// The keys choose, the planet says where to, and End is the next step when nothing is left.
#[test]
fn the_first_planet_is_won_with_keys_and_a_finger() {
    let desktop = Screen { width: 1440, height: 900, density: 1.0, covered: [0.0; 4] };
    for screen in [PHONE, desktop] {
        let mut table = Table::on(screen, None, Play::start(31, false));
        let zones = Zones::new(&screen);
        while table.won(31).is_none() && table.taps < 300 {
            let hits = table.play.view(table.game()).hits(&zones);
            let win = hits.iter().find(|(press, _)| *press == Press::Win);
            let choose = win.or(hits.iter().find(|(press, _)| matches!(press, Press::Go(_))));
            let (press, [x, y, ..]) = *choose.or(hits.first()).expect("something can always be done");
            table.tap(x + 5, y + 5);
            let Press::Go(at) = press else { continue };
            assert!(matches!(table.play.hand.chosen, Some(Chosen::Unit(is) | Chosen::Tile(is)) if is == at));
            if table.play.hand.chosen == Some(Chosen::Unit(at)) {
                table.go_from(at);
            } else {
                let ring = table.play.hand.marks(table.game()).reach.first().copied();
                table.tile(ring.expect("a base that buys has a place for it"));
            }
        }
        assert!(table.won(31).is_some(), "{} taps", table.taps);
    }
}

/// Seconds from one tap to the next of who is in a hurry.
const SOON: f64 = 0.05;

#[test]
fn a_key_takes_no_finger_before_it_was_seen_and_keeps_its_place() {
    let mut table = Table::new(31);
    let turn = table.game().state().turn;
    let place = table.control("End turn").unwrap();
    let (x, y) = table.place([place[0] + 5, place[1] + 5]);
    let quick = |table: &mut Table| {
        table.play.input(&mut table.shared, Input::Press { id: 1, x, y });
        table.play.input(&mut table.shared, Input::Release { id: 1, x, y });
        table.play.frame(&mut table.shared, SOON, &mut table.picture);
    };
    // Who taps on when he has gone presses nothing.
    let say =
        crate::story::pages(&rules::planets()[0], "start", planet::build::world::Race::Basalt, Vec::new())
            .remove(0);
    let speech = super::talk::Speech { keys: Vec::new(), pages: vec![say], at: vec![None] };
    let zones = Zones::new(&PHONE);
    table.play.talk.begin(speech, table.play.stage.as_mut().unwrap(), &zones);
    table.frame();
    table.play.talk.stop();
    table.play.frame(&mut table.shared, SOON, &mut table.picture);
    quick(&mut table);
    assert_eq!(table.game().state().turn, turn);
    table.wait();
    quick(&mut table);
    table.wait();
    assert!(table.game().state().turn > turn);

    // The base stands where it stood when the unit before it is done.
    let row = |table: &Table| table.play.view(table.game()).hits(&zones);
    let base = table.game().answers().useful.bases[0];
    let stood = |table: &Table| row(table).iter().find(|(press, _)| *press == Press::Go(base)).unwrap().1;
    let before = stood(&table);
    let unit = table.unit().expect("a unit can move");
    table.go(unit);
    assert!(!row(&table).iter().any(|(press, _)| *press == Press::Go(unit)));
    assert_eq!(stood(&table), before);
}

/// Saves until it has bought once, then raises, moves and buys until the level is won. Gives how often it bought and raised.
fn win(table: &mut Table, level: usize) -> (u32, u32) {
    let (mut bought, mut raised) = (0, 0);
    while table.won(level as u32).is_none() && table.taps < 200 {
        let base = table.game().answers().realms[0].realm.base.unwrap();
        table.press_for(base, "Unit", &mut bought);
        while let Some(unit) = table.unit().filter(|_| bought > 0) {
            if table.game().state().tiles[unit].unit.unwrap().rank == Rank::One && raised == 0 {
                table.tile(unit);
                if table.control("Rank up").is_some() {
                    table.press("Rank up");
                    raised += 1;
                    continue;
                }
                table.tile(unit);
            }
            table.go(unit);
        }
        if table.won(level as u32).is_none() {
            table.end();
        }
    }
    let end = table.won(level as u32).expect("the level is won");
    let blue = |tile: &rules::Tile| tile.cover == Cover::Base && tile.side == Some(Side::Blue);
    assert!(!end.tiles.iter().any(blue));
    (bought, raised)
}

impl Table {
    /// First the base, then a tile with a ring, with the key between if only the base is free. The first time it is undone and done again.
    fn press_for(&mut self, base: TileId, name: &str, bought: &mut u32) {
        self.tile(base);
        if self.game().state().tiles[base].unit.is_some() {
            self.tile(base);
        }
        if self.control(name).is_none() {
            return self.tap(130, 76);
        }
        let alone = self.play.hand.marks(self.game()).reach.is_empty();
        if alone {
            self.press(name);
        }
        let ring = self.play.hand.marks(self.game()).reach[0];
        let before = self.game().state().clone();
        self.tile(ring);
        *bought += 1;
        // A unit bought onto the last tile of the rival wins.
        let Some(game) = &self.shared.save.playing else { return };
        assert!(game.state().tiles[ring].unit.is_some());
        self.tap(130, 76);
        assert_eq!(self.play.hand.chosen, None);
        if *bought == 1 {
            let after = self.game().state().clone();
            self.press("Undo");
            assert_eq!(*self.game().state(), before);
            self.tile(base);
            if alone {
                self.press(name);
            }
            self.tile(ring);
            assert_eq!(*self.game().state(), after);
            self.tap(130, 76);
        }
    }
}

#[test]
fn levels_3_and_4_are_won_with_taps() {
    let mut table = Table::new(3);
    let (bought, _) = win(&mut table, 3);
    assert!(bought > 0);
    // `Table::tap` has compared all but the last move.
    let count = |name: &str| table.heard.iter().filter(|heard| *heard == name).count();
    assert_eq!((count("win"), table.heard.last().unwrap().as_str()), (1, "win"));
    assert!(["base-taken", "build", "choose", "turn"].iter().all(|name| count(name) > 0));
    let (_, raised) = win(&mut Table::new(4), 4);
    assert!(raised > 0);
}

#[test]
fn a_move_is_seen_and_the_next_tap_does_not_wait_for_it() {
    let mut table = Table::new(3);
    table.shared.still = false;
    let sees = |table: &mut Table| {
        (0..20)
            .take_while(|_| {
                table.play.frame(&mut table.shared, 0.1, &mut table.picture);
                table.play.moving.is_some()
            })
            .count()
    };
    let input = |table: &mut Table, [x, y]: [i32; 2]| {
        let (id, x, y) = (1, x as f32 * 3.0 + 1.0, y as f32 * 3.0);
        table.play.input(&mut table.shared, Input::Press { id, x, y });
        table.play.input(&mut table.shared, Input::Release { id, x, y });
    };
    let unit = table.unit().unwrap();
    let to = table.game().answers().ways(unit).unwrap().claim[0];
    for at in [unit, to] {
        let place = table.play.stage.as_ref().unwrap().at(at, 0.0).unwrap();
        input(&mut table, place);
    }
    assert!(table.game().state().tiles[to].unit.is_some());
    assert!((3..=10).contains(&sees(&mut table)));
    let [x, y, ..] = table.control("Undo").unwrap();
    input(&mut table, [x + 26, y + 12]);
    assert!(table.game().state().tiles[unit].unit.is_some());
    let place = table.play.stage.as_ref().unwrap().at(unit, 0.0).unwrap();
    input(&mut table, place);
    assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(unit)));
    assert!(table.play.moving.is_none());
}

#[test]
fn close_lets_go_and_takes_nothing_back() {
    let mut table = Table::new(3);
    let unit = table.unit().unwrap();
    let to = table.game().answers().ways(unit).unwrap().claim[0];
    table.tile(unit);
    table.tile(to);
    let moved = table.game().state().clone();
    let base = moved.tiles.iter().position(|tile| tile.cover == Cover::Base && tile.side == Some(PLAYER));
    let foe = moved.tiles.iter().position(|tile| tile.unit.is_some_and(|unit| unit.side != PLAYER));
    for at in [base, foe].into_iter().flatten() {
        table.tile(at);
        assert!(table.play.hand.chosen.is_some() && table.control("Undo").is_none());
        let [x, y, ..] = table.control("Close").unwrap();
        let (x, y) = table.place([x + 26, y + 12]);
        for _ in 0..2 {
            table.play.input(&mut table.shared, Input::Press { id: 1, x, y });
            table.frame();
            table.play.input(&mut table.shared, Input::Release { id: 1, x, y });
            table.frame();
        }
        assert_eq!((table.play.hand.chosen, table.game().state()), (None, &moved));
    }
    table.tile(to);
    assert!(table.play.hand.chosen.is_some());
    table.play.input(&mut table.shared, Input::Key(Key::Undo));
    assert_eq!((table.play.hand.chosen, table.game().state()), (None, &moved));
    table.play.input(&mut table.shared, Input::Key(Key::Undo));
    assert!(table.game().state().tiles[unit].unit.is_some());
}

#[test]
fn a_tower_is_built_undone_lost_and_raised_with_a_finger() {
    let red = "allow unit rank2 rank3 panels drill tower high\nred 6 39-42\n\
               blue 63 65 66 73 88\nblue rank3 63\nstore 35 9 20";
    let first = hand::land(&format!("{red}\nstore 40 9 7"));
    let blue = Rival { side: Side::Blue, hostility: 100, logic: Logic::Greedy };
    let level = Level { first, rivals: vec![blue], ..campaign().swap_remove(10) };
    let open = || Table::on(PHONE, None, Play::scene(Match::start(&level)));
    let mut table = open();
    let cover = |table: &Table| table.game().state().tiles[39].cover;
    let build = |table: &mut Table, name: &str| {
        table.tile(39);
        table.press(name);
    };
    build(&mut table, "Tower");
    assert_eq!(cover(&table), Cover::Tower);
    table.press("Undo");
    assert_eq!(cover(&table), Cover::Empty);
    build(&mut table, "Tower");
    table.press("End turn");
    let tile = table.game().state().tiles[39];
    assert_eq!((tile.cover, tile.side), (Cover::Empty, Some(Side::Blue)));
    assert!(table.heard.iter().any(|name| name == "take half"));
    // A high one keeps rank 3 out.
    let mut table = open();
    build(&mut table, "Tower");
    build(&mut table, "High tower");
    assert_eq!(cover(&table), Cover::High);
    table.press("End turn");
    let tile = table.game().state().tiles[39];
    assert_eq!((tile.cover, tile.side), (Cover::High, Some(PLAYER)));
}

#[test]
fn a_tap_on_the_body_or_the_sign_of_a_ready_unit_chooses_it() {
    let level = campaign().swap_remove(2);
    let unit = level.first.tiles.iter().find_map(|tile| tile.unit.filter(|_| tile.side == Some(PLAYER)));
    let bases = (0..level.first.tiles.len()).filter(|at| level.first.tiles[*at].cover == Cover::Base);
    let mut hidden = 0;
    for base in bases {
        let land = |at: &TileId| level.first.tiles[*at].land && level.first.tiles[*at].cover != Cover::Base;
        for at in neighbours(level.first.n, base).iter().copied().filter(land) {
            let mut first = level.first.clone();
            first.tiles.iter_mut().for_each(|tile| tile.unit = None);
            (first.tiles[at].unit, first.tiles[at].side) = (unit, Some(PLAYER));
            let mut table =
                Table::on(PHONE, None, Play::scene(Match::start(&Level { first, ..level.clone() })));
            table.play.stage.as_mut().unwrap().turn_to(base);
            table.wait();
            let stage = table.play.stage.as_ref().unwrap();
            let ([x, top], [_, foot]) = (stage.top(at).unwrap(), stage.at(at, 0.).unwrap());
            let mut spots = vec![[x, top - 6]];
            spots.extend((top..foot).map(|y| [x, y]).filter(|spot| stage.body(*spot) == Some(at)));
            let roof = stage.top(base).unwrap();
            for [x, y] in spots {
                let ground = table.play.stage.as_mut().unwrap();
                ground.input(Input::Press { id: 1, x: x as f32, y: y as f32 });
                let other = ground.input(Input::Release { id: 1, x: x as f32, y: y as f32 }) != Some(at);
                hidden += u32::from(other);
                // No double tap: each one counts.
                let apart =
                    |table: &mut Table| _ = table.play.stage.as_mut().unwrap().input(Input::Cancel { id: 1 });
                apart(&mut table);
                table.tap(x, y);
                apart(&mut table);
                assert_eq!(table.play.hand.chosen, Some(Chosen::Unit(at)), "{at} beside {base}: {x} {y}");
                table.play.hand = Hand::default();
            }
            if table.game().state().tiles[base].side == Some(PLAYER) {
                table.tap(roof[0], roof[1] + 6);
                assert_eq!(table.play.hand.chosen, Some(Chosen::Tile(base)), "{base} beside {at}");
            }
        }
    }
    assert!(hidden > 0, "some ground behind belongs to another tile");
}

#[test]
fn a_pressed_tower_hatches_what_it_will_guard() {
    let first = hand::land("allow tower\nred 6 39-42\nblue 63\nstore 40 9 7");
    let level = Level { first, ..campaign().swap_remove(10) };
    let mut table = Table::on(PHONE, None, Play::scene(Match::start(&level)));
    table.tile(39);
    let [x, y, wide, _] = table.control("Tower").unwrap();
    let (x, y) = table.place([x + wide / 2, y + 12]);
    table.play.input(&mut table.shared, Input::Press { id: 1, x, y });
    table.wait();
    let (what, pressed) = table.play.ghost.take().expect("the tower stands on its tile");
    let (game, hand) = (table.shared.save.playing.as_ref().unwrap(), &table.play.hand);
    let with = hand.ghost(game, what).unwrap();
    let room = Room::of(&Zones::new(&table.shared.screen));
    let stage = table.play.stage.as_mut().unwrap();
    let bare = ghost(stage, game.state(), &with, &hand.marks(game), room, true);
    assert!(pressed.tones != bare.tones);
}
