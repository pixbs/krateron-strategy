//! What a planet tells and teaches: who speaks when and of what, the last word as help, what calls first.

use std::collections::BTreeSet;

use rules::{
    Command, Cover, DRILL_EATS, Event, FREE, Goal, Level, MIDWAY, Purchase, Side, Skill, State, Store,
    TileId, campaign, neighbours, planets, seat, sky,
};

use super::hand::Hand;
use super::hud::{Chosen, Press};
use super::lesson::hungry;
use super::line::Words;
use super::midway;
use super::signs::Sign;
use super::talk::Speech;
use super::{Begin, Play, keep, line, rival, skills};
use crate::match_::{Match, PLAYER, find, played};
use crate::place::{News, Place, Shared};
use crate::scenes::Scene;
use crate::story::{self, Page};
use crate::words;

/// Seconds without a tap until the last word of the guide stands in the line.
const QUIET: f64 = 8.0;
/// Wrong taps in a row until it does.
const WRONG: u32 = 2;
/// Not more ore than this is little: it buys one or two things.
const LITTLE: i32 = 5;
/// Signs hop so many times higher at most.
const HIGHEST: u32 = 3;
/// In `Save::heard`: the planet was turned by hand. The first `claim` ends with how that is done.
const DRAGGED: &str = "did-drag";
/// The ideas that begin with a pipe: until it is learnt nothing calls on the planet.
const PIPES: [&str; 5] = ["learn", "harvest", "deep", "crossing", "again"];

/// What was tapped and had no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missed {
    Tile(TileId),
    Sky,
    Key(Press),
}

/// When somebody speaks: `docs/play.md`, "Who speaks". `win` and `loss` belong to the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment {
    Begin,
    Start,
    Holds,
    Count,
    Base,
    Falls,
    Dark,
    Warn,
    Energy,
    Hold,
    Claim,
    Ore,
    Skill,
    Rival,
    Founds,
    Poor,
    /// By its place in `MIDWAY`.
    Midway(usize),
}

impl Moment {
    /// The most urgent first. The start stands before them all: nothing has happened yet.
    const ALL: [Moment; 19] = [
        Moment::Begin,
        Moment::Start,
        Moment::Midway(0),
        Moment::Midway(1),
        Moment::Midway(2),
        Moment::Holds,
        Moment::Count,
        Moment::Base,
        Moment::Falls,
        Moment::Dark,
        Moment::Warn,
        Moment::Energy,
        Moment::Hold,
        Moment::Claim,
        Moment::Founds,
        Moment::Poor,
        Moment::Ore,
        Moment::Skill,
        Moment::Rival,
    ];

    /// As a planet writes it behind `say`.
    fn word(self) -> &'static str {
        match self {
            Moment::Begin => "begin",
            Moment::Start => "start",
            Moment::Holds => "holds",
            Moment::Falls => "falls",
            Moment::Base => "base",
            Moment::Dark => "dark",
            Moment::Count => "count",
            Moment::Warn => "warn",
            Moment::Energy => "energy",
            Moment::Hold => "hold",
            Moment::Claim => "claim",
            Moment::Ore => "ore",
            Moment::Skill => "skill",
            Moment::Rival => "rival",
            Moment::Founds => "founds",
            Moment::Poor => "poor",
            Moment::Midway(which) => MIDWAY[which],
        }
    }

    /// Nobody wins a planet without it, so who has won the one that tells it knows.
    fn is_sure(self) -> bool {
        matches!(self, Moment::Begin | Moment::Start | Moment::Claim | Moment::Ore | Moment::Rival)
    }

    /// Only the planet itself tells it: elsewhere the words of another one mean nothing.
    fn is_here(self) -> bool {
        matches!(self, Moment::Begin | Moment::Holds | Moment::Falls | Moment::Rival | Moment::Midway(_))
    }

    /// The word for it in `Save::heard`. `first`: the first planet that has words for this moment.
    fn key(self, level: u32, first: Option<&Level>) -> String {
        let word = self.word();
        match self {
            Moment::Begin => {
                let galaxy = sky::galaxies().iter().find(|galaxy| galaxy.planets.contains(&level));
                format!("{word}-{}", galaxy.map_or("", |galaxy| &galaxy.id))
            }
            Moment::Start | Moment::Holds | Moment::Falls => format!("{word}{level}"),
            Moment::Midway(_) => format!("{word}-{level}"),
            // The first one teaches it, on all others it belongs to their story.
            Moment::Claim if first.is_some_and(|first| first.id != level) => format!("{word}{level}"),
            _ => word.to_owned(),
        }
    }

    /// Where it is seen now, None if this is not the moment. All of it comes from the match, so one that was left
    /// has it again. `first`: how the planet began.
    fn seen(self, game: &Match, first: &State) -> Option<TileId> {
        let (state, answers) = (game.state(), game.answers());
        match self {
            Moment::Begin | Moment::Start => {
                let unit = answers.useful.units.first().copied();
                unit.or_else(|| Some(skills::payer(game)?.0)).filter(|_| game.kept().is_empty())
            }
            Moment::Base => game.lost().bases.last().map(|(_, to)| *to),
            Moment::Falls => game.fell(),
            Moment::Dark => game.lost().dark.first().copied(),
            Moment::Holds | Moment::Count => front(state, rival::counts(state)?.0),
            Moment::Warn => taken(game, strongest(state).filter(|side| is_near(state, *side))?),
            Moment::Energy => hungry(game),
            // Half of the rounds are over.
            Moment::Hold if let Goal::Hold(rounds) = state.goal => {
                seat(state, PLAYER).filter(|_| state.turn > 0 && 2 * state.turn >= rounds)
            }
            Moment::Hold => {
                let holds = |state: &State| state.streak[PLAYER as usize] > 0;
                let first = !holds(state) && holds(&answers.forecast.state) && !answers.forecast.wins;
                state.stores.keys().copied().find(|at| first && state.tiles[*at].side == Some(PLAYER))
            }
            Moment::Claim => went(game).filter(|to| first.tiles[*to].side != Some(PLAYER)),
            Moment::Ore => answers.useful.bases.first().copied(),
            Moment::Skill => {
                let (base, ore) = skills::payer(game)?;
                let price = skills::price(game, skills::cheapest(game)?);
                (ore >= price).then_some(base)
            }
            Moment::Rival => front(state, strongest(state).filter(|_| game.tally().turns > 0)?),
            Moment::Founds => game.lost().founded,
            Moment::Poor => poor(game),
            // It may have no place of its own. Then the planet stays as it is.
            Moment::Midway(which) => {
                let nth = midway::told(state, which)?;
                midway::place(state, nth).or_else(|| state.stores.keys().next().copied())
            }
        }
    }
}

/// Where the player's last command brought a unit.
/// The tile of a rival that a unit takes now.
fn taken(game: &Match, side: Side) -> Option<TileId> {
    let (state, answers) = (game.state(), game.answers());
    let ways = answers.useful.units.iter().filter_map(|at| answers.ways(*at));
    let mut to = ways.flat_map(|ways| ways.fight.iter().chain(&ways.claim));
    to.find(|to| state.tiles[**to].side == Some(side)).copied()
}

/// The tile of a rival with this on it that is nearest to another tile.
fn nearest(state: &State, from: TileId, what: Cover) -> Option<TileId> {
    let is_it = |at: &TileId| {
        let tile = &state.tiles[*at];
        tile.cover == what && tile.side.is_some_and(|side| side != PLAYER)
    };
    let mut near = vec![from];
    let mut i = 0;
    while let Some(&at) = near.get(i) {
        if is_it(&at) {
            return Some(at);
        }
        near.extend(
            neighbours(state.n, at).iter().filter(|at| !near.contains(at)).copied().collect::<Vec<_>>(),
        );
        i += 1;
    }
    None
}

fn went(game: &Match) -> Option<TileId> {
    match game.kept().last() {
        Some(Command::Move { to, .. } | Command::Beyond { at: to, .. }) => Some(*to),
        _ => None,
    }
}

fn land(state: &State, side: Side) -> usize {
    state.tiles.iter().filter(|tile| tile.side == Some(side)).count()
}

/// The rival with the most land.
fn strongest(state: &State) -> Option<Side> {
    state.sides.iter().copied().filter(|side| *side != PLAYER).max_by_key(|side| land(state, *side))
}

/// He lacks two tiles or less, and no turns to hold them: then `Count` comes too late.
fn is_near(state: &State, side: Side) -> bool {
    let Goal::Land { percent, turns: 1 } = state.goal else { return false };
    let all = state.tiles.iter().filter(|tile| tile.land).count();
    land(state, side) + 2 >= (percent as usize * all).div_ceil(100)
}

/// The base with energy for four turns of a drill and more to come, but little ore, where a drill can be built or
/// learnt. A store begins with 5 energy at most: so much takes two turns or more.
fn poor(game: &Match) -> Option<TileId> {
    let state = game.state();
    let more = game.answers().forecast.events.iter().any(
        |event| matches!(event, Event::Income { side: PLAYER, change, .. } if change.energy >= DRILL_EATS),
    );
    let (base, ore) = skills::payer(game)?;
    let energy = state.stores.get(&base)?.energy;
    let drill = game.answers().holding(base)?.prices.iter().any(|(what, _)| *what == Purchase::Drill);
    let can = drill || skills::found(game).contains(&Skill::Drill);
    (more && can && ore <= LITTLE && energy >= 4 * DRILL_EATS && !matches!(state.goal, Goal::Energy(_)))
        .then_some(base)
}

/// His tile with the most of the player's land around it.
fn front(state: &State, side: Side) -> Option<TileId> {
    let his = (0..state.tiles.len()).filter(|at| state.tiles[*at].side == Some(side));
    his.max_by_key(|at| {
        neighbours(state.n, *at).iter().filter(|at| state.tiles[**at].side == Some(PLAYER)).count()
    })
}

/// When he spoke last. He rests until a command was given, or until the next turn.
#[derive(Clone, Copy)]
enum Spoke {
    Start,
    Turn(u32),
    /// Of what happened midway in this turn. That a rival wins soon is still said.
    Midway(u32),
}

/// What the level teaches, and how the player gets on with it. The default teaches nothing.
#[derive(Default)]
pub(crate) struct Teach {
    idea: String,
    /// For a scene and the test menu: said at the start or midway in place of what the level says.
    pub tale: Vec<Page>,
    /// Somebody speaks here: on the planets of the map.
    speaks: bool,
    spoke: Option<Spoke>,
    /// The last word of the guide in this match.
    line: String,
    /// It is how the planet is turned.
    drags: bool,
    /// Nothing was done in this level yet.
    fresh: bool,
    /// The line is there, as long as nothing else is written in its place.
    shown: bool,
    quiet: f64,
    wrong: u32,
    /// The last wrong tap, and how many there were in a row on the same thing.
    missed: Option<(Missed, u32)>,
    /// The win was offered, and the player has done something else.
    passed: bool,
}

impl Speech {
    /// Whether the player reads in it how the planet is turned.
    pub fn tells_how(&self) -> bool {
        self.keys.iter().any(|key| key == Moment::Claim.word())
    }
}

impl Teach {
    /// For the match in `Shared::save`, which may have begun long ago.
    pub fn of(shared: &Shared) -> Self {
        let Some(game) = &shared.save.playing else { return Self::default() };
        let Some(level) = find(&shared.levels, game.level()) else {
            return Self::default();
        };
        Self {
            fresh: game.kept().is_empty(),
            speaks: level.hard.is_some(),
            idea: level.idea.clone().unwrap_or_default(),
            ..Self::default()
        }
    }

    /// Whether lessons come here: where somebody speaks, and in free play of one person.
    pub fn has_lessons(shared: &Shared) -> bool {
        let level = shared.save.playing.as_ref().filter(|game| !game.is_shared()).map(Match::level);
        level.is_some_and(|id| {
            id >= FREE || find(&shared.levels, id).is_some_and(|level| level.hard.is_some())
        })
    }

    pub fn is_fresh(&self) -> bool {
        self.fresh
    }

    /// What there is to say now.
    pub fn speech(&self, shared: &Shared) -> Option<Speech> {
        let game = shared.save.playing.as_ref().filter(|game| self.speaks && own_turn(game))?;
        if shared.news == Some(News::First) && game.level() == planets()[0].id && !game.can_undo() {
            let (won, all) = News::count(&shared.save);
            return Some(Speech { keys: Vec::new(), pages: vec![Page::news(won, all)], at: vec![None] });
        }
        // What happens midway is said at once.
        let rests = |moment: Moment| {
            let counts = matches!(moment, Moment::Holds | Moment::Count);
            !matches!(moment, Moment::Midway(_))
                && self.spoke.is_some_and(|spoke| match spoke {
                    Spoke::Start => game.kept().is_empty(),
                    Spoke::Turn(turn) => turn == game.state().turn,
                    Spoke::Midway(turn) => turn == game.state().turn && !counts,
                })
        };
        if !self.tale.is_empty() && !rests(Moment::Start) && game.kept().is_empty() {
            let at = vec![None; self.tale.len()];
            return Some(Speech { keys: Vec::new(), pages: self.tale.clone(), at });
        }
        let level = find(&shared.levels, game.level())?;
        let here = played(level, game.is_hard());
        let tell = |moment: Moment| {
            if rests(moment) {
                return None;
            }
            // Who was here before hears something else, but who asked for every talk or for all anew hears the first one.
            let has = |word: &str| here.says.iter().any(|say| say.moment == word);
            let anew = shared.save.unheard.is_some()
                && !shared.save.heard.contains(&Moment::Start.key(level.id, None));
            let greets = shared.save.has_won(level) && shared.save.retold().is_none() && !anew;
            let instead = match moment {
                Moment::Start if game.is_hard() => Some("hardstart").filter(|word| has(word)),
                Moment::Start if greets => Some("again").filter(|word| has(word)),
                _ => None,
            };
            let word = instead.unwrap_or(moment.word());
            let tells = |level: &&Level| level.says.iter().any(|say| say.moment == word);
            let first = planets().iter().find(tells);
            // To hold out is another thing than to hold land.
            let is_here =
                moment.is_here() || moment == Moment::Hold && matches!(here.first.goal, Goal::Hold(_));
            let from = Some(here).filter(tells).or_else(|| first.filter(|_| !is_here))?;
            let key = match instead {
                Some(word) => format!("{word}{}", level.id),
                None => moment.key(if moment == Moment::Start { level.id } else { from.id }, first),
            };
            // A galaxy begins again only where one enters it.
            let own = from.id == here.id && (moment != Moment::Begin || level.after.is_empty());
            let known = match shared.save.retold().filter(|_| own) {
                Some(told) => told.contains(&key),
                None => {
                    shared.save.heard.contains(&key)
                        || instead.is_none()
                            && moment.is_sure()
                            && shared.save.unheard.is_none()
                            && shared.save.has_played(from)
                }
            };
            // The turns that are left are counted each time.
            if known && moment != Moment::Count {
                return None;
            }
            let at = moment.seen(game, &here.first)?;
            let mut given = Vec::new();
            if let Some((side, left)) = rival::counts(game.state()).filter(|_| moment == Moment::Count) {
                given = vec![("who", line::side(game.state(), side).into()), ("turns", left.into())];
            }
            let left = || line::left(game).or_else(|| line::rounds(game));
            if let Some(left) = left().filter(|_| moment == Moment::Hold) {
                given = vec![("turns", left.into())];
            }
            let mut pages = story::pages(from, word, game.scenery().looks[PLAYER as usize].buildings, given);
            if matches!(moment, Moment::Midway(_)) && !self.tale.is_empty() {
                pages.clone_from(&self.tale);
            }
            if key == Moment::Claim.word() && shared.save.heard.contains(DRAGGED) {
                pages.truncate(1);
            }
            let helps = pages.iter().rposition(|say| say.who.is_guide());
            // After an own move the planet stays, but for the tile that was just claimed.
            let turns = !game.can_undo() || moment == Moment::Claim;
            let midway = |which| midway::place(game.state(), midway::told(game.state(), which)?);
            let looks = |(page, say): (usize, &Page)| match say.about {
                Some(what) => nearest(game.state(), at, what),
                None if let Moment::Midway(which) = moment => midway(which).filter(|_| page == 0),
                None => (turns && helps == Some(page)).then_some(at),
            };
            let at = pages.iter().enumerate().map(looks).collect();
            Some(Speech { keys: vec![key], pages, at })
        };
        // The story first, in one breath with what has to be known.
        let both = |story: Moment, then: Moment| match (tell(story), tell(then)) {
            (Some(mut speech), Some(then)) => {
                speech.keys.extend(then.keys);
                speech.pages.extend(then.pages);
                speech.at.extend(then.at);
                Some(speech)
            }
            (story, then) => story.or(then),
        };
        Moment::ALL.iter().find_map(|&moment| match moment {
            Moment::Begin => both(moment, Moment::Start),
            Moment::Holds => both(moment, Moment::Count),
            // Who has not met him yet hears of him and of the goal first.
            Moment::Warn => {
                let near = strongest(game.state()).is_some_and(|side| is_near(game.state(), side));
                tell(Moment::Rival).filter(|_| near).or_else(|| tell(moment))
            }
            _ => tell(moment),
        })
    }

    /// It was said, and the last word of the guide is the help from now on.
    pub fn heard(&mut self, shared: &mut Shared, speech: Speech) {
        let Some(game) = &shared.save.playing else { return };
        let turn = Spoke::Turn(game.state().turn);
        let midway = speech.keys.first().is_some_and(|key| key.starts_with(MIDWAY[0]));
        self.spoke = Some(match turn {
            _ if game.kept().is_empty() => Spoke::Start,
            _ if midway => Spoke::Midway(game.state().turn),
            _ => turn,
        });
        self.drags = speech.tells_how() && !shared.save.heard.contains(DRAGGED);
        // What holds only now is no help later: the turns that are left, and how full the store is.
        let passes = [Moment::Hold, Moment::Poor].map(Moment::word);
        let lasts = |say: &Page| say.who.is_guide() && !passes.contains(&say.moment.as_str());
        if let Some(say) = speech.pages.into_iter().rfind(lasts) {
            self.line = say.words;
        }
        shared.save.said = Some((words::spoken().into(), speech.keys.clone()));
        if let Some(told) = &mut shared.save.told {
            told.extend(speech.keys.iter().cloned());
        }
        shared.save.heard.extend(speech.keys);
        keep(shared);
    }

    /// The help was said in another language, and so was the last talk: `again`, it comes once more.
    pub fn reword(&mut self, again: bool) {
        self.line.clear();
        if again {
            self.spoke = None;
        }
    }

    /// The player turns the planet by hand: nobody has to tell him how.
    pub fn dragged(&mut self, heard: &mut BTreeSet<String>) {
        if !heard.contains(DRAGGED) {
            heard.insert(DRAGGED.into());
        }
        if std::mem::take(&mut self.drags) {
            self.line.clear();
        }
    }

    /// Any tap or key.
    pub fn touched(&mut self) {
        (self.quiet, self.shown) = (0.0, false);
    }

    /// A command was carried out. What was done by oneself nobody has to be told.
    pub fn right(
        &mut self,
        heard: &mut BTreeSet<String>,
        told: &mut Option<BTreeSet<String>>,
        command: Command,
    ) {
        let done = match command {
            Command::Learn(..) => Some(Moment::Skill),
            Command::Unit(_) | Command::Beyond { .. } => Some(Moment::Ore),
            _ => None,
        };
        for list in [heard].into_iter().chain(told) {
            list.extend(done.map(|moment| moment.word().to_owned()));
        }
        (self.fresh, self.shown, self.quiet, self.wrong, self.missed) = (false, false, 0.0, 0, None);
    }

    /// The player has done something. `offered`: the win was there to take.
    pub fn goes_on(&mut self, offered: bool) {
        self.passed |= offered;
    }

    /// That the match can be won now, until the first thing the player does after it.
    pub fn offer(&self, game: &Match) -> Option<Words> {
        let new = !self.passed && game.tally().met.is_none();
        (new && game.answers().forecast.wins).then(line::offer)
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
        let waits = self.quiet < QUIET && !self.line.is_empty() && own_turn(game);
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

    /// The line, if it is wanted now. `holds`: something is in hand, and that is told first for a while.
    pub fn says(&self, holds: bool) -> Option<&str> {
        let wanted = self.shown && (!holds || self.quiet >= QUIET);
        Some(self.line.as_str()).filter(|line| wanted && !line.is_empty())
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

/// A planet of one of the five races in its own style, before anybody speaks.
fn home(level: u32) -> Box<dyn Place> {
    let mut level = planets().iter().find(|planet| planet.id == level).expect("a planet of the game").clone();
    level.says.clear();
    Box::new(Play::scene(Match::start(&level)))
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
    ("home-shell", || home(43)),
    ("home-saucer", || home(38)),
    ("home-keep", || home(47)),
    ("home-fortress", || home(40)),
    ("home-tether", || home(35)),
];

#[cfg(test)]
mod tests {
    use kit::Picture;
    use planet::build::world::Race;
    use rules::{Figure, legal, read_levels};

    use super::*;
    use crate::play::hud::{Hud, Zones};
    use crate::play::{begin, signs};
    use crate::save::Save;
    use crate::{Input, Key, Screen};

    const PHONE: Screen = Screen { width: 780, height: 1688, density: 2.0, covered: [47.0, 0.0, 34.0, 0.0] };

    /// What each level adds: keys, numbers and signs. Nothing of it may be seen before.
    const NEW: [&[&str]; 10] = [
        &["Close", "Undo", "End turn", "Win", "Pause", "lamp"],
        &["Unit", "Ore", "ore"],
        &["target"],
        &["Rank up", "rank-1", "rank-2", "need-2"],
        &["Panels", "Energy", "energy", "energy-out", "dark", "rubble"],
        &["Drill"],
        &["cost"],
        &["rank-3", "need-3"],
        &[],
        &[],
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
            all.extend(Hud::default().controls(&view, &zones).iter().map(|control| name(&control.name)));
            // A key under the finger only changes what an own tile asks for.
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
        const NEW: [&[&str]; 6] =
            [&["Skills", "skills"], &[], &["harvest"], &["deep"], &["crossing"], &["again", "Move again"]];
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

    /// A match on a phone, played by the names of its controls.
    struct Seat {
        play: Play,
        shared: Shared,
        picture: Picture,
        /// What he said, and in which turn.
        told: Vec<(u32, String)>,
    }

    impl Seat {
        fn new(play: Play, saved: Option<&str>, level: Option<Level>) -> Self {
            let mut shared = Shared { screen: PHONE, ..Shared::new(saved) };
            shared.levels.extend(level);
            // Things move only in a first match: to draw that takes long.
            shared.still = saved.is_some();
            shared.calm = shared.still;
            let picture = PHONE.picture();
            let mut new = Self { play, shared, picture, told: Vec::new() };
            new.rest();
            new
        }

        fn game(&self) -> &Match {
            self.shared.save.playing.as_ref().unwrap()
        }

        /// What is said now.
        fn words(&self) -> Option<String> {
            Some(self.play.talk.said()?.strip_prefix("Ring: ")?.into())
        }

        fn pass(&mut self, seconds: f64) {
            for _ in 0..(seconds * 20.0).round() as u32 {
                self.play.frame(&mut self.shared, 0.05, &mut self.picture);
                let lines = self.play.line.said();
                assert!(!self.play.talk.speaks() || lines.is_empty(), "two that speak: {lines:?}");
                assert!(
                    !self.play.talk.speaks() || self.play.moving.is_none(),
                    "he speaks while a unit walks"
                );
                if let Some(words) =
                    self.words().filter(|words| Some(words) != self.told.last().map(|(_, last)| last))
                {
                    self.told.push((self.game().state().turn, words));
                }
            }
        }

        /// Until it is the player's turn, and all that moves had its time.
        fn rest(&mut self) {
            self.pass(1.5);
            while !own_turn(self.game()) && self.game().winner().is_none() {
                self.pass(0.5);
            }
            self.pass(1.5);
        }

        fn press(&mut self, name: &str) {
            let controls = self.play.controls(&self.shared);
            let at = controls.iter().position(|control| control.name == name);
            let at = at.unwrap_or_else(|| panic!("no {name}"));
            Place::press(&mut self.play, &mut self.shared, at);
            self.rest();
        }

        fn go_on(&mut self) {
            while self.words().is_some() {
                self.press("Go on");
            }
        }

        /// A unit takes free land, or else some of the rival's.
        fn claim(&mut self) {
            let (state, answers) = (self.game().state(), self.game().answers());
            let units = answers.useful.units.iter().map(|&unit| (unit, &answers.ways(unit).unwrap().claim));
            let ways = units.flat_map(|(unit, claim)| claim.iter().map(move |&to| (unit, to)));
            let (unit, to) = ways.min_by_key(|(_, to)| state.tiles[*to].side.is_some()).unwrap();
            for at in [unit, to] {
                self.play.choose(&mut self.shared, at);
            }
            self.rest();
        }
    }

    /// What Stolpen says at a moment.
    fn words(moment: &str) -> Vec<String> {
        story::pages(&planets()[0], moment, Race::Basalt, Vec::new())
            .into_iter()
            .map(|say| say.words)
            .collect()
    }

    #[test]
    fn the_ring_tells_stolpen_while_it_is_played() {
        // It takes all the land here to win, or the match may end before he is through.
        let mut stolpen = planets()[0].clone();
        stolpen.first.goal = Goal::Land { percent: 100, turns: 1 };
        let mut seat = Seat::new(Play::start(31, false), None, Some(stolpen));
        for page in words("start") {
            assert_eq!(seat.words().as_ref(), Some(&page));
            let names = seat.play.controls(&seat.shared).into_iter().map(|control| control.name);
            assert!(
                names.into_iter().all(|name| ["Go on", "Skip", "Pause"].contains(&&*name)),
                "only he and the pause can be pressed"
            );
            // A tap while the letters come only shows them all.
            while seat.words().as_ref() == Some(&page) {
                seat.press("Go on");
            }
        }
        assert_eq!(seat.words(), None);
        assert!(seat.play.controls(&seat.shared).iter().any(|control| control.name == "End turn"));
        seat.claim();
        assert_eq!(seat.words(), words("claim").first().cloned());
        for _ in 0..2 {
            seat.go_on();
            seat.press("End turn");
        }
        let turns = [("start", 0), ("claim", 0), ("ore", 1), ("rival", 2)];
        let told = turns.iter().flat_map(|(at, turn)| words(at).into_iter().map(|page| (*turn, page)));
        assert_eq!(seat.told, told.collect::<Vec<_>>());
    }

    /// A place where something happens on the way, twice without the player.
    const PLACE: &str = "level 900\nplanet 2\nland 0-15\nspread 0\nallow unit\nred 0-1 3\nblue 10-11\nbase 0 10\n\
        spires 4\nred rank2 3\nrival blue still hostility 0\ngoal land 100 turns 9\n\
        when tile 5 taken clear 4\nwhen tile 5 taken ore red 5\nwhen round 2 blue rank1 9\n\
        wave 2 blue rank2 12\nwhen round 3 colours sand\n\
        say start\nsay again\nsay hardstart\nsay midway\nsay midway2\nsay midway3\n\
        say visit\nhard stock red 9 9\n";

    fn said(moment: &str) -> Option<String> {
        Some(format!("planet.900.{moment}.1.ring"))
    }

    #[test]
    fn what_happens_midway_is_seen_then_told_and_undone_with_its_turn() {
        let level = read_levels(PLACE).unwrap().remove(0);
        let mut seat = Seat::new(Play::start(900, false), None, Some(level.clone()));
        assert_eq!(seat.words(), said("start"));
        seat.go_on();
        let view = |seat: &Seat| seat.play.stage.as_ref().unwrap().heads();
        let before = (view(&seat), seat.game().state().clone());
        let take = |seat: &mut Seat| [3, 5].into_iter().for_each(|at| seat.play.choose(&mut seat.shared, at));
        take(&mut seat);
        seat.pass(0.3);
        assert!(seat.play.comes.is_some() && seat.words().is_none(), "first the unit walks");
        seat.rest();
        assert_eq!((seat.words(), seat.play.talk.is_about(4)), (said("midway"), true));
        seat.go_on();
        assert_eq!((view(&seat), seat.game().state().tiles[4].cover), (before.0, Cover::Empty));
        seat.press("Undo");
        assert_eq!(*seat.game().state(), before.1);
        take(&mut seat);
        seat.rest();
        assert_eq!(seat.words(), None, "it was heard");

        seat.press("End turn");
        assert_eq!((seat.words(), seat.play.talk.is_about(9)), (said("midway2"), true));
        let units = [9, 12].map(|at| seat.game().state().tiles[at].unit.map(|unit| unit.rank));
        assert_eq!(units, [Some(rules::Rank::One), Some(rules::Rank::Two)]);
        seat.go_on();
        seat.press("End turn");
        assert_eq!(seat.words(), said("midway3"));
        let colours = |game: &Match| game.scenery().home.colours;
        assert_eq!(colours(seat.game()), planet::Colours::Sand);
        // A save holds only the commands, and they bring the same again.
        let save = Save::read(&seat.shared.save.to_string(), &[level]);
        let again = save.playing.unwrap();
        assert!(again.state() == seat.game().state() && colours(&again) == planet::Colours::Sand);
    }

    #[test]
    fn who_comes_back_hears_something_else() {
        let level = || Some(read_levels(PLACE).unwrap().remove(0));
        for (save, hard, moment) in
            [("best 900 90\n", false, "again"), ("best 900 90\n", true, "hardstart"), ("", false, "start")]
        {
            let seat = Seat::new(Play::start(900, hard), Some(save), level());
            assert_eq!(seat.words(), said(moment));
        }
        let known = Seat::new(Play::start(900, true), Some("best 900 90\nheard hardstart900 ore\n"), level());
        assert_eq!(known.words(), None);
        let visit = story::visit(&level().unwrap(), Race::Basalt);
        assert_eq!(visit, said("visit"));
    }

    #[test]
    fn who_has_dragged_never_reads_how_and_a_talk_leaves_the_planet_where_it_was() {
        let save = format!("heard start31 {DRAGGED}\n");
        let mut seat = Seat::new(Play::start(31, false), Some(&save), None);
        seat.pass(1.0);
        let view = |seat: &Seat| seat.play.stage.as_ref().unwrap().heads();
        let before = view(&seat);
        seat.claim();
        assert_eq!(seat.words(), words("claim").first().cloned());
        seat.press("Go on");
        assert_eq!((seat.words(), view(&seat)), (None, before));
        // Dragged after it was said: gone from the help too.
        let mut teach = Teach { line: "Drag".into(), drags: true, shown: true, ..Teach::default() };
        teach.dragged(&mut BTreeSet::new());
        assert_eq!(teach.says(false), None);
    }

    #[test]
    fn who_drags_while_he_says_how_turns_the_planet() {
        let mut seat = Seat::new(Play::start(31, false), None, None);
        seat.go_on();
        let view = |seat: &Seat| seat.play.stage.as_ref().unwrap().heads();
        seat.claim();
        // The first tap only ends the writing.
        (0..2).for_each(|_| seat.press("Go on"));
        assert_eq!(seat.words(), words("claim").get(1).cloned());
        let (before, y) = (view(&seat), 700.0);
        seat.play.input(&mut seat.shared, Input::Press { id: 1, x: 500.0, y });
        for x in [495.0, 470.0, 400.0, 300.0] {
            seat.play.input(&mut seat.shared, Input::Move { id: 1, x, y });
        }
        seat.play.input(&mut seat.shared, Input::Release { id: 1, x: 300.0, y });
        seat.pass(1.0);
        assert!(seat.words().is_none() && view(&seat) != before);
        assert!(seat.shared.save.heard.contains(DRAGGED));
    }

    const HEARD: &str = "heard start31 claim ore rival warn energy dark base skill founds poor\n";

    #[test]
    fn who_has_heard_it_all_sees_nothing_of_him() {
        for saved in [HEARD, "best 31 100\nheard again31 warn energy dark base skill founds poor\n"] {
            let mut seat = Seat::new(Play::start(31, false), Some(saved), None);
            seat.pass(QUIET);
            seat.claim();
            while seat.game().winner().is_none() {
                seat.press("End turn");
            }
            assert_eq!(seat.told, []);
        }
    }

    #[test]
    fn a_tap_on_what_he_speaks_of_ends_his_words_and_chooses_it() {
        let mut seat = Seat::new(Play::start(31, false), Some("rules 6\nheard did-land"), None);
        while seat.words() != words("start").pop() {
            seat.press("Go on");
            seat.rest();
        }
        let unit = seat.game().answers().useful.units[0];
        let [x, y] = seat.play.stage.as_ref().unwrap().top(unit).unwrap().map(|at| (at * 3 + 4) as f32);
        for input in [Input::Press { id: 1, x, y }, Input::Release { id: 1, x, y }] {
            seat.play.input(&mut seat.shared, input);
        }
        assert_eq!(seat.play.hand.chosen, Some(Chosen::Unit(unit)));
        seat.rest();
        assert_eq!(seat.words(), None);
    }

    #[test]
    fn a_match_that_was_left_has_him_again() {
        let mut seat = Seat::new(Play::start(31, false), Some(""), None);
        seat.press("Go on");
        let first = |saved: &str| Seat::new(Play::left(), Some(saved), None).words();
        assert_eq!(first(&seat.shared.save.to_string()), Some(words("start").remove(0)));
        seat.go_on();
        assert!(!words("start").contains(&first(&seat.shared.save.to_string()).unwrap_or_default()));
        seat.claim();
        assert_eq!(first(&seat.shared.save.to_string()), words("claim").first().cloned());
        // Begun anew while he speaks: that land is not there any more.
        seat.play.input(&mut seat.shared, Input::Key(Key::Back));
        seat.pass(0.5);
        seat.press("Again");
        assert_eq!(seat.game().kept().len(), 0);
        assert_ne!(seat.words(), words("claim").first().cloned());
    }

    #[test]
    fn his_last_word_helps_after_a_while_and_after_two_wrong_taps() {
        let mut seat = Seat::new(Play::start(31, false), Some("rules 6\nheard did-land"), None);
        while seat.words().is_some() {
            // Enter and Space do it too.
            let key = if seat.told.len() == 1 { Key::Accept } else { Key::End };
            seat.play.input(&mut seat.shared, Input::Key(key));
            seat.rest();
        }
        assert_eq!(seat.game().kept().len(), 0);
        let last = words("start").pop().unwrap();
        let helps = |seat: &Seat| seat.play.line.said().iter().any(|said| said.ends_with(&last));
        assert!(!helps(&seat));
        seat.pass(QUIET);
        assert!(helps(&seat));
        seat.play.input(&mut seat.shared, Input::Key(Key::Right));
        seat.pass(0.5);
        assert!(!helps(&seat));
        for _ in 0..WRONG {
            assert!(!helps(&seat));
            seat.play.input(&mut seat.shared, Input::Key(Key::Right));
            seat.play.hand(&mut seat.shared, None);
            seat.pass(0.1);
        }
        assert!(helps(&seat));
    }

    #[test]
    fn the_most_urgent_comes_first() {
        let first = |scene: &str, heard: &str| {
            let mut shared = Shared { screen: PHONE, still: true, ..Shared::new(Some(heard)) };
            let mut place = crate::scenes::open(scene).unwrap();
            place.frame(&mut shared, 0.0, &mut PHONE.picture());
            place.said(&shared).into_iter().find_map(|line| Some(line.strip_prefix("Ring: ")?.to_owned()))
        };
        let begins = |scene, heard, words: &str| {
            let told = first(scene, heard);
            assert!(told.as_ref().is_some_and(|told| told.starts_with(words)), "{scene}, {heard}: {told:?}");
        };
        begins("talk", "", &words("start")[0]);
        begins("talk-dark", "", "That light is gone.");
        begins("talk-base", "", "Blue wins next turn.");
        begins("talk-founds", "", "Nobody built that base.");
        begins("talk-poor", "", "You have energy to spare,");
        assert_ne!(first("talk-poor", "heard poor\n"), first("talk-poor", ""), "once in a save");
    }

    #[test]
    fn a_lesson_and_the_beginning_of_a_galaxy_are_told_once_in_a_save() {
        let (mut saved, mut told) = (String::new(), Vec::new());
        // The meeting is lost and begun again, First steps is played once more at the end.
        for planet in [31, 32, 33, 47, 47, 34, 48, 31] {
            let mut seat = Seat::new(Play::start(planet, false), Some(&saved), None);
            for turn in 0..3 {
                while let Some(words) = seat.play.talk.said() {
                    seat.press("Go on");
                    if seat.play.talk.said().as_ref() != Some(&words) {
                        told.push(words);
                    }
                }
                match turn {
                    // Nobody gets out of The closed gate in the first turn.
                    0 if planet != 32 => seat.claim(),
                    _ if seat.game().winner().is_none() => seat.press("End turn"),
                    _ => {}
                }
            }
            saved = seat.shared.save.to_string();
        }
        let hood = |words: &&String| words.starts_with("Hood: Psst.");
        assert_eq!(told.iter().filter(hood).count(), 1);
        for (i, words) in told.iter().enumerate().filter(|(_, words)| !words.contains(" wins ")) {
            assert!(!told[..i].contains(words), "twice: {words}");
        }
    }

    #[test]
    fn a_won_planet_tells_all_again_in_each_match_but_not_after_a_break() {
        let won =
            format!("best 31 100\nhard 31 100\n{}", HEARD.replace("start31", "start31 again31 hardstart31"));
        let told = |saved: &str, play: Play| {
            let mut seat = Seat::new(play, Some(saved), None);
            seat.go_on();
            if seat.game().kept().is_empty() {
                seat.claim();
                seat.go_on();
            }
            let words: Vec<_> = seat.told.into_iter().map(|(_, words)| words).collect();
            (words, seat.shared.save.to_string())
        };
        for hard in [false, true] {
            // The second visit has a first talk of its own.
            let all = [words(if hard { "hardstart" } else { "start" }), words("claim")].concat();
            let start = || Play::start(31, hard);
            assert!(told(&won, start()).0.is_empty());
            let (first, saved) = told(&format!("{won}talks every\n"), start());
            assert_eq!(first, all);
            // Opened again in the middle: only what was not said yet.
            assert!(told(&saved, Play::left()).0.iter().all(|words| !all.contains(words)));
            assert_eq!(told(&saved, start()).0, all);
            // Once again: what was heard stays heard.
            assert!(told(&saved.replace("talks every", "talks once"), start()).0.is_empty());
        }
    }

    #[test]
    fn a_won_planet_begins_with_its_first_talk_when_all_come_anew() {
        let mut shared = Shared::new(Some(&format!("best 31 100\n{HEARD}")));
        shared.save.unhear();
        // Then who lives there greets him, once.
        for hears in [words("start"), words("again"), Vec::new()] {
            let saved = shared.save.to_string();
            shared = Shared::new(Some(&saved));
            begin(&mut shared, 31, false, false);
            let mut teach = Teach::of(&shared);
            let speech = teach.speech(&shared);
            let said = speech.iter().flat_map(|speech| &speech.pages).map(|page| page.words.clone());
            assert_eq!(said.collect::<Vec<_>>(), hears);
            if let Some(speech) = speech {
                teach.heard(&mut shared, speech);
            }
        }
        // What was met stays in the guide.
        let mut shared = Shared::new(Some("heard start32\n"));
        let pages = crate::guide::met(&shared.save);
        shared.save.unhear();
        assert_eq!(crate::guide::met(&Shared::new(Some(&shared.save.to_string())).save), pages);
    }

    #[test]
    fn at_every_visit_a_galaxy_begins_where_one_enters_it() {
        let begins = |id: u32| {
            let saved = "best 38 90\nbest 50 90\nheard begin-galena start38 start50\ntalks every\n";
            let mut shared = Shared::new(Some(saved));
            begin(&mut shared, id, false, false);
            let speech = Teach::of(&shared).speech(&shared).unwrap();
            speech.pages[0].moment.clone()
        };
        assert_eq!((begins(38), begins(50)), ("begin".into(), "start".into()));
    }

    /// A small planet with these lines of its galaxy and its own, that stands in the place of one of the map.
    fn tale(id: u32, all: &str, own: &str) -> Level {
        let level = format!(
            "{all}level {id}\nplanet 2\nspread 0\ngoal land 60 turns 3\nrival blue still hostility 0\n\
             gives end\nland 0-9\nred 0-1\nblue 2-9\nbase 0 4\nred rank2 1\nstock red 0 9\nhard spread 5\n{own}"
        );
        read_levels(&level).unwrap().remove(0)
    }

    #[test]
    fn a_galaxy_begins_on_the_planet_that_is_opened_first() {
        let says = "say begin ring calm\nsay begin hood low\n";
        let mut shared = Shared::new(None);
        let mut told = |id| {
            shared.levels = vec![tale(id, says, "say start ring calm\n")];
            begin(&mut shared, id, false, false);
            let mut teach = Teach::of(&shared);
            let speech = teach.speech(&shared)?;
            let who = speech.pages.iter().map(|say| (say.moment.clone(), say.who)).collect::<Vec<_>>();
            teach.heard(&mut shared, speech);
            assert!(teach.speech(&shared).is_none());
            Some(who)
        };
        let begins = [("begin", Figure::Ring), ("begin", Figure::Hood), ("start", Figure::Ring)];
        let begins = begins.map(|(moment, who)| (moment.to_owned(), who));
        assert_eq!(told(39).unwrap(), begins);
        assert_eq!(told(38).unwrap(), begins[2..]);
        assert_eq!(told(38), None);
        // Another galaxy has its own beginning.
        assert_eq!(told(36).unwrap(), begins);
    }

    #[test]
    fn the_story_speaks_when_a_base_falls_and_when_the_rival_holds_enough() {
        let level = tale(38, "", "say falls machine calm\nsay holds machine calm\n");
        let mut shared = Shared { levels: vec![level.clone()], ..Shared::new(None) };
        let mut told = |command: Command| {
            let mut game = Match::start(&level);
            game.send(command).unwrap();
            while game.rival().is_some() {}
            shared.save.playing = Some(game);
            let speech = Teach::of(&shared).speech(&shared);
            speech.map(|speech| {
                let who = speech.pages.iter().map(|say| (say.who, say.moment.clone())).collect::<Vec<_>>();
                shared.save.heard.extend(speech.keys);
                who
            })
        };
        let machine = |moment: &str| (Figure::Machine, moment.to_owned());
        let count = (Figure::GUIDE, "count".to_owned());
        assert_eq!(told(Command::End).unwrap(), [machine("holds"), count.clone()]);
        assert_eq!(told(Command::End).unwrap(), [count]);
        let base = Command::Move { from: 1, to: 4 };
        assert_eq!(told(base).unwrap(), [machine("falls")]);
    }

    fn taught(level: usize) -> (Match, Teach) {
        let mut shared = Shared::new(None);
        let start = || Match::start(&campaign()[level - 1]);
        shared.save.playing = Some(start());
        let teach = Teach::of(&shared);
        (start(), teach)
    }

    #[test]
    fn two_wrong_taps_bring_the_line_and_the_same_one_makes_signs_hop_higher() {
        let (game, mut teach) = taught(1);
        teach.right(&mut BTreeSet::new(), &mut None, Command::End);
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
        teach.right(&mut BTreeSet::new(), &mut None, Command::End);
        assert_eq!((teach.shown, teach.high()), (false, 1));
    }

    #[test]
    fn what_the_idea_needs_calls_first() {
        let calls = |level| {
            let (game, mut teach) = taught(level);
            let mut told = || {
                let mut signs = signs::signs(&game, &Hand::default(), None);
                teach.first(&game, &mut signs);
                teach.right(&mut BTreeSet::new(), &mut None, Command::End);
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
    fn the_win_is_offered_as_soon_as_the_income_is_enough() {
        let (mut game, _) = taught(5);
        let mut won = Vec::new();
        for _ in 0..8 {
            won.push(game.answers().forecast.wins);
            let more = |command: &Command| match *command {
                Command::Move { to, .. } => game.state().tiles[to].side.is_none(),
                command => matches!(command, Command::Panels(_)),
            };
            let more = legal(game.state()).into_iter().find(more);
            if game.win().is_some() {
                break;
            }
            game.send(more.unwrap_or(Command::End)).unwrap();
        }
        assert_eq!(game.state().winner, Some(PLAYER));
        assert_eq!(won.iter().filter(|wins| **wins).count(), 1);
    }
}
