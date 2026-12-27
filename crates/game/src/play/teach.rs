//! One new idea in each of the first eleven levels: its line, what calls first, help after wrong taps.

use kit::{Picture, Tone, text};
use rules::{Command, Cover, Level, Purchase, Skill, Store, TileId, campaign, neighbours};

use super::hand::Hand;
use super::hud::{Chosen, Zones};
use super::pause::HOLD;
use super::signs::Sign;
use super::{Begin, Play};
use crate::match_::{Match, PLAYER, find};
use crate::place::{Place, Shared};
use crate::scenes::Scene;

/// Seconds without a tap until the line comes back.
const QUIET: f64 = 8.0;
/// Wrong taps in a row until it does.
const WRONG: u32 = 2;
/// Signs hop so many times higher at most.
const HIGHEST: u32 = 3;
/// The ideas that begin with a pipe: until it is learnt nothing calls on the planet.
const PIPES: [&str; 6] = ["learn", "guard", "harvest", "deep", "crossing", "again"];
/// The width of the places 1 to 3.
const ROOM: i32 = 156;

/// What was tapped and had no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missed {
    Tile(TileId),
    Sky,
    Column(usize),
}

/// What the level teaches, and how the player gets on with it. The default teaches nothing.
#[derive(Default)]
pub(crate) struct Teach {
    idea: String,
    line: String,
    /// The way to the skills stands where the line would: there the line comes only as help.
    skills: bool,
    /// Nothing was done in this level yet.
    fresh: bool,
    /// The line is there, as long as its places are free.
    shown: bool,
    quiet: f64,
    wrong: u32,
    /// The last wrong tap, and how many there were in a row on the same thing.
    missed: Option<(Missed, u32)>,
}

impl Teach {
    /// For the match in `Shared::save`, which may have begun long ago.
    pub fn of(shared: &Shared) -> Self {
        let Some(game) = &shared.save.playing else { return Self::default() };
        let Some(level) = find(&shared.levels, game.level()) else {
            return Self::default();
        };
        let fresh = game.kept().is_empty();
        let skills = !game.state().skills.is_empty();
        Self {
            line: level.line.as_deref().unwrap_or(HOLD).to_owned(),
            fresh,
            shown: fresh && !skills,
            skills,
            idea: level.idea.clone().unwrap_or_default(),
            ..Self::default()
        }
    }

    /// Any tap or key. It puts the line away that covers the way to the skills.
    pub fn touched(&mut self) {
        self.quiet = 0.0;
        self.shown &= !(self.fresh && self.skills);
    }

    /// A command was carried out.
    pub fn right(&mut self) {
        (self.fresh, self.shown, self.quiet, self.wrong, self.missed) = (false, false, 0.0, 0, None);
    }

    pub fn wrong(&mut self, what: Missed) {
        self.wrong += 1;
        let before = self.missed.filter(|(last, _)| *last == what).map_or(0, |(_, count)| count);
        self.missed = Some((what, before + 1));
    }

    /// A tap on the planet that gave no command: it was wrong if it chose nothing that can act either.
    pub fn tapped(
        &mut self,
        game: &Match,
        tile: Option<TileId>,
        before: Option<Chosen>,
        now: Option<Chosen>,
    ) {
        let on =
            |chosen: Option<Chosen>, at| chosen.is_some_and(|(Chosen::Unit(on) | Chosen::Tile(on))| on == at);
        let done =
            |at: TileId| game.state().tiles[at].unit.is_some_and(|unit| unit.side == PLAYER && unit.acted);
        match (tile, now) {
            (None, _) if before.is_none() => self.wrong(Missed::Sky),
            (Some(at), None) if !on(before, at) => self.wrong(Missed::Tile(at)),
            (Some(at), Some(Chosen::Unit(_))) if done(at) => self.wrong(Missed::Tile(at)),
            _ => {}
        }
    }

    /// The line of a level that has just begun keeps its places.
    pub fn is_first(&self) -> bool {
        self.fresh && self.shown && !self.line.is_empty()
    }

    /// Goes on by some seconds. True if the line came.
    pub fn step(&mut self, game: &Match, seconds: f64) -> bool {
        if !own_turn(game) {
            self.quiet = 0.0;
            return false;
        }
        self.quiet += seconds;
        let before = self.shown;
        self.shown |= self.quiet >= QUIET || self.wrong >= WRONG;
        before != self.shown
    }

    /// Seconds until the line comes back.
    pub fn next(&self, game: &Match) -> Option<f64> {
        let waits = !self.shown && !self.line.is_empty() && own_turn(game);
        waits.then_some(QUIET - self.quiet)
    }

    /// How many times higher than else the signs hop.
    pub fn high(&self) -> i32 {
        self.missed.map_or(1, |(_, count)| count.min(HIGHEST)) as i32
    }

    /// Until something was done only that calls which the new idea needs.
    pub fn first(&self, game: &Match, signs: &mut Vec<Sign>) {
        let needs = if self.fresh { self.needs(game) } else { Vec::new() };
        if !needs.is_empty() || (self.fresh && PIPES.contains(&self.idea.as_str())) {
            signs.retain(|sign| !matches!(sign.name, "lamp" | "ore") || needs.contains(&sign.at));
        }
    }

    fn needs(&self, game: &Match) -> Vec<TileId> {
        let (state, answers) = (game.state(), game.answers());
        let useful = &answers.useful;
        let units =
            |fits: &dyn Fn(TileId) -> bool| useful.units.iter().copied().filter(|&at| fits(at)).collect();
        match self.idea.as_str() {
            "move" | "rival" | "cut" | "hold" => useful.units.clone(),
            "recruit" | "panels" => useful.bases.clone(),
            "rank-2" | "rank-3" => units(&|at| rules::apply(state, Command::Rank(at)).is_ok()),
            "spires" => {
                units(&|at| neighbours(state.n, at).iter().any(|&at| state.tiles[at].cover == Cover::Spires))
            }
            _ => Vec::new(),
        }
    }

    /// The line, one row for each sentence, in the places 1 to 3.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones) {
        if !self.shown {
            return;
        }
        let (first, second) = rows(&self.line);
        let height = text::line_height(false);
        let last = zones.height - zones.bottom - if zones.upright { 40 } else { 20 };
        for (row, y) in [(Some(first), if second.is_some() { last - height } else { last }), (second, last)] {
            let Some(row) = row else { continue };
            if zones.upright {
                text::centred(picture, row, (zones.width + 1) / 2, y, false, Tone::Night);
            } else {
                text::line(picture, row, 64, y, false, Tone::Night);
            }
        }
    }
}

fn rows(line: &str) -> (&str, Option<&str>) {
    match line.split_once(". ") {
        Some((first, second)) => (&line[..=first.len()], Some(second)),
        None => text::broken(line, ROOM, false),
    }
}

fn own_turn(game: &Match) -> bool {
    game.state().side == PLAYER && game.state().winner.is_none()
}

/// A level at a moment of its first turns.
fn scene(level: usize, change: fn(&mut Level), command: Option<Command>, hand: Hand) -> Box<dyn Place> {
    let mut level = campaign().swap_remove(level - 1);
    change(&mut level);
    let mut game = Match::start(&level);
    if let Some(command) = command {
        game.send(command).expect("a scene does what its level allows");
    }
    Box::new(Play::new(Begin::Scene(Box::new(game)), hand))
}

/// The player's base and bare tiles in a level, lowest first, so that no scene names a tile by number.
fn own(level: usize) -> (TileId, Vec<TileId>) {
    let tiles = &campaign()[level - 1].first.tiles;
    let mine = |cover| {
        let fits = |at: &TileId| {
            let tile = &tiles[*at];
            let free = tile.unit.is_none() || cover == Cover::Base;
            tile.side == Some(PLAYER) && tile.cover == cover && free
        };
        (0..tiles.len()).filter(fits).collect::<Vec<_>>()
    };
    (mine(Cover::Base)[0], mine(Cover::Empty))
}

pub(crate) const SCENES: &[Scene] = &[
    ("level-1", || Box::new(Play::start(1, false))),
    ("level-2", || {
        let hand =
            Hand { chosen: Some(Chosen::Tile(own(2).0)), buying: Some(Purchase::Unit), ..Hand::default() };
        scene(2, |_| {}, None, hand)
    }),
    ("behind", || {
        let behind = |level: &mut Level| {
            let (base, bare) = own(3);
            let tiles = &mut level.first.tiles;
            let unit = tiles.iter_mut().find_map(|tile| tile.unit.take());
            tiles[bare[0]].unit = unit;
            level.first.stores.insert(base, Store { ore: 5, energy: 5 });
        };
        scene(3, behind, None, Hand::default())
    }),
    ("level-5", || {
        let hand = Hand { chosen: Some(Chosen::Tile(own(5).0)), ..Hand::default() };
        scene(5, |_| {}, Some(Command::End), hand)
    }),
    ("level-18", || Box::new(Play::start(18, false))),
    ("level-22", || {
        let unit = (0..92).find(|&at| campaign()[21].first.tiles[at].unit.is_some()).expect("a unit crosses");
        let hand = Hand { chosen: Some(Chosen::Unit(unit)), ..Hand::default() };
        scene(22, |_| {}, Some(Command::Learn(own(22).0, Skill::Crossing)), hand)
    }),
    ("income", || {
        let running = |level: &mut Level| {
            let (base, bare) = own(6);
            level.first.tiles[bare[0]].cover = Cover::Panels;
            level.first.tiles[bare[1]].cover = Cover::Drill;
            level.first.stores.insert(base, Store { ore: 4, energy: 4 });
        };
        scene(6, running, Some(Command::Panels(own(6).1[2])), Hand::default())
    }),
    // The turns to hold stand there from the first moment, as in the levels after it.
    ("level-11", || Box::new(Play::start(11, false))),
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rules::legal;

    use super::*;
    use crate::play::hud::{Hud, Press};
    use crate::play::signs;
    use crate::{Game, Input, Screen};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// What each level adds: columns, numbers and signs. Nothing of it may be seen before.
    const NEW: [&[&str]; 10] = [
        &["Undo", "End turn", "Pause", "lamp", "ready"],
        &["Unit", "Ore", "ore"],
        &["target"],
        &["Rank up", "rank-1", "rank-2", "spent"],
        &["Panels", "Energy", "energy", "energy-out", "dark", "Unit lost", "rubble"],
        &["Drill", "ore-small"],
        &["cost"],
        &["rank-3"],
        &[],
        &["Land lost", "Base moved"],
    ];

    /// Everything a moment can show, whatever is in hand.
    fn seen(game: &Match, all: &mut BTreeSet<String>) {
        let zones = Zones::new(&PHONE);
        let tiles = 0..game.state().tiles.len();
        let chosen =
            tiles.flat_map(|at| [Chosen::Unit(at), Chosen::Tile(at)]).filter(|chosen| match *chosen {
                Chosen::Unit(at) => game.state().tiles[at].unit.is_some(),
                Chosen::Tile(at) => game.state().tiles[at].side == Some(PLAYER),
            });
        for chosen in chosen.map(Some).chain([None]) {
            let hand = Hand { chosen, ..Hand::default() };
            let view = hand.view(game);
            let name =
                |name: &str| name.split(|c: char| c.is_ascii_digit()).next().unwrap().trim().to_owned();
            all.extend(Hud::new().controls(&view, &zones).iter().map(|control| name(&control.name)));
            // A sign on a column is known by the name of its drawing.
            let tags = format!("{:?}", view.tags(&zones));
            let signs = tags.split("name: \"").skip(1).filter_map(|rest| rest.split('"').next());
            all.extend(signs.map(str::to_owned));
            // A column under the finger only changes what an own tile asks for.
            let tile = matches!(chosen, Some(Chosen::Tile(at)) if game.answers().holding(at).is_some());
            let allow = if tile { &game.state().allow[..] } else { &[] };
            for pointed in allow.iter().copied().map(Some).chain([None]) {
                all.extend(
                    signs::signs(game, &hand, pointed.map(Press::Buy))
                        .iter()
                        .map(|sign| sign.name.to_owned()),
                );
            }
        }
    }

    #[test]
    fn nothing_is_seen_before_its_level() {
        let mut known = BTreeSet::new();
        for (level, new) in campaign().iter().zip(NEW) {
            known.extend(new.iter().map(|&name| name.to_owned()));
            let mut all = BTreeSet::new();
            for game in 1..=4 {
                let mut dice = game;
                let mut game = Match::start(level);
                // Every fourth command ends the turn, the others are whatever is allowed.
                for step in 1..60 {
                    while game.rival().is_some() {}
                    if game.state().winner.is_some() {
                        break;
                    }
                    seen(&game, &mut all);
                    let commands = legal(game.state());
                    dice = (dice * 75 + 74) % 65537;
                    let any = commands[dice % commands.len()];
                    game.send(if step % 4 == 0 { Command::End } else { any }).unwrap();
                }
            }
            let early: Vec<_> = all.difference(&known).collect();
            assert!(early.is_empty(), "level {} shows {early:?}", level.id);
        }
    }

    #[test]
    fn no_level_shows_the_skill_of_a_later_one() {
        const NEW: [&[&str]; 6] = [
            &["Skills", "skills"],
            &["guard"],
            &["harvest"],
            &["deep"],
            &["crossing"],
            &["again", "Move again"],
        ];
        for (level, at) in campaign()[17..].iter().zip(1..) {
            let mut game = Match::start(level);
            let mut all = BTreeSet::new();
            seen(&game, &mut all);
            // Once more with every pipe learnt that the store pays for.
            let pipe =
                |game: &Match| legal(game.state()).into_iter().find(|c| matches!(c, Command::Learn(..)));
            while let Some(learn) = pipe(&game) {
                game.send(learn).unwrap();
            }
            seen(&game, &mut all);
            let early: Vec<_> =
                NEW[at..].iter().flat_map(|new| new.iter()).filter(|new| all.contains(**new)).collect();
            assert!(early.is_empty(), "level {} shows {early:?}", level.id);
        }
    }

    /// Taps in the middle of the head of a column.
    fn press(game: &mut Game, name: &str) {
        let controls = game.controls();
        let [x, y, ..] = controls.iter().find(|control| control.name == name).unwrap().place;
        let (x, y) = ((x + 26) as f32 * 3.0, (y + 12) as f32 * 3.0);
        game.input(Input::Press { id: 1, x, y });
        game.input(Input::Release { id: 1, x, y });
        game.frame(0.0);
        game.frame(0.0);
    }

    #[test]
    fn the_line_goes_with_the_first_command_and_comes_back_after_a_while() {
        let mut game = Game::scene("level-1").unwrap();
        game.input(Input::Still(true));
        game.input(Input::Screen(PHONE));
        game.frame(0.0);
        let written = |game: &Game| {
            let places = (450..560).flat_map(|y| (60..200).map(move |x| (x, y)));
            places.filter(|&(x, y)| game.picture().at(x, y) == Some(Tone::Night)).count() > 0
        };
        assert!(written(&game));
        press(&mut game, "End turn");
        assert!(!written(&game));
        game.frame(QUIET - 1.0);
        assert!(!written(&game));
        assert!(game.frame(1.0).fresh);
        assert!(written(&game));
        press(&mut game, "End turn");
        assert!(!written(&game));
    }

    fn taught(level: usize) -> (Match, Teach) {
        let mut shared = Shared::new(None);
        let start = || Match::start(&campaign()[level - 1]);
        shared.save.playing = Some(start());
        let teach = Teach::of(&shared);
        (start(), teach)
    }

    #[test]
    fn every_line_fits_between_undo_and_end() {
        for line in campaign().iter().filter_map(|level| level.line.as_deref()).chain([HOLD]) {
            let (first, second) = rows(line);
            assert!(
                text::width(first, false).max(second.map_or(0, |row| text::width(row, false))) <= ROOM,
                "{line}"
            );
        }
    }

    #[test]
    fn two_wrong_taps_bring_the_line_and_the_same_one_makes_signs_hop_higher() {
        let (game, mut teach) = taught(1);
        teach.right();
        let mut tap = |tile, before, now| {
            teach.tapped(&game, tile, before, now);
            teach.step(&game, 0.0);
            (teach.shown, teach.high())
        };
        let unit = Some(Chosen::Unit(1));
        assert_eq!(tap(Some(1), None, unit), (false, 1));
        assert_eq!(tap(None, unit, None), (false, 1));
        assert_eq!(tap(Some(4), unit, None), (false, 1));
        assert_eq!(tap(Some(4), None, None), (true, 2));
        assert_eq!(tap(None, None, None), (true, 1));
        teach.right();
        assert_eq!((teach.shown, teach.high()), (false, 1));
    }

    #[test]
    fn what_the_idea_needs_calls_first() {
        let calls = |level| {
            let (game, mut teach) = taught(level);
            let mut told = || {
                let mut signs = signs::signs(&game, &Hand::default(), None);
                teach.first(&game, &mut signs);
                teach.right();
                signs.iter().map(|sign| (sign.name, sign.at)).collect::<Vec<_>>()
            };
            (told(), told())
        };
        let at = |level: usize| {
            let tiles = &campaign()[level - 1].first.tiles;
            let unit = |at: &TileId| tiles[*at].unit.is_some_and(|unit| unit.side == PLAYER);
            ((0..tiles.len()).find(unit).unwrap(), own(level).0)
        };
        let (unit, base) = at(4);
        assert_eq!(calls(4), (vec![("lamp", unit)], vec![("lamp", unit), ("ore", base)]));
        let (unit, base) = at(6);
        // End counts the unit, so it calls too.
        assert_eq!(calls(6).0, [("lamp", unit), ("ore", base)]);
        let (unit, base) = at(7);
        assert_eq!(calls(7), (vec![("lamp", unit)], vec![("lamp", unit), ("ore", base)]));
    }

    #[test]
    fn end_says_win_as_soon_as_the_income_is_enough() {
        let (mut game, _) = taught(5);
        let mut won = Vec::new();
        for _ in 0..8 {
            won.push(game.answers().forecast.wins);
            let more = |command: &Command| match *command {
                Command::Move { to, .. } => game.state().tiles[to].side.is_none(),
                command => matches!(command, Command::Panels(_)),
            };
            let more = legal(game.state()).into_iter().find(more);
            game.send(more.filter(|_| !won[won.len() - 1]).unwrap_or(Command::End)).unwrap();
            if game.state().winner.is_some() {
                break;
            }
        }
        assert_eq!(game.state().winner, Some(PLAYER));
        assert_eq!(won.iter().filter(|wins| **wins).count(), 1);
    }
}
