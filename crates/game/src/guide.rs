//! The guide: a page for each thing that was met, to look up at any time.

use std::cmp::Reverse;

use kit::column::{self, Column};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, plate, text};

use crate::match_::find;
use crate::place::{Frame, Go, Place, Shared};
use crate::play::hud::Zones;
use crate::save::Save;
use crate::scenes::Scene;
use crate::shown::Shown;
use crate::{Control, Input, Key, Sound};

struct Page {
    name: &'static str,
    text: &'static str,
    /// The planets where its thing can be met first, by `Level::id`.
    from: &'static [u32],
}

/// In the order of `docs/play.md`, "The guide", and of `Shown::page`.
const PAGES: [Page; 8] = [
    Page {
        name: "Land",
        text: "A unit takes one tile a turn, beside your land. On the way it walks up to 4 tiles through your own.",
        from: &[31],
    },
    Page {
        name: "Ore",
        text: "Your base gives 1 ore a turn, a drill 2. Everything costs more, the more of it you have.",
        from: &[31],
    },
    Page {
        name: "Units",
        text: "Rank 1, one pipe, takes empty land, a rival's too. Rank 2, two pipes, takes rank 1, drills \
               and bases. Rank 3 takes towers too, and every unit.",
        from: &[31],
    },
    Page {
        name: "Energy",
        text: "A free tile gives 1, panels give 2. Units eat 1 or 2, a drill 3. Too little, and units go dark.",
        from: &[32],
    },
    Page {
        name: "Skills",
        text: "A planet you win gives a skill for good. In a match you pay ore to learn it. \
               Each one makes the next dearer.",
        from: &[32],
    },
    Page {
        name: "Bases",
        text: "Rank 2 can take a base. A new one is founded where a tile is free. \
               Land that is cut off founds its own.",
        from: &[33],
    },
    Page {
        name: "Towers",
        text: "A tower guards its tile and your tiles beside it: rank 1 and 2 stay out. A high tower stops \
               all, for 3 energy a turn. With no energy left it stops nobody.",
        // The outer wall, The back door, and free play, which The stolen base opens.
        from: &[40, 44, 49],
    },
    Page {
        name: "Win and lose",
        text: "Hold land up to the flag, mostly for 3 turns, or leave no rival a base: then win or play \
               on. You lose when a rival does it, or when no base is left to you.",
        from: &[31],
    },
];

/// The pages whose thing was met. Those of the first planet are always there.
fn met(save: &Save) -> Vec<usize> {
    let playing = save.playing.as_ref().map(|game| game.level());
    let was_on = |id: &u32| {
        *id == PAGES[0].from[0]
            || playing == Some(*id)
            || save.heard.contains(&format!("start{id}"))
            || find(&[], *id).is_some_and(|planet| save.has_won(planet))
    };
    (0..PAGES.len()).filter(|page| PAGES[*page].from.iter().any(was_on)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Back,
    Before,
    Next,
}

impl Item {
    const ALL: [Item; 3] = [Item::Back, Item::Before, Item::Next];

    /// Its left edge, and how high it stands: the one that leads on a little higher.
    fn stand(self, zones: &Zones) -> (i32, i32) {
        let high = column::up(zones.big, zones.bottom);
        match self {
            Item::Back => (0, high - 5),
            Item::Before => (zones.width - 2 * column::WIDTH, high - 5),
            Item::Next => (zones.width - column::WIDTH, high),
        }
    }

    fn place(self, zones: &Zones) -> column::Place {
        let (x, high) = self.stand(zones);
        column::place(&Picture::new(0, zones.height as usize, Tone::Glacier), x, high)
    }

    fn at(zones: &Zones, (x, y): (i32, i32)) -> Option<Item> {
        Item::ALL.into_iter().find(|item| {
            let [left, top, width, height] = item.place(zones);
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    }

    fn draw(self, picture: &mut Picture, zones: &Zones, pressed: bool) {
        let (x, mut high) = self.stand(zones);
        high += if pressed { column::PRESSED } else { 0 };
        let plain = Sheet::Tiles.sprite("plain").expect("the file has a plain tile");
        let play = Sheet::SignsBig.sprite("play").expect("the file has the sign");
        let sign = match self {
            Item::Back => Sheet::SignsBig.sprite("back"),
            Item::Before => None,
            Item::Next => Some(play),
        };
        let (ring, light) = if self == Item::Next { (true, high) } else { (false, 0) };
        Column { sign, ring, light, ..Column::new(plain, zones.big) }.draw(picture, x, high);
        if self == Item::Before {
            // The sign of the next page, turned round.
            let (left, top) = (x + 19, picture.height as i32 - high - 24);
            for (i, j) in (0..play.width).flat_map(|i| (0..play.height).map(move |j| (i, j))) {
                if let Some(tone) = play.tone(play.width - 1 - i, j, Paint::default()) {
                    picture.set(left + i, top + j, tone);
                }
            }
        }
    }
}

/// From the edge of the plate to its words.
const MARGIN: i32 = 10;

/// Where the page lies.
struct Plan {
    /// The middle of the head, and the top of its letters.
    head: (i32, i32),
    /// The scene with its line around it, and the words below.
    scene: column::Place,
    words: column::Place,
    /// From the top of the words to the name, and to the text.
    rows: [i32; 2],
}

impl Plan {
    fn of(zones: &Zones) -> Self {
        let Zones { width, height, top, bottom, upright, .. } = *zones;
        // Lying, one column stands to the left of the page and two to the right.
        let (middle, head, side) = if upright {
            (width / 2, top + 4, width - 8)
        } else {
            ((width - column::WIDTH) / 2, 4, width - 3 * column::WIDTH - 20)
        };
        let side = side.min(304);
        // As high as the longest page needs, so nothing jumps from page to page.
        let rows = PAGES.iter().map(|page| text::rows(page.text, side - 2 * MARGIN)).max().unwrap_or(0);
        let (first, below) = if upright { (36, 0) } else { (33, 5) };
        let words = first + rows * text::line_height(false) + below;
        let y = head + if upright { 30 } else { 22 };
        let low = if upright { Item::Next.place(zones)[1] } else { height - bottom.max(48) };
        let scene = (side * 4 / 5).min(low - y - words);
        let x = middle - side / 2;
        Self {
            head: (middle, head),
            scene: [x, y, side, scene + 1],
            words: [x, y + scene, side, words],
            rows: [9, first],
        }
    }
}

/// So many points of the system to the side turn the page.
const ASIDE: f32 = 24.;

struct Finger {
    id: u32,
    from: (i32, i32),
    /// The column it came down on.
    on: Option<Item>,
}

#[derive(Default)]
pub(crate) struct Guide {
    /// None: the newest page.
    page: Option<usize>,
    /// The scene of a page, by its number.
    shown: Option<(usize, Shown)>,
    finger: Option<Finger>,
    go: Option<Go>,
    /// Every page is there, whatever was met: for the scene.
    all: bool,
}

impl Guide {
    fn pages(&self, shared: &Shared) -> Vec<usize> {
        if self.all { (0..PAGES.len()).collect() } else { met(&shared.save) }
    }

    fn page(&self, shared: &Shared) -> usize {
        let newest = || self.pages(shared).into_iter().min_by_key(|page| Reverse(PAGES[*page].from[0]));
        self.page.or_else(newest).unwrap_or(0)
    }

    /// "7 of 8".
    fn count(&self, shared: &Shared) -> String {
        let (pages, page) = (self.pages(shared), self.page(shared));
        format!("{} of {}", pages.iter().filter(|other| **other <= page).count(), pages.len())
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
        let page = &PAGES[self.page(shared)];
        picture.tones.fill(Tone::Glacier);
        text::centred(picture, "Guide", plan.head.0, plan.head.1, true, Tone::Night);
        plate::plate(picture, plan.scene);
        if let Some((_, shown)) = &self.shown {
            shown.draw(picture);
        }
        plate::plate(picture, plan.words);
        let ([x, y, width, _], [name, first]) = (plan.words, plan.rows);
        text::line(picture, page.name, x + MARGIN, y + name, true, Tone::Night);
        let count = self.count(shared);
        let right = x + width - MARGIN - text::width(&count, false);
        text::line(picture, &count, right, y + name + 5, false, Tone::Night);
        text::words(picture, page.text, x + MARGIN, y + first, width - 2 * MARGIN, Tone::Night);
        let held = self.finger.as_ref().and_then(|finger| finger.on);
        for item in Item::ALL {
            item.draw(picture, zones, held == Some(item));
        }
    }
}

impl Place for Guide {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                let from = zones.pixel(x, y);
                self.finger = Some(Finger { id, from, on: Item::at(&zones, from) });
            }
            Input::Move { id, x, y } => {
                let to = zones.pixel(x, y);
                let aside = |finger: &mut Finger| {
                    let (wide, high) = (to.0 - finger.from.0, to.1 - finger.from.1);
                    let far = wide.abs() as f32 * zones.points >= ASIDE && wide.abs() > high.abs();
                    (finger.id == id && far).then_some(wide)
                };
                if let Some(wide) = self.finger.as_mut().and_then(aside) {
                    self.finger = None;
                    self.tap(shared, if wide < 0 { Item::Next } else { Item::Before });
                }
            }
            Input::Release { id, x, y } => {
                let finger = self.finger.take_if(|finger| finger.id == id);
                let on = finger.and_then(|finger| finger.on);
                if let Some(item) = on.filter(|_| on == Item::at(&zones, zones.pixel(x, y))) {
                    self.tap(shared, item);
                }
            }
            Input::Cancel { id } => {
                self.finger.take_if(|finger| finger.id == id);
            }
            Input::Key(Key::Back) => self.tap(shared, Item::Back),
            Input::Key(Key::Left) => self.tap(shared, Item::Before),
            Input::Key(Key::Right | Key::Accept) => self.tap(shared, Item::Next),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let zones = Zones::new(&shared.screen);
        let (plan, page) = (Plan::of(&zones), self.page(shared));
        if self.shown.as_ref().is_none_or(|(of, _)| *of != page) {
            self.shown = Some((page, Shown::page(page)));
        }
        let (mut fresh, mut next) = (shared.stale, None);
        if let Some((_, shown)) = &mut self.shown {
            let [x, y, width, height] = plan.scene;
            // Lying, it goes on behind the words: so what stands above the middle is not cut off.
            let behind = if zones.upright { 0 } else { height / 5 };
            let place = [x + 1, y + 1, width - 2, height - 2 + behind];
            fresh |= shown.step(seconds, place, shared.still);
            next = shown.next();
        }
        if fresh {
            self.draw(shared, &zones, &plan, picture);
        }
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        let name = |item| match item {
            Item::Back => "Back",
            Item::Before => "Page before",
            Item::Next => "Next page",
        };
        let control = |item: Item| Control { name: name(item).into(), place: item.place(&zones), on: true };
        Item::ALL.map(control).into()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let page = &PAGES[self.page(shared)];
        vec!["Guide".into(), format!("{}, {}", page.name, self.count(shared)), page.text.into()]
    }
}

pub(crate) const SCENES: &[Scene] = &[("guide", || Box::new(Guide { all: true, ..Guide::default() }))];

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
        let phone = Screen { density: 3., covered: [47., 0., 34., 0.], ..screen(1170, 2532) };
        for screen in [PHONE, DESKTOP, phone, screen(640, 1136), screen(1640, 2360)] {
            let zones = Zones::new(&screen);
            assert!(!screen.eq(&PHONE) || (zones.width, zones.height) == (260, 563));
            assert!(!screen.eq(&DESKTOP) || (zones.width, zones.height) == (480, 300));
            let plan = Plan::of(&zones);
            let ([x, y, width, height], [_, first]) = (plan.words, plan.rows);
            let room = width - 2 * MARGIN;
            for page in &PAGES {
                let rows = text::rows(page.text, room);
                assert!(rows <= 4, "{}: {rows} rows at {screen:?}", page.name);
                assert!(first + rows * text::line_height(false) <= height);
                let named = text::width(page.name, true) + 8 + text::width("8 of 8", false);
                assert!(named <= room, "{}", page.name);
            }
            assert!(plan.scene[3] > 102, "the scene is too low at {screen:?}");
            for item in Item::ALL {
                let [left, top, wide, _] = item.place(&zones);
                assert!(top >= y + height || left >= x + width || left + wide <= x, "{screen:?}");
            }
        }
    }

    #[test]
    fn the_numbers_are_those_of_the_rules() {
        let numbers = |name: &str| -> Vec<i32> {
            let page = PAGES.iter().find(|page| page.name == name).unwrap();
            page.text.split(|c: char| !c.is_ascii_digit()).filter_map(|word| word.parse().ok()).collect()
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
        let goal = Goal::Land { percent: 60, turns: 3 };
        let usual = planets().iter().filter(|planet| planet.first.goal == goal);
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
            ("best 31 100\nbest 32 90\nheard start33\n", "Bases", "6 of 7"),
            ("heard start32 start33 start40\n", "Towers", "7 of 8"),
            ("heard start32 start33 start44\n", "Towers", "7 of 8"),
        ] {
            let (guide, shared) = begin(saved);
            assert_eq!(guide.said(&shared)[1], format!("{newest}, {count}"));
        }
    }

    #[test]
    fn columns_keys_and_a_finger_turn_the_page() {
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
        crate::place::touch(&mut guide, &mut shared, 2);
        assert_eq!(guide.said(&shared)[1], "Land, 1 of 4");
        crate::place::touch(&mut guide, &mut shared, 1);
        assert_eq!(guide.said(&shared)[1], "Win and lose, 4 of 4");
        guide.input(&mut shared, Input::Key(Key::Back));
        assert_eq!(guide.go, Some(Go::Back));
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
