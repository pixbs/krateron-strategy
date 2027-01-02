//! A new thing shows itself at work until the player has done it once: `docs/play.md`, "The lessons".

use std::collections::BTreeSet;

use kit::column::Place;
use kit::{Picture, Tone, plate, text};
use rules::{
    Command, Cover, Event, Level, Purchase, Rank, Skill, State, TileId, apply, forecast, learnable,
    neighbours, planets, reach,
};

use super::hand::Hand;
use super::hud::{Chosen, Press, Zones};
use super::line::Words;
use super::teach::Teach;
use super::{Play, hand, line, skills};
use crate::match_::{Match, PLAYER, Ways};
use crate::place::Shared;
use crate::save::Save;
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::words::word;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lesson {
    Land,
    Unit,
    Energy,
    Skills,
    Bases,
    Skill(Skill),
}

/// The keys that lead to it, one step after the other.
pub(crate) type Leads = [Option<Press>; 2];

impl Lesson {
    /// The first of them that can be done comes first.
    const ALL: [Lesson; 15] = [
        Lesson::Land,
        Lesson::Unit,
        Lesson::Energy,
        Lesson::Skills,
        Lesson::Skill(Skill::Rank2),
        Lesson::Skill(Skill::Rank3),
        Lesson::Bases,
        Lesson::Skill(Skill::Panels),
        Lesson::Skill(Skill::Drill),
        Lesson::Skill(Skill::Tower),
        Lesson::Skill(Skill::High),
        Lesson::Skill(Skill::Harvest),
        Lesson::Skill(Skill::Crossing),
        Lesson::Skill(Skill::Again),
        Lesson::Skill(Skill::Deep),
    ];

    /// The word for it in `Save::heard`.
    fn key(self) -> String {
        match self {
            Lesson::Land => "did-land".into(),
            Lesson::Unit => "did-unit".into(),
            Lesson::Energy => "did-energy".into(),
            Lesson::Skills => "did-skills".into(),
            Lesson::Bases => "did-bases".into(),
            Lesson::Skill(skill) => format!("did-{skill}"),
        }
    }

    pub fn words(self) -> Words {
        let (name, text) = match self {
            Lesson::Land => (word!("lesson-name.land"), word!("lesson.land")),
            Lesson::Unit => (word!("lesson-name.unit"), word!("lesson.unit")),
            Lesson::Energy => (word!("lesson-name.energy"), word!("lesson.energy")),
            Lesson::Skills => (word!("lesson-name.skills"), word!("lesson.skills")),
            Lesson::Bases => (word!("lesson-name.bases"), word!("lesson.bases")),
            Lesson::Skill(skill) => {
                let text = match skill {
                    Skill::Rank2 => word!("lesson.rank-2"),
                    Skill::Rank3 => word!("lesson.rank-3"),
                    Skill::Panels => word!("lesson.panels"),
                    Skill::Drill => word!("lesson.drill"),
                    Skill::Tower => word!("lesson.tower"),
                    Skill::High => word!("lesson.high-tower"),
                    Skill::Harvest => word!("lesson.harvest"),
                    Skill::Crossing => word!("lesson.crossing"),
                    Skill::Again => word!("lesson.again"),
                    Skill::Deep => word!("lesson.deep-drill"),
                    _ => skills::line(skill),
                };
                (skills::name(skill).text, text)
            }
        };
        Words::new(name, text)
    }

    /// In the order of `Shown::page`.
    fn shown(self) -> Shown {
        match self {
            Lesson::Land => Shown::page(0),
            Lesson::Unit => Shown::unit(),
            Lesson::Energy => Shown::page(3),
            Lesson::Skills => Shown::page(4),
            Lesson::Bases => Shown::page(5),
            Lesson::Skill(skill) => Shown::skill(skill),
        }
    }

    /// The keys that lead to it, None as long as it cannot be done.
    fn leads(self, game: &Match) -> Option<Leads> {
        let (state, answers) = (game.state(), game.answers());
        let unit = |fits: &dyn Fn(TileId, &Ways) -> bool| {
            let mut units = answers.useful.units.iter().copied();
            units.find(|&at| answers.ways(at).is_some_and(|ways| fits(at, ways)))
        };
        let goes = |at: Option<TileId>| at.map(|at| [Some(Press::Go(at)), None]);
        let buys = |at: Option<TileId>, what| at.map(|at| [Some(Press::Go(at)), Some(Press::Buy(what))]);
        let raised = |rank| {
            unit(&|at, _| state.tiles[at].unit.is_some_and(|unit| unit.rank == rank) && raises(state, at))
        };
        match self {
            Lesson::Land if game.level() != planets()[0].id => None,
            Lesson::Land => goes(unit(&|_, ways| !ways.claim.is_empty())),
            Lesson::Unit => buys(answers.useful.bases.first().copied(), Purchase::Unit),
            Lesson::Energy => hungry(game).map(|_| [None; 2]),
            Lesson::Skills => {
                let ((_, ore), next) = (skills::payer(game)?, skills::cheapest(game)?);
                (ore >= skills::price(game, next)).then_some([Some(Press::Skills), None])
            }
            Lesson::Bases => {
                goes(unit(&|_, ways| ways.fight.iter().any(|to| state.tiles[*to].cover == Cover::Base)))
            }
            Lesson::Skill(skill) if !has(state, skill) => None,
            Lesson::Skill(skill) => match skill {
                Skill::Rank2 => buys(raised(Rank::One), Purchase::Rank2),
                Skill::Rank3 => buys(raised(Rank::Two), Purchase::Rank3),
                Skill::Panels => buys(ground(game, Command::Panels), Purchase::Panels),
                Skill::Drill => buys(ground(game, Command::Drill), Purchase::Drill),
                Skill::Tower => buys(ground(game, Command::Tower), Purchase::Tower),
                Skill::High => buys(ground(game, Command::High), Purchase::High),
                Skill::Harvest => {
                    goes(unit(&|_, ways| ways.claim.iter().any(|to| state.tiles[*to].cover == Cover::Spires)))
                }
                Skill::Crossing => goes(unit(&|at, ways| {
                    let near = on_foot(state, at);
                    ways.claim.iter().chain(&ways.fight).any(|to| !near.contains(to))
                })),
                Skill::Again => (0..state.tiles.len())
                    .find(|&at| apply(state, Command::Again(at)).is_ok())
                    .map(|at| [Some(Press::Go(at)), Some(Press::Again(at))]),
                Skill::Deep => digs(game).then_some([None; 2]),
                _ => None,
            },
        }
    }

    /// Whether this command does it. `game`: before it.
    fn is_done_by(self, game: &Match, command: Command) -> bool {
        let state = game.state();
        let to = |fits: &dyn Fn(TileId, TileId) -> bool| matches!(command, Command::Move { from, to } if fits(from, to));
        match self {
            Lesson::Land => to(&|_, to| state.tiles[to].side != Some(PLAYER)),
            Lesson::Unit => matches!(command, Command::Unit(_) | Command::Beyond { .. }),
            // `Lessons::done` asks this only after a unit was about to go dark.
            Lesson::Energy => command == Command::End && hungry(game).is_none(),
            Lesson::Skills => matches!(command, Command::Learn(..)),
            Lesson::Bases => {
                to(&|_, to| state.tiles[to].cover == Cover::Base && state.tiles[to].side != Some(PLAYER))
            }
            Lesson::Skill(skill) => match skill {
                Skill::Rank2 | Skill::Rank3 => {
                    let rank = if skill == Skill::Rank2 { Rank::One } else { Rank::Two };
                    matches!(command, Command::Rank(at)
                        if state.tiles[at].unit.is_some_and(|unit| unit.rank == rank))
                }
                Skill::Panels => matches!(command, Command::Panels(_)),
                Skill::Drill => matches!(command, Command::Drill(_)),
                Skill::Tower => matches!(command, Command::Tower(_)),
                Skill::High => matches!(command, Command::High(_)),
                Skill::Harvest => has(state, skill) && to(&|_, to| state.tiles[to].cover == Cover::Spires),
                Skill::Crossing => has(state, skill) && to(&|from, to| !on_foot(state, from).contains(&to)),
                Skill::Again => matches!(command, Command::Again(_)),
                Skill::Deep => command == Command::End && has(state, skill) && digs(game),
                _ => false,
            },
        }
    }

    /// Whether this planet gives the thing or teaches it.
    fn is_from(self, planet: &Level) -> bool {
        let place = planets().iter().position(|known| known.id == planet.id);
        match self {
            Lesson::Land | Lesson::Unit => place == Some(0),
            Lesson::Energy | Lesson::Skills => place == Some(1),
            Lesson::Bases => place == Some(2),
            Lesson::Skill(skill) => {
                planet.gives == Some(skill.to_string()) || learnable(&planet.first, PLAYER).contains(&skill)
            }
        }
    }
}

/// What a save from before the lessons knows already: all that a won planet gives or teaches.
pub(crate) fn known(save: &Save) -> Vec<String> {
    let won: Vec<&Level> = planets().iter().filter(|planet| save.has_played(planet)).collect();
    let known = |lesson: &Lesson| won.iter().any(|planet| lesson.is_from(planet));
    Lesson::ALL.into_iter().filter(known).map(Lesson::key).collect()
}

fn has(state: &State, skill: Skill) -> bool {
    state.learnt[PLAYER as usize].contains(&skill)
}

fn raises(state: &State, at: TileId) -> bool {
    apply(state, Command::Rank(at)).is_ok()
}

/// Where a unit gets without Crossing.
fn on_foot(state: &State, from: TileId) -> Vec<TileId> {
    let mut state = state.clone();
    state.learnt[PLAYER as usize].retain(|skill| *skill != Skill::Crossing);
    reach(&state, from)
}

/// A unit that goes dark for want of energy with the end of this turn, or of the next one if the land stays as it is.
pub(crate) fn hungry(game: &Match) -> Option<TileId> {
    let (state, answers) = (game.state(), game.answers());
    if line::lacks_ore(game) {
        return None;
    }
    let next = || {
        // Only the stores are those of the next turn: what spires and rivals do until then nobody can know.
        let next = State { stores: answers.forecast.state.stores.clone(), ..state.clone() };
        let dark = |event: &Event| if let Event::Dark { at, .. } = event { Some(*at) } else { None };
        forecast(&next).events.iter().find_map(dark).filter(|at| !rules::lacks_ore(&next, *at))
    };
    answers.dark.first().copied().or_else(|| next().filter(|_| !answers.forecast.wins))
}

/// A drill of the player will work at the end of this turn.
fn digs(game: &Match) -> bool {
    let (tiles, idle) = (&game.state().tiles, &game.answers().idle);
    (0..tiles.len())
        .any(|at| tiles[at].side == Some(PLAYER) && tiles[at].cover == Cover::Drill && !idle.contains(&at))
}

/// Where this can be built and makes no unit go dark: as near to foreign land as it goes for what guards, else where
/// Build leads anyway.
fn ground(game: &Match, build: fn(TileId) -> Command) -> Option<TileId> {
    let (state, answers) = (game.state(), game.answers());
    let guards = matches!(build(0), Command::Tower(_) | Command::High(_));
    let front = |at: &TileId| {
        let foreign = |at: &&TileId| state.tiles[**at].side.is_some_and(|side| side != PLAYER);
        if guards { neighbours(state.n, *at).iter().filter(foreign).count() } else { 0 }
    };
    let calls = |at: &TileId| answers.useful.land.contains(at);
    let can = |at: &TileId| {
        apply(state, build(*at)).is_ok_and(|(next, _)| {
            let dark = |event: &&Event| matches!(event, Event::Dark { .. });
            forecast(&next).events.iter().filter(dark).count() <= answers.dark.len()
        })
    };
    // A tap on a tile with a unit chooses the unit.
    let free = |at: &TileId| state.tiles[*at].side == Some(PLAYER) && state.tiles[*at].unit.is_none();
    let mut own: Vec<TileId> = (0..state.tiles.len()).filter(free).collect();
    own.sort_by_key(|at| std::cmp::Reverse((front(at), calls(at))));
    own.into_iter().find(can)
}

/// Its small scene: upright this wide at the left of the words, lying this high above them.
const WIDE: i32 = 72;
const HIGH: i32 = 54;
/// Lying, the words are so wide: farther to the right is the planet.
const ROOM: i32 = 88;

/// The lesson of a match. The default has none.
#[derive(Default)]
pub(crate) struct Lessons {
    on: bool,
    now: Option<Now>,
    /// The match changed since it was looked at.
    stale: bool,
}

struct Now {
    lesson: Lesson,
    leads: Leads,
    /// The last turn in which it could be done.
    turn: u32,
    /// Nobody is hungry any more, or no skill can be paid: the plate goes at once, and is back with an undo.
    fed: bool,
    scene: Shown,
    /// The planet has not turned yet for it.
    new: bool,
}

impl Lessons {
    /// For the match in `Shared::save`.
    pub fn of(shared: &Shared) -> Self {
        Self { on: Teach::has_lessons(shared), now: None, stale: true }
    }

    pub fn changed(&mut self) {
        self.stale = true;
    }

    /// Looks at the match if it changed: which lesson stands there from now on. One that came stays until it was done,
    /// but the next turn it makes room if only another one can be done. True if something is new.
    pub fn look(&mut self, game: &Match, save: &Save) -> bool {
        if !self.on || !std::mem::take(&mut self.stale) {
            return false;
        }
        let turn = game.state().turn;
        let open = |lesson: Lesson| !save.heard.contains(&lesson.key());
        self.now.take_if(|now| !open(now.lesson));
        if let Some(now) = &mut self.now {
            let leads = now.lesson.leads(game);
            now.leads = leads.unwrap_or_default();
            now.fed = matches!(now.lesson, Lesson::Energy | Lesson::Skills) && leads.is_none();
            if leads.is_some() {
                now.turn = turn;
            }
            if now.turn == turn {
                return true;
            }
        }
        let mut next = Lesson::ALL.into_iter().filter(|lesson| open(*lesson));
        if let Some((lesson, leads)) = next.find_map(|lesson| Some((lesson, lesson.leads(game)?))) {
            self.now = Some(Now { lesson, leads, turn, fed: false, scene: lesson.shown(), new: true });
        }
        true
    }

    /// The words in `Save::heard` for all that this command does, also without a lesson. `game`: before it.
    pub fn done(&self, game: &Match, command: Command) -> Vec<String> {
        let asked = |lesson: &Lesson| self.on && (*lesson != Lesson::Energy || self.is_energy());
        let done = Lesson::ALL.into_iter().filter(asked).filter(|lesson| lesson.is_done_by(game, command));
        done.map(Lesson::key).collect()
    }

    /// The command was carried out.
    pub fn end(&mut self, heard: &mut BTreeSet<String>, done: Vec<String>) {
        self.now.take_if(|now| done.contains(&now.lesson.key()));
        heard.extend(done);
    }

    fn is_energy(&self) -> bool {
        self.now.as_ref().is_some_and(|now| now.lesson == Lesson::Energy)
    }

    pub fn words(&self) -> Option<Words> {
        self.now.as_ref().filter(|now| !now.fed).map(|now| now.lesson.words())
    }

    /// Where its plate stands.
    pub fn place(&self, zones: &Zones, low: i32) -> Option<Place> {
        self.now.as_ref().filter(|now| !now.fed).map(|now| laid(now.lesson, zones, low).plate)
    }

    pub fn leads(&self) -> Leads {
        self.now.as_ref().map_or([None; 2], |now| now.leads)
    }

    /// Once for each lesson: the tile it begins with.
    pub fn turns_to(&mut self) -> Option<TileId> {
        let now = self.now.as_mut()?;
        match now.leads {
            [Some(Press::Go(at)), _] if std::mem::take(&mut now.new) => Some(at),
            _ => None,
        }
    }

    /// `low`: the lower edge of the plate that stands above the keys. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, zones: &Zones, low: i32, still: bool) -> bool {
        let Some(now) = &mut self.now else { return false };
        let Laid { scene, .. } = laid(now.lesson, zones, low);
        scene.is_some_and(|scene| now.scene.step(seconds, scene, still))
    }

    /// Seconds until its next picture. Without a place for the scene there is none.
    pub fn next(&self, zones: &Zones, low: i32) -> Option<f64> {
        let now = self.now.as_ref()?;
        laid(now.lesson, zones, low).scene.and_then(|_| now.scene.next())
    }

    pub fn draw(&self, picture: &mut Picture, zones: &Zones, low: i32) {
        let Some(now) = &self.now else { return };
        let Laid { plate, scene, words: [x, y, room] } = laid(now.lesson, zones, low);
        let Words { name, text, .. } = now.lesson.words();
        plate::bare(picture, plate);
        if scene.is_some() {
            now.scene.draw(picture);
        }
        let below = text::words(picture, &name, x, y, room, Tone::Night) * text::line_height(false);
        text::words(picture, &text, x, y + below, room, Tone::Shade);
    }
}

struct Laid {
    plate: Place,
    /// A low window has no room for it.
    scene: Option<Place>,
    /// Left, top and width.
    words: [i32; 3],
}

/// The form of every plate, 12 free on all sides, with a scene in it.
fn laid(lesson: Lesson, zones: &Zones, low: i32) -> Laid {
    let Words { name, text, .. } = lesson.words();
    let free = plate::FREE;
    // A long name has a second row.
    let rows = |room: i32| text::rows(&name, room) - 1 + text::rows(&text, room);
    let high = |room: i32| 9 + rows(room) * text::line_height(false);
    if !zones.upright {
        let low = zones.height - free.max(zones.bottom);
        let rest = 2 * free + 8 + high(ROOM);
        // Below the store.
        let scene = HIGH.min(low - rest - 24);
        let top = low - rest - scene;
        return Laid {
            plate: [free, top, ROOM + 2 * free, rest + scene],
            scene: Some([2 * free, top + free, ROOM, scene]),
            words: [2 * free, top + free + scene + 8, ROOM],
        };
    }
    let aside = if zones.low() { 0 } else { WIDE + 10 };
    let room = zones.width - 28 - 2 * free - aside;
    let wide = text::widest(&text, room).max(text::widest(&name, room));
    let (width, height) = (wide + aside + 2 * free, high(room) + 2 * free);
    let (left, top) = ((zones.width - width) / 2, low - height);
    Laid {
        plate: [left, top, width, height],
        scene: (aside > 0).then_some([left + free, top + free, WIDE, height - 2 * free]),
        words: [left + free + aside, top + free, wide],
    }
}

/// Panels are new on the land of the pictures.
fn scene(hand: Hand) -> Box<Play> {
    let red =
        "allow unit rank2\nskills panels\nlearnt red panels\nred 6 38-42 63\nred rank1 38 39!\nred rank2 63";
    teaches(Lesson::Skill(Skill::Panels), hand::scene(red, 6, false, hand))
}

/// One unit was raised on The closed gate, and it is the next turn. `fed`: it takes land.
fn hungry_scene(fed: bool) -> Box<Play> {
    let level = planets().iter().find(|planet| planet.id == 32).expect("it is in the campaign");
    let mut game = Match::start(level);
    let mut give = |command| {
        game.send(command).expect("a scene plays by the rules");
        while game.rival().is_some() {}
    };
    [Command::Learn(42, Skill::Rank2), Command::Rank(41), Command::End].into_iter().for_each(&mut give);
    if fed {
        give(Command::Move { from: 41, to: 43 });
    }
    teaches(Lesson::Energy, Box::new(Play::scene(game)))
}

fn teaches(lesson: Lesson, mut play: Box<Play>) -> Box<Play> {
    let now = Now { lesson, leads: [None; 2], turn: 0, fed: false, scene: lesson.shown(), new: false };
    play.lessons = Lessons { on: true, now: Some(now), stale: true };
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("lesson", || scene(Hand::default())),
    ("lesson-energy", || hungry_scene(false)),
    ("lesson-energy-fed", || hungry_scene(true)),
    ("lesson-build", || scene(Hand { chosen: Some(Chosen::Tile(41)), ..Hand::default() })),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Place as _;
    use crate::play::table::{PHONE, Table};
    use crate::{Input, Screen};

    /// The lesson that can be read now.
    fn read(table: &Table) -> Option<Lesson> {
        let lesson = table.play.lessons.now.as_ref()?.lesson;
        table.play.line.shows(&lesson.words()).then_some(lesson)
    }

    /// The command that does the lesson, else a unit that takes land.
    fn next(game: &Match, lesson: Option<Lesson>) -> Option<Command> {
        let (state, answers) = (game.state(), game.answers());
        let tiles = 0..state.tiles.len();
        let walks = || {
            answers.useful.units.iter().flat_map(|&from| {
                let ways = answers.ways(from).unwrap();
                ways.fight.iter().chain(&ways.claim).map(move |&to| Command::Move { from, to })
            })
        };
        let learns = || {
            let (base, skill) = (skills::payer(game)?.0, skills::cheapest(game)?);
            Some(Command::Learn(base, skill))
        };
        let all = tiles
            .flat_map(|at| [Command::Unit(at), Command::Rank(at), Command::Panels(at), Command::Drill(at)]);
        let does = |lesson: Lesson| {
            let legal =
                |command: &Command| apply(state, *command).is_ok() && lesson.is_done_by(game, *command);
            all.chain(walks()).chain(learns()).find(legal)
        };
        match lesson {
            Some(Lesson::Energy) | None => walks().next(),
            Some(lesson) => does(lesson).or_else(|| walks().next()),
        }
    }

    #[test]
    fn on_tuff_each_lesson_comes_once_and_goes_when_it_was_done() {
        let mut table = Table::new(31);
        let mut came = Vec::new();
        for planet in [31, 32, 33] {
            if planet != 31 {
                table.start(planet);
            }
            let mut last = None;
            while table.shared.save.playing.as_ref().is_some_and(|game| game.winner().is_none()) {
                let now = read(&table);
                if let Some(lesson) = now.filter(|_| now != last) {
                    assert!(lesson.leads(table.game()).is_some(), "{lesson:?} comes when it can be done");
                    came.push((planet, lesson));
                }
                last = now;
                let Some(command) = next(table.game(), now) else {
                    let done = now == Some(Lesson::Energy) && hungry(table.game()).is_none();
                    table.end();
                    assert!(!done || read(&table) != now, "{now:?} goes with the end of the turn");
                    continue;
                };
                let done = now.is_some_and(|lesson| lesson.is_done_by(table.game(), command));
                table.play.act(&mut table.shared, Some(command));
                table.wait();
                assert!(!done || read(&table) != now, "{now:?} goes when it was done");
                assert!(table.taps < 200, "{came:?}");
                table.taps += 1;
            }
        }
        let skill = Lesson::Skill;
        let expected = [
            (31, Lesson::Land),
            (31, Lesson::Unit),
            (32, Lesson::Skills),
            (32, skill(Skill::Rank2)),
            (32, Lesson::Energy),
            (32, Lesson::Bases),
            (33, skill(Skill::Panels)),
        ];
        assert_eq!(came, expected);
    }

    /// Ends this turn and the next one, with rivals who only watch, spires that do not grow and nobody who wins.
    fn loses_a_unit(game: &Match) -> bool {
        let goal = rules::Goal::Land { percent: 101, turns: 9 };
        let mut state = State { spires: 0, goal, ..game.state().clone() };
        for _ in 0..2 {
            while state.side != PLAYER {
                state = apply(&state, Command::End).unwrap().0;
            }
            let (next, events) = apply(&state, Command::End).unwrap();
            if events.iter().any(|event| matches!(event, Event::Dark { .. })) {
                return true;
            }
            state = next;
        }
        false
    }

    /// The answer to a tap may lie on the plate for a while.
    fn warned(table: &Table) -> bool {
        table.play.lessons.words() == Some(Lesson::Energy.words())
    }

    /// The lightning as it is read aloud.
    fn lightning(table: &Table) -> Option<String> {
        let names =
            crate::place::Place::controls(&table.play, &table.shared).into_iter().map(|control| control.name);
        names.into_iter().find(|name| name.starts_with("Energy"))
    }

    const FED: &str = "rules 6\nheard did-land did-unit did-skills did-bases did-rank2 did-panels did-drill did-tower did-again did-crossing";

    #[test]
    fn the_warning_of_energy_stands_exactly_while_a_unit_would_go_dark() {
        let mut seen = [0; 2];
        for planet in &planets()[..4] {
            // One buys and takes no land, one buys first, one takes land first.
            for way in 0..3 {
                let mut table = Table::on(PHONE, Some(FED), Play::start(planet.id, false));
                let runs = |game: &Match| game.winner().is_none() && game.state().turn < 9;
                while table.shared.save.playing.as_ref().is_some_and(runs) {
                    let game = table.game();
                    if !game.answers().forecast.wins {
                        let hungry = loses_a_unit(game);
                        let state = game.state();
                        assert_eq!(warned(&table), hungry, "{}: {state}", planet.id);
                        seen[usize::from(hungry)] += 1;
                    }
                    let tiles = 0..game.state().tiles.len();
                    let buys = tiles.flat_map(|at| [Command::Rank(at), Command::Unit(at)]);
                    let buys =
                        buys.chain(skills::payer(game).map(|(base, _)| Command::Learn(base, Skill::Rank2)));
                    let buy = buys.into_iter().find(|command| apply(game.state(), *command).is_ok());
                    let walk = next(game, None);
                    let command = [buy, buy.or(walk), walk.or(buy)][way];
                    table.play.act(&mut table.shared, command.or(Some(Command::End)));
                    table.shared.save.heard.remove("did-energy");
                    table.wait();
                }
            }
        }
        assert!(seen.iter().all(|times| *times > 9), "{seen:?}");
    }

    #[test]
    fn who_raises_one_unit_and_takes_land_is_warned_only_until_then() {
        let mut table = Table::on(PHONE, Some(FED), Play::start(32, false));
        let give = |table: &mut Table, command| {
            table.play.act(&mut table.shared, Some(command));
            table.wait();
            (warned(table), lightning(table).unwrap())
        };
        assert_eq!(give(&mut table, Command::Learn(42, Skill::Rank2)), (false, "Energy 1 +0".into()));
        assert_eq!(give(&mut table, Command::Rank(41)), (true, "Energy 1 -1".into()));
        assert_eq!(give(&mut table, Command::End), (true, "Energy 0 -1".into()));
        let land = Command::Move { from: 41, to: 43 };
        assert_eq!(give(&mut table, land), (false, "Energy 0 +0".into()));
        table.press("Undo");
        table.wait();
        assert!(warned(&table), "it is back with an undo");
        assert!(!give(&mut table, land).0);
        give(&mut table, Command::End);
        assert!(table.shared.save.heard.contains("did-energy"));
        assert_eq!(table.game().tally().dark, 0);
    }

    #[test]
    fn skills_are_spoken_of_only_while_one_can_be_paid() {
        let saved = "rules 6\nheard did-land did-unit did-energy";
        let mut table = Table::on(PHONE, Some(saved), Play::start(32, false));
        assert_eq!(read(&table), Some(Lesson::Skills));
        while Lesson::Skills.leads(table.game()).is_some() {
            let mut all = rules::legal(table.game().state()).into_iter();
            let unit = all.find(|command| matches!(command, Command::Unit(_)));
            table.play.act(&mut table.shared, Some(unit.expect("what is left buys no skill")));
            table.wait();
        }
        assert!(table.play.lessons.words().is_none());
        table.press("Undo");
        table.wait();
        assert_eq!(read(&table), Some(Lesson::Skills));
    }

    #[test]
    fn a_lesson_in_a_low_window_leaves_the_base_away_from_the_rim() {
        let window = Screen { width: 585, height: 745, density: 1.0, covered: [0.0; 4] };
        for planet in [32, 48] {
            let table = Table::on(window, None, Play::start(planet, false));
            assert_eq!(read(&table), Some(Lesson::Unit));
            let Some([Some(Press::Go(base)), _]) = Lesson::Unit.leads(table.game()) else { unreachable!() };
            let stage = table.play.stage.as_ref().unwrap();
            let ([_, y], [_, middle, radius]) = (stage.at(base, 0.0).unwrap(), stage.air().unwrap());
            assert!(f64::from(y) > middle - radius / 4.0, "{planet}: {y} of {middle}, {radius}");
        }
    }

    #[test]
    fn who_turns_the_planet_in_a_low_window_sees_what_lies_under_the_plate() {
        let window = Screen { width: 585, height: 745, density: 1.0, covered: [0.0; 4] };
        for (screen, goes) in [(window, true), (PHONE, false)] {
            let mut table = Table::on(screen, None, Play::start(32, false));
            assert_eq!(read(&table), Some(Lesson::Unit));
            let ((x, y), (to, _)) = (table.place([100, 120]), table.place([150, 120]));
            for input in [Input::Press { id: 1, x, y }, Input::Move { id: 1, x: to, y }] {
                table.play.input(&mut table.shared, input);
            }
            table.play.input(&mut table.shared, Input::Release { id: 1, x: to, y });
            table.wait();
            assert_eq!(table.play.says(table.game()).is_none(), goes, "{screen:?}");
            table.play.act(&mut table.shared, Some(Command::End));
            table.wait();
            assert!(table.play.says(table.game()).is_some(), "the next turn speaks again");
        }
    }

    /// A tablet has no room for the scene, and what nobody sees asks for no picture.
    #[test]
    fn a_lesson_without_its_scene_comes_to_rest() {
        let tablet = Screen { width: 1640, height: 2360, density: 2.0, covered: [24.0, 0.0, 20.0, 0.0] };
        let table = Table::on(tablet, None, Play::start(31, false));
        assert_eq!(read(&table), Some(Lesson::Land));
        assert!(laid(Lesson::Land, &Zones::new(&tablet), 300).scene.is_none());
    }

    #[test]
    fn who_has_read_nothing_builds_panels_in_the_first_turn() {
        let saved = "rules 6\nheard did-land did-unit did-energy did-skills did-rank2";
        let mut table = Table::on(PHONE, Some(saved), Play::start(33, false));
        assert_eq!(read(&table), None, "a unit stands on each tile");
        let command = next(table.game(), None);
        table.play.act(&mut table.shared, command);
        table.wait();
        assert_eq!(read(&table), Some(Lesson::Skill(Skill::Panels)));
        let white = |table: &Table| table.play.view(table.game()).white(&Zones::new(&PHONE));
        for step in ["Build", "Panels"] {
            let keys = white(&table);
            assert_eq!(keys.len(), 1, "{step} alone is white: {keys:?}");
            let hits = table.play.view(table.game()).hits(&Zones::new(&PHONE));
            let [x, y, width, height] = hits.iter().find(|(press, _)| *press == keys[0]).unwrap().1;
            table.tap(x + width / 2, y + height / 2);
        }
        assert!(matches!(table.game().kept(), [_, Command::Panels(_)]));
        assert!(table.shared.save.heard.contains("did-panels"));
        assert_ne!(read(&table), Some(Lesson::Skill(Skill::Panels)));
    }

    #[test]
    fn a_save_from_before_the_lessons_knows_what_was_won() {
        let heard = |saved: &str| Shared::new(Some(saved)).save.heard;
        let known: Vec<String> = ["land", "rank2", "unit"].map(|word| format!("did-{word}")).into();
        assert!(heard("rules 5\nbest 31 90").iter().eq(&known));
        assert!(heard("rules 6\nbest 31 90").is_empty());
        assert_eq!(heard("rules 5\nbest 31 90\nbest 32 90\nbest 33 90").len(), 8);
    }

    #[test]
    fn all_words_fit_on_their_plate() {
        crate::words::in_each(|| {
            let small = Screen { width: 640, height: 1136, density: 2.0, covered: [20.0, 0.0, 0.0, 0.0] };
            let lying = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
            for screen in [PHONE, small, lying] {
                let zones = Zones::new(&screen);
                for lesson in Lesson::ALL {
                    let Laid { plate: [_, top, _, height], scene, words: [_, y, room] } =
                        laid(lesson, &zones, 200);
                    let words = lesson.words();
                    let rows = text::rows(&words.name, room) + text::rows(&words.text, room);
                    let end = y + rows * text::line_height(false);
                    assert!(
                        end <= top + height && text::widest(&words.name, room) <= room,
                        "{lesson:?}: {end}"
                    );
                    assert!(top > 30 && scene.is_none_or(|scene| scene[3] >= 36), "{lesson:?}: {scene:?}");
                }
            }
        });
    }
}
