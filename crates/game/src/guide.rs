//! The guide: a page for each thing that was met, to look up at any time.

use std::cmp::Reverse;

use kit::column;
use kit::key::{ALONE, Form, Key as Cap, State, Touch};
use kit::plate::{FREE, Told};
use kit::{Picture, Tone, plate, text};
use rules::{Goal, Level, Skill, planets};

use crate::match_::find;
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::hud::Zones;
use crate::play::skills;
use crate::save::Save;
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::space::{Camera, draw_stars};
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound};

/// Where the thing of a page can be met first, by `Level::id`. In the order of `docs/play.md`, "The guide", of
/// `Shown::page` and of [`words`].
const PAGES: [&[u32]; 9] = [
    &[31],
    &[31],
    &[31],
    &[32],
    &[32],
    &[33],
    // The outer wall, The back door, and free play, which The stolen base opens.
    &[40, 44, 49],
    &[31],
    // Wherever one has to hold out: [`met`] looks for it.
    &[],
];

/// So many pages there are at most: behind [`PAGES`] one for each skill.
const ALL: usize = PAGES.len() + Skill::FIRST.len();

/// The skill a page is about.
fn skill(page: usize) -> Option<Skill> {
    page.checked_sub(PAGES.len()).map(|skill| Skill::FIRST[skill])
}

/// The name of a page and its words.
fn words(page: usize) -> (&'static str, &'static str) {
    let pages = [
        (word!("guide-name.land"), word!("guide.land")),
        (word!("guide-name.ore"), word!("guide.ore")),
        (word!("guide-name.units"), word!("guide.units")),
        (word!("guide-name.energy"), word!("guide.energy")),
        (word!("guide-name.skills"), word!("guide.skills")),
        (word!("guide-name.bases"), word!("guide.bases")),
        (word!("guide-name.towers"), word!("guide.towers")),
        (word!("guide-name.win"), word!("guide.win")),
        (word!("guide-name.hold-out"), word!("guide.hold-out")),
    ];
    skill(page).map_or_else(|| pages[page], |skill| (skills::name(skill).text, skills::line(skill)))
}

/// Whether the player has played on this planet, or plays there now.
pub(crate) fn was_on(save: &Save, id: u32) -> bool {
    id == PAGES[0][0]
        || save.left().is_some_and(|game| game.level() == id)
        || [Some(&save.heard), save.unheard.as_ref()]
            .into_iter()
            .flatten()
            .any(|heard| heard.contains(&format!("start{id}")))
        || find(&[], id).is_some_and(|planet| save.has_won(planet))
}

/// The pages whose thing was met, and those of the skills that were found. Those of the first planet are always there.
pub(crate) fn met(save: &Save) -> Vec<usize> {
    let found = save.found();
    let is_there = |page: &usize| match skill(*page) {
        Some(skill) => found.contains(&skill),
        None if PAGES[*page].is_empty() => {
            let asks = |planet: &&Level| matches!(planet.first.goal, Goal::Hold(_));
            planets().iter().filter(asks).any(|planet| was_on(save, planet.id))
        }
        None => PAGES[*page].iter().any(|id| was_on(save, *id)),
    };
    (0..ALL).filter(is_there).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Before,
    Next,
    Back,
}

impl Item {
    pub const ALL: [Item; 3] = [Item::Before, Item::Next, Item::Back];

    pub fn place(self, zones: &Zones) -> column::Place {
        places(zones, Main::Outside(3), Row::None, &Told::default()).main[self as usize]
    }

    fn at(zones: &Zones, (x, y): (i32, i32)) -> Option<Item> {
        Item::ALL.into_iter().find(|item| {
            let [left, top, width, height] = item.place(zones);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    }

    fn draw(self, picture: &mut Picture, zones: &Zones, touch: Touch, ms: f64) {
        let (sign, word, form) = match self {
            Item::Back => ("", word!("key.back"), Form::Star),
            Item::Before => ("before", word!("key.page-before"), Form::Beside),
            Item::Next => ("play", word!("key.next-page"), Form::Beside),
        };
        let state = if self == Item::Back { State::Next } else { State::Ready };
        Cap { sign, word, room: ALONE, form, state, touch, ms, ..Cap::default() }
            .draw(picture, self.place(zones));
    }
}

/// From the edge of the plate to the scene.
const FRAME: i32 = 5;
/// Pictures a second of the star and the night.
const BEAT: f64 = 12.;

/// Where the page lies.
struct Plan {
    /// The middle of the head, and the top of its letters. Lying, the page has all the height.
    head: Option<(i32, i32)>,
    page: column::Place,
    /// Where in it the scene plays, and the top of the words below.
    scene: column::Place,
    words: i32,
}

impl Plan {
    fn of(zones: &Zones) -> Self {
        let Zones { width, top, upright, .. } = *zones;
        let (x, keys) = (12, Item::ALL.map(|item| item.place(zones)));
        let left = keys.iter().map(|[x, ..]| *x).min().unwrap_or(width);
        let above = keys.iter().map(|[_, y, ..]| *y).min().unwrap_or(zones.height);
        // Lying, the keys stand to the right of the page.
        let (y, side, low) = if upright {
            (top + 34, width - 2 * x, above - 8)
        } else {
            (12, left - 8 - x, zones.height - 12.max(zones.bottom))
        };
        // As high as the longest page needs, so nothing jumps from page to page.
        let words = (0..ALL).map(|page| plate::height(words(page).1, side)).max().unwrap_or(0);
        let mut scene = low - y - words;
        if upright {
            scene = scene.min(side * 6 / 5);
        }
        Self {
            head: upright.then_some((width / 2, top + 9)),
            page: [x, y, side, scene + words],
            scene: [x + FRAME, y + FRAME, side - 2 * FRAME, scene - FRAME],
            words: y + scene,
        }
    }
}

/// So many points of the system to the side turn the page.
const ASIDE: f32 = 24.;

struct Finger {
    id: u32,
    from: (i32, i32),
    /// The key it came down on.
    on: Option<Item>,
}

/// The keys and the finger that turn the pages, here and in the logbook.
#[derive(Default)]
pub(crate) struct Turning {
    finger: Option<Finger>,
    /// The key under the mouse.
    over: Option<Item>,
}

impl Turning {
    /// What was pressed: a key, or a finger that went to the side.
    pub fn input(&mut self, zones: &Zones, input: Input) -> Option<Item> {
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                let from = zones.pixel(x, y);
                self.over = None;
                self.finger = Some(Finger { id, from, on: Item::at(zones, from) });
            }
            Input::Move { id, x, y } => {
                let to = zones.pixel(x, y);
                let aside = |finger: &mut Finger| {
                    let (wide, high) = (to.0 - finger.from.0, to.1 - finger.from.1);
                    let far = wide.abs() as f32 * zones.points >= ASIDE && wide.abs() > high.abs();
                    (finger.id == id && far).then_some(wide)
                };
                let wide = self.finger.as_mut().and_then(aside)?;
                self.finger = None;
                return Some(if wide < 0 { Item::Next } else { Item::Before });
            }
            Input::Release { id, x, y } => {
                let on = self.finger.take_if(|finger| finger.id == id)?.on;
                return on.filter(|_| on == Item::at(zones, zones.pixel(x, y)));
            }
            Input::Cancel { id } => {
                self.finger.take_if(|finger| finger.id == id);
            }
            Input::Hover { x, y } => self.over = Item::at(zones, zones.pixel(x, y)),
            Input::Key(Key::Back) => return Some(Item::Back),
            Input::Key(Key::Left) => return Some(Item::Before),
            Input::Key(Key::Right | Key::Accept) => return Some(Item::Next),
            _ => {}
        }
        None
    }

    /// `ms`: the clock by which the star beats.
    pub fn draw(&self, picture: &mut Picture, zones: &Zones, ms: f64) {
        let held = self.finger.as_ref().and_then(|finger| finger.on);
        for item in Item::ALL {
            let touch = match () {
                () if held == Some(item) => Touch::Pressed,
                () if self.over == Some(item) => Touch::Over,
                () => Touch::None,
            };
            item.draw(picture, zones, touch, ms);
        }
    }

    pub fn controls(zones: &Zones) -> Vec<Control> {
        let name = |item| match item {
            Item::Back => word!("key.back"),
            Item::Before => word!("said.page-before"),
            Item::Next => word!("said.next-page"),
        };
        let control = |item: Item| Control { name: name(item).into(), place: item.place(zones), on: true };
        Item::ALL.map(control).into()
    }
}

#[derive(Default)]
pub(crate) struct Guide {
    /// None: the newest page.
    page: Option<usize>,
    /// The scene of a page, by its number.
    shown: Option<(usize, Shown)>,
    turning: Turning,
    go: Option<Go>,
    /// Seconds since it was opened, for the star and the night.
    time: f64,
    /// Every page is there, whatever was met: for the scenes.
    all: bool,
}

impl Guide {
    /// At the page of this skill, else at the newest one.
    pub fn at(thing: Option<Skill>) -> Self {
        let page = thing.and_then(|thing| Skill::FIRST.iter().position(|skill| *skill == thing));
        Self { page: page.map(|page| PAGES.len() + page), ..Self::default() }
    }

    /// The one that was asked for is there in any case.
    fn pages(&self, shared: &Shared) -> Vec<usize> {
        if self.all {
            return (0..ALL).collect();
        }
        let mut pages = met(&shared.save);
        if let Some(Err(at)) = self.page.map(|page| pages.binary_search(&page)) {
            pages.insert(at, self.page.unwrap_or(0));
        }
        pages
    }

    fn page(&self, shared: &Shared) -> usize {
        let newest = || {
            let pages = self.pages(shared).into_iter().filter(|page| *page < PAGES.len());
            pages.min_by_key(|page| Reverse(PAGES[*page].first()))
        };
        self.page.or_else(newest).unwrap_or(0)
    }

    /// "7 of 14".
    fn count(&self, shared: &Shared) -> String {
        let (pages, page) = (self.pages(shared), self.page(shared));
        let count = pages.iter().filter(|other| **other <= page).count();
        word!("guide.page", page = count, all = pages.len())
    }

    fn tap(&mut self, shared: &mut Shared, item: Item) {
        shared.output.sounds.push(Sound::Tap);
        let (pages, page) = (self.pages(shared), self.page(shared));
        // After the last page comes the first.
        let turned = match item {
            Item::Back => {
                self.go = Some(Go::Back);
                return;
            }
            Item::Before => pages.iter().rfind(|other| **other < page).or(pages.last()),
            Item::Next => pages.iter().find(|other| **other > page).or(pages.first()),
        };
        self.page = turned.copied();
    }

    fn draw(&self, shared: &Shared, zones: &Zones, plan: &Plan, picture: &mut Picture) {
        let (name, words) = words(self.page(shared));
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        if let Some((x, y)) = plan.head {
            text::centred(picture, word!("guide.title"), x, y, true, Tone::Snow);
        }
        plate::bare(picture, plan.page);
        if let Some((_, shown)) = &self.shown {
            shown.draw(picture);
        }
        let ([x, _, width, _], y) = (plan.page, plan.words);
        // A low scene goes on behind the words.
        picture.fill(plan.scene[0], y, plan.scene[2], plan.page[1] + plan.page[3] - y - 3, Tone::Snow);
        text::line(picture, name, x + FREE, y + FREE, false, Tone::Night);
        let count = self.count(shared);
        let right = x + width - FREE - text::width(&count, false);
        text::line(picture, &count, right, y + FREE, false, Tone::Shade);
        text::words(picture, words, x + FREE, y + FREE + 14, width - 2 * FREE, Tone::Shade);
        self.turning.draw(picture, zones, self.time * 1000.);
    }
}

impl Place for Guide {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if let Some(item) = self.turning.input(&Zones::new(&shared.screen), input) {
            self.tap(shared, item);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let zones = Zones::new(&shared.screen);
        let (plan, page) = (Plan::of(&zones), self.page(shared));
        if self.shown.as_ref().is_none_or(|(of, _)| *of != page) {
            self.shown = Some((page, skill(page).map_or_else(|| Shown::page(page), Shown::skill)));
        }
        let beat = (self.time * BEAT) as u64;
        self.time += if shared.still { 0. } else { seconds };
        let mut fresh = shared.stale || (self.time * BEAT) as u64 != beat;
        let mut next = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        if let Some((_, shown)) = &mut self.shown {
            let [x, y, width, height] = plan.scene;
            // A low one goes on behind the words: so what stands above the middle is not cut off.
            let behind = if height > width { 0 } else { height / 5 };
            let place = [x, y, width, height + behind];
            fresh |= shown.step(seconds, place, shared.still);
            next = next.zip(shown.next()).map(|(beat, shown)| beat.min(shown));
        }
        if fresh {
            self.draw(shared, &zones, &plan, picture);
        }
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        Turning::controls(&Zones::new(&shared.screen))
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let (name, words) = words(self.page(shared));
        let name = words::commas(&[name, &self.count(shared)]);
        vec![word!("guide.title").into(), name, words.into()]
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("guide", || Box::new(Guide { all: true, ..Guide::default() })),
    ("guide-hold-out", || Box::new(Guide { page: Some(PAGES.len() - 1), all: true, ..Guide::default() })),
    ("guide-tower", || Box::new(Guide { all: true, ..Guide::at(Some(Skill::Tower)) })),
];

#[cfg(test)]
mod tests {
    use rules::{Cover, DRILL_EATS, DRILL_GIVES, Goal, HIGH_EATS, Rank, STEPS, income, planets};

    use super::*;
    use crate::{Game, Screen};

    const fn screen(width: u32, height: u32) -> Screen {
        Screen { width, height, density: 1., covered: [0.; 4] }
    }
    const PHONE: Screen = screen(260, 563);
    const DESKTOP: Screen = screen(480, 300);

    /// The guide after what this text says, and its place.
    fn begin(saved: &str) -> (Guide, Shared) {
        let mut shared = Shared::new(Some(saved));
        (shared.screen, shared.still) = (PHONE, true);
        (Guide::default(), shared)
    }

    #[test]
    fn every_text_fits_its_plate() {
        crate::words::in_each(|| {
            let phone = Screen { density: 3., covered: [47., 0., 34., 0.], ..screen(1170, 2532) };
            for screen in [PHONE, DESKTOP, phone, screen(640, 1136), screen(1640, 2360)] {
                let zones = Zones::new(&screen);
                assert!(!screen.eq(&PHONE) || (zones.width, zones.height) == (260, 563));
                assert!(!screen.eq(&DESKTOP) || (zones.width, zones.height) == (480, 300));
                let plan = Plan::of(&zones);
                let [x, y, width, height] = plan.page;
                let room = width - 2 * FREE;
                for (name, words) in (0..ALL).map(words) {
                    let rows = text::rows(words, room);
                    assert!((1..=7).contains(&rows), "{name}: {rows} rows at {screen:?}");
                    assert!(plan.words + plate::height(words, width) <= y + height);
                    let named = text::width(name, false) + 8 + text::width("18 of 18", false);
                    assert!(named <= room, "{name}");
                }
                assert!(plan.scene[3] > 102, "the scene is too low at {screen:?}");
                for item in Item::ALL {
                    let [left, top, wide, _] = item.place(&zones);
                    assert!(text::width("Before", false) + 4 <= wide);
                    assert!(top >= y + height || left >= x + width || left + wide <= x, "{screen:?}");
                }
            }
        });
    }

    #[test]
    fn the_numbers_are_those_of_the_rules() {
        let numbers = |name: &str| -> Vec<i32> {
            let (_, text) = (0..PAGES.len()).map(words).find(|(title, _)| *title == name).unwrap();
            text.split(|c: char| !c.is_ascii_digit()).filter_map(|word| word.parse().ok()).collect()
        };
        assert_eq!(numbers("Land"), [STEPS as i32]);
        assert_eq!(numbers("Ore"), [income(Cover::Base).ore, DRILL_GIVES]);
        let eats = |rank: Rank| rank.upkeep().energy;
        assert_eq!(
            numbers("Energy"),
            [
                income(Cover::Empty).energy,
                income(Cover::Panels).energy,
                eats(Rank::One),
                eats(Rank::Two),
                DRILL_EATS
            ]
        );
        assert_eq!(eats(Rank::Two), eats(Rank::Three));
        assert_eq!(numbers("Win and lose"), [3]);
        let usual =
            planets().iter().filter(|planet| matches!(planet.first.goal, Goal::Land { turns: 3, .. }));
        assert!(usual.count() * 2 > planets().len(), "most planets");
        assert!(Rank::Two.takes(Rank::One) && !Rank::Two.takes(Rank::Two) && Rank::Three.takes(Rank::Three));
        assert_eq!(numbers("Units"), [1, 2, 1, 3]);
        assert_eq!(numbers("Towers"), [1, 2, HIGH_EATS]);
        assert_eq!(numbers("Bases"), [2]);
        assert!(numbers("Skills").is_empty());
    }

    #[test]
    fn a_page_is_there_when_its_thing_was_met() {
        for (saved, newest, count) in [
            ("", "Land", "1 of 4"),
            ("heard start31 start32\n", "Energy", "4 of 6"),
            ("best 31 100\nbest 32 90\nheard start33\n", "Bases", "6 of 9"),
            ("heard start32 start33 start40\n", "Towers", "7 of 8"),
            ("heard start32 start33 start44\n", "Towers", "7 of 8"),
        ] {
            let (guide, shared) = begin(saved);
            assert_eq!(guide.said(&shared)[1], format!("{newest}, {count}"));
        }
    }

    #[test]
    fn keys_and_a_finger_turn_the_page() {
        let (mut guide, mut shared) = begin("");
        let mut go = |inputs: &[Input]| {
            inputs.iter().for_each(|input| guide.input(&mut shared, *input));
            guide.said(&shared)[1].clone()
        };
        let drag = |from, to, high| {
            let (id, y) = (1, 200.);
            [
                Input::Press { id, x: from, y },
                Input::Move { id, x: to, y: y + high },
                Input::Release { id, x: to, y },
            ]
        };
        assert_eq!(go(&[Input::Key(Key::Right)]), "Ore, 2 of 4");
        assert_eq!(go(&[Input::Key(Key::Accept)]), "Units, 3 of 4");
        assert_eq!(go(&drag(200., 120., 5.)), "Win and lose, 4 of 4");
        assert_eq!(go(&drag(120., 200., 5.)), "Units, 3 of 4");
        assert_eq!(go(&drag(120., 110., 0.)), "Units, 3 of 4", "too short");
        assert_eq!(go(&drag(120., 160., 90.)), "Units, 3 of 4", "down, not to the side");
        assert_eq!(go(&[Input::Key(Key::Left); 3]), "Win and lose, 4 of 4", "round");
        crate::place::touch(&mut guide, &mut shared, 1);
        assert_eq!(guide.said(&shared)[1], "Land, 1 of 4");
        crate::place::touch(&mut guide, &mut shared, 0);
        assert_eq!(guide.said(&shared)[1], "Win and lose, 4 of 4");
        guide.input(&mut shared, Input::Key(Key::Back));
        assert_eq!(guide.go, Some(Go::Back));
    }

    /// The pause of a match, a planet that is near, a receipt.
    #[test]
    fn back_leads_to_where_it_was_opened() {
        for name in ["pause", "space-planet", "win"] {
            let mut game = Game::scene(name).unwrap();
            for input in [Input::Screen(PHONE), Input::Still(true)] {
                game.input(input);
            }
            game.frame(0.);
            let (before, said) = (game.picture().tones.clone(), game.said());
            game.lead(Go::Guide(Some(Skill::Tower)));
            // How many pages there are is up to the save of the scene.
            assert!(game.said().lines().nth(1).unwrap().starts_with("Tower, "), "{name}: {}", game.said());
            game.input(Input::Key(Key::Left));
            game.frame(0.);
            game.input(Input::Key(Key::Back));
            game.frame(0.);
            game.frame(0.);
            assert_eq!(game.said(), said);
            assert!(game.picture().tones == before, "{name} is as it was left");
        }
    }

    #[test]
    fn its_scene_moves() {
        let mut game = Game::scene("guide").unwrap();
        game.input(Input::Screen(PHONE));
        game.frame(0.);
        let first = game.picture().tones.clone();
        assert!(game.frame(0.).next.is_some_and(|next| next < 1.));
        assert!(game.frame(1.).fresh && game.picture().tones != first);
    }
}
