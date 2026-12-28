//! A new thing shows itself at work until the player has done it once: `docs/play.md`, "The lessons".

use std::collections::BTreeSet;

use kit::column::Place;
use kit::{Picture, Tone, plate, text};
use rules::{
    Command, Cover, Level, Purchase, Rank, Skill, State, TileId, apply, forecast, learnable, neighbours,
    planets, reach,
};

use super::hand::Hand;
use super::hud::{Chosen, Press, Zones};
use super::line::Words;
use super::teach::Teach;
use super::{Play, hand, skills};
use crate::match_::{Match, PLAYER, Ways};
use crate::place::Shared;
use crate::save::Save;
use crate::scenes::Scene;
use crate::shown::Shown;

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
            Lesson::Land => ("Land", "A unit takes one tile a turn. Tap it, then a bright tile."),
            Lesson::Unit => ("Unit", "Your base sells units for ore. Each one takes a tile a turn."),
            Lesson::Energy => ("Energy", "Units eat it, land gives it. Take land, or a unit goes dark."),
            Lesson::Skills => ("Skills", "Pay ore to learn one. It lasts for this planet."),
            Lesson::Bases => ("Bases", "Rank 2 walks into a base. A quarter of its ore is yours."),
            Lesson::Skill(skill) => match skill {
                Skill::Rank2 => ("Rank 2", "Raise a unit. It takes rank 1, drills and bases."),
                Skill::Rank3 => ("Rank 3", "Raise a rank 2. It takes everything, and eats 1 ore a turn."),
                Skill::Panels => ("Panels", "They give 2 energy a turn. Build one on empty land."),
                Skill::Drill => ("Drill", "It turns 3 energy into 2 ore a turn. Build one on empty land."),
                Skill::Tower => ("Tower", "It keeps rank 1 and 2 out, here and beside it."),
                Skill::High => ("High tower", "Raise a tower. It stops all, for 3 energy a turn."),
                Skill::Harvest => ("Harvest", "Spires pay 2 ore. Send a unit there."),
                Skill::Crossing => ("Crossing", "Units step over one tile of water. Try the far side."),
                Skill::Again => ("Again", "A unit that is done moves once more for 3 energy."),
                Skill::Deep => ("Deep drill", "Your drills give 3 ore instead of 2. End the turn."),
            },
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
            Lesson::Energy => (!answers.dark.is_empty()).then_some([None; 2]),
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
            },
        }
    }

    /// Whether this command does it. `game`: before it.
    fn is_done_by(self, game: &Match, command: Command) -> bool {
        let state = game.state();
        let to = |fits: &dyn Fn(TileId, TileId) -> bool| matches!(command, Command::Move { from, to } if fits(from, to));
        match self {
            Lesson::Land => to(&|_, to| state.tiles[to].side != Some(PLAYER)),
            Lesson::Unit => matches!(command, Command::Unit(_)),
            // `Lessons::done` asks this only after a unit was about to go dark.
            Lesson::Energy => command == Command::End && game.answers().dark.is_empty(),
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
            let dark = |event: &&rules::Event| matches!(event, rules::Event::Dark { .. });
            forecast(&next).events.iter().filter(dark).count() <= answers.dark.len()
        })
    };
    // A tap on a tile with a unit chooses the unit.
    let free = |at: &TileId| state.tiles[*at].side == Some(PLAYER) && state.tiles[*at].unit.is_none();
    let mut own: Vec<TileId> = (0..state.tiles.len()).filter(free).collect();
    own.sort_by_key(|at| std::cmp::Reverse((front(at), calls(at))));
    own.into_iter().find(can)
}

/// Seen from the edge of its plate, the picture of a lesson upright: 88 × 70.
const HIGH: i32 = 80;
const WIDE: i32 = 112;
const EDGE: i32 = 5;
const SCENE: [i32; 2] = [88, 70];
/// The strip with `New`, on the upper edge.
const STRIP: [i32; 2] = [34, 16];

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
    scene: Shown,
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
            if leads.is_some() {
                now.turn = turn;
            }
            if now.turn == turn {
                return true;
            }
        }
        let mut next = Lesson::ALL.into_iter().filter(|lesson| open(*lesson));
        if let Some((lesson, leads)) = next.find_map(|lesson| Some((lesson, lesson.leads(game)?))) {
            self.now = Some(Now { lesson, leads, turn, scene: lesson.shown() });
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
        self.now.as_ref().map(|now| now.lesson.words())
    }

    /// Whether this pixel lies on its plate.
    pub fn hits(&self, zones: &Zones, low: [i32; 3], (x, y): (i32, i32)) -> bool {
        self.now.as_ref().is_some_and(|now| {
            let ([left, top, width, height], ..) = laid(now.lesson, zones, low);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    }

    pub fn leads(&self) -> Leads {
        self.now.as_ref().map_or([None; 2], |now| now.leads)
    }

    /// `low`: left, lower edge and width of the plate that stands above the keys. True if there is a new picture.
    pub fn step(&mut self, seconds: f64, zones: &Zones, low: [i32; 3], still: bool) -> bool {
        let Some(now) = &mut self.now else { return false };
        let (_, scene, _) = laid(now.lesson, zones, low);
        now.scene.step(seconds, scene, still)
    }

    /// Seconds until its next picture.
    pub fn next(&self) -> Option<f64> {
        self.now.as_ref()?.scene.next()
    }

    pub fn draw(&self, picture: &mut Picture, zones: &Zones, low: [i32; 3]) {
        let Some(now) = &self.now else { return };
        let (place, _, [x, y, room]) = laid(now.lesson, zones, low);
        let Words { name, text, .. } = now.lesson.words();
        let [left, top, ..] = place;
        let [wide, high] = STRIP;
        // Its lower corners lie behind the plate.
        plate::cut(picture, [left - 1, top - high + 3, wide, high], Tone::Night, 2);
        text::line(picture, "New", left + 5, top - high + 5, false, Tone::Snow);
        plate::bare(picture, place);
        now.scene.draw(picture);
        text::line(picture, &name, x, y, false, Tone::Night);
        text::words(picture, &text, x, y + 14, room, Tone::Shade);
    }
}

/// Where the plate stands, its scene, and left, top and width of its words.
fn laid(lesson: Lesson, zones: &Zones, [x, low, width]: [i32; 3]) -> (Place, Place, [i32; 3]) {
    let [wide, high] = SCENE;
    if zones.upright {
        let top = low - HIGH;
        let words = x + EDGE + wide + 7;
        return (
            [x, top, width, HIGH],
            [x + EDGE, top + EDGE, wide, high],
            [words, top + EDGE + 1, x + width - EDGE - words],
        );
    }
    let room = WIDE - 2 * (EDGE + 3);
    let rest = 2 * EDGE + 21 + text::rows(&lesson.words().text, room) * text::line_height(false);
    let low = zones.height - 10.max(zones.bottom);
    // On a phone that lies the scene is lower, so that the strip stays below the store.
    let high = high.min(low - rest - STRIP[1] - 24);
    let (x, top) = (10, low - rest - high);
    (
        [x, top, WIDE, rest + high],
        [x + EDGE, top + EDGE, WIDE - 2 * EDGE, high],
        [x + EDGE + 3, top + EDGE + high + 7, room],
    )
}

/// Panels are new on the land of the pictures.
fn scene(hand: Hand) -> Box<Play> {
    let red =
        "allow unit rank2\nskills panels\nlearnt red panels\nred 6 38-42 63\nred rank1 38 39!\nred rank2 63";
    let mut play = hand::scene(red, 6, false, hand);
    let lesson = Lesson::Skill(Skill::Panels);
    let now = Now { lesson, leads: [None; 2], turn: 0, scene: lesson.shown() };
    play.lessons = Lessons { on: true, now: Some(now), stale: true };
    play
}

pub(crate) const SCENES: &[Scene] = &[
    ("lesson", || scene(Hand::default())),
    ("lesson-build", || scene(Hand { chosen: Some(Chosen::Tile(41)), ..Hand::default() })),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::play::table::{PHONE, Table};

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
                    let done = now == Some(Lesson::Energy) && table.game().answers().dark.is_empty();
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
        let small = Screen { width: 640, height: 1136, density: 2.0, covered: [20.0, 0.0, 0.0, 0.0] };
        let lying = Screen { width: 1688, height: 780, density: 2.0, covered: [0.0, 47.0, 21.0, 47.0] };
        for screen in [PHONE, small, lying] {
            let zones = Zones::new(&screen);
            for lesson in Lesson::ALL {
                let ([_, top, _, height], scene, [_, y, room]) =
                    laid(lesson, &zones, [8, 200, zones.width - 16]);
                let words = lesson.words();
                let end = y + 14 + text::rows(&words.text, room) * text::line_height(false);
                assert!(end <= top + height && text::width(&words.name, false) <= room, "{lesson:?}: {end}");
                assert!(scene[3] >= 40 && top > 30, "{lesson:?}: {scene:?}");
            }
        }
    }
}
