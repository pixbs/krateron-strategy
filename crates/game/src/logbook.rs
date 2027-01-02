//! The logbook: whom one has met, the peoples, and how many planets are won. Nothing in it can be lost.

use kit::column::Place as Area;
use kit::plate::{self, FREE};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, character, text};
use planet::build::world::Race;
use rules::{Cloud, Figure, Level, Mood, clouds, galaxies, planets};

use crate::guide::{Item, Turning, was_on};
use crate::place::{Frame, Go, Place, Shared};
use crate::play::figure::{self, Portrait};
use crate::play::hud::Zones;
use crate::save::Save;
use crate::scenes::Scene;
use crate::score::WARES;
use crate::settings::with;
use crate::space::{Camera, draw_stars, within};
use crate::store::{Scenery, Shelf, shelves};
use crate::story;
use crate::words::{self, word};
use crate::{Control, Input, Sound};

/// Pictures a second of the star, the night and who stands there.
const BEAT: f64 = 12.;
/// So much of a figure is seen above its plate. The rest is its lower edge.
const ABOVE: i32 = 226;
/// From the edge of the plate to the picture of a people.
const FRAME: i32 = 5;
/// From one galaxy to the next on the last page: its name, the planets below it, and what is free.
const GALAXY: i32 = 28;
/// Free between two solar systems in the row of the planets.
const APART: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Figure(Figure),
    /// By its place in the store.
    People(usize),
    Planets,
}

/// Who speaks on the map, in the order in which one meets them. The officer at a counter is the officer.
fn figures() -> Vec<Figure> {
    let mut all = Vec::new();
    for say in planets().iter().flat_map(|planet| &planet.says) {
        if say.who != Figure::Ticket && !all.contains(&say.who) {
            all.push(say.who);
        }
    }
    all
}

/// Whether the player was on a planet on which he speaks.
fn has_met(save: &Save, who: Figure) -> bool {
    let speaks = |planet: &&Level| planet.says.iter().any(|say| say.who == who);
    planets().iter().filter(speaks).any(|planet| was_on(save, planet.id))
}

/// What somebody says: at first, and behind it once a galaxy is won, by its `Galaxy::id`.
fn lines(who: Figure) -> Vec<(&'static str, &'static str)> {
    match who {
        Figure::Ring => vec![
            ("", word!("logbook.ring.1")),
            ("tuff", word!("logbook.ring.2")),
            ("obsidian", word!("logbook.ring.3")),
            ("granite", word!("logbook.ring.4")),
        ],
        Figure::Hood => vec![
            ("", word!("logbook.hood.1")),
            ("obsidian", word!("logbook.hood.2")),
            ("granite", word!("logbook.hood.3")),
        ],
        Figure::Machine => vec![("", word!("logbook.machine.1")), ("galena", word!("logbook.machine.2"))],
        Figure::Officer | Figure::Ticket => {
            vec![("", word!("logbook.officer.1")), ("amber", word!("logbook.officer.2"))]
        }
        Figure::Lady => vec![("", word!("logbook.lady.1")), ("flint", word!("logbook.lady.2"))],
        Figure::Commander => {
            vec![("", word!("logbook.commander.1")), ("granite", word!("logbook.commander.2"))]
        }
        Figure::Siren => vec![("", word!("logbook.siren.1"))],
        Figure::Lamp => vec![("", word!("logbook.lamp.1")), ("jet", word!("logbook.lamp.2"))],
        Figure::Pilot => vec![("", word!("logbook.pilot.1"))],
        Figure::Knight => vec![("", word!("logbook.knight.1"))],
        Figure::Kettle => vec![("", word!("logbook.kettle.1"))],
        Figure::Level => vec![("", word!("logbook.level.1"))],
        Figure::Needle => vec![("", word!("logbook.needle.1"))],
        Figure::Bellows => vec![("", word!("logbook.bellows.1"))],
        Figure::Cage => vec![("", word!("logbook.cage.1"))],
        Figure::Plug => vec![("", word!("logbook.plug.1")), ("coral", word!("logbook.plug.2"))],
        Figure::Other => vec![("", word!("logbook.other.1"))],
    }
}

/// What he says now: the last line whose galaxy is won.
fn line(save: &Save, who: Figure) -> &'static str {
    let is_won =
        |id: &str| galaxies().iter().any(|galaxy| galaxy.id == id && save.has_won_number(galaxy.last()));
    let now = lines(who).into_iter().rfind(|(id, _)| id.is_empty() || is_won(id));
    now.map_or("", |(_, line)| line)
}

/// The peoples in the order of the store. The shelf with the colours belongs to nobody, and that of the end to all.
fn peoples() -> Vec<Shelf> {
    let is_people = |shelf: &Shelf| !shelf.galaxy.is_empty() && shelf.race() != Race::Every;
    shelves(&WARES).into_iter().filter(is_people).collect()
}

/// Whether the player was on a planet of its galaxy.
fn has_seen(save: &Save, people: &Shelf) -> bool {
    let galaxy = galaxies().iter().find(|galaxy| galaxy.id == people.galaxy);
    galaxy.is_some_and(|galaxy| galaxy.planets.iter().any(|id| was_on(save, *id)))
}

/// One sentence about a people.
fn sentence(race: Race) -> &'static str {
    match race {
        Race::Basalt | Race::Every => word!("logbook.basalt"),
        Race::Keep => word!("logbook.keep"),
        Race::Saucer => word!("logbook.saucer"),
        Race::Tether => word!("logbook.tether"),
        Race::Shell => word!("logbook.shell"),
        Race::Fortress => word!("logbook.fortress"),
    }
}

/// The galaxies one knows of, each with its solar systems: which of their planets are won.
fn won(save: &Save) -> Vec<(&'static str, Vec<Vec<bool>>)> {
    let is_there =
        |cloud: &&Cloud| within(cloud.galaxies.start).any(|planet| save.is_open(&planets()[planet]));
    let system = |galaxy| within(galaxy).map(|planet| save.has_won(&planets()[planet])).collect();
    let told = |cloud: &'static Cloud| (story::cloud(cloud), cloud.galaxies.clone().map(system).collect());
    clouds().iter().filter(is_there).map(told).collect()
}

/// How many of the planets of a galaxy are won, and how many it has.
fn count(systems: &[Vec<bool>]) -> [usize; 2] {
    let all = || systems.iter().flatten();
    [all().filter(|won| **won).count(), all().count()]
}

/// How many are won, and the room that is left for the dots: "7 of 21" beside the name, or where that is too long "7/21"
/// behind them.
fn counted(name: &str, [won, all]: [usize; 2], room: i32) -> (String, i32) {
    let told = word!("guide.page", page = won, all = all);
    if text::width(name, false) + 8 + text::width(&told, false) <= room {
        return (told, room);
    }
    let told = format!("{won}/{all}");
    let left = room - 8 - text::width(&told, false);
    (told, left)
}

/// From planet to planet in the row of a galaxy, so that all of them fit.
fn step(systems: &[Vec<bool>], room: i32) -> i32 {
    let [_, all] = count(systems);
    ((room + 1 - APART * (systems.len() as i32 - 1)) / all as i32).min(8)
}

/// Where all stands on a page.
struct Plan {
    /// The middle of the head, and the top of its letters. Lying, the page has all the height.
    head: Option<[i32; 2]>,
    plate: Area,
    /// The picture in the plate, and the top of the words below it.
    picture: Area,
    words: i32,
    /// The upper left corner of a figure behind the plate.
    figure: [i32; 2],
}

impl Plan {
    /// `galaxies`: how many the last page tells of.
    fn of(zones: &Zones, page: Page, galaxies: usize) -> Self {
        let Zones { width, height, top, upright, .. } = *zones;
        let keys = Item::ALL.map(|item| item.place(zones));
        let left = keys.iter().map(|[x, ..]| *x).min().unwrap_or(width);
        let above = keys.iter().map(|[_, y, ..]| *y).min().unwrap_or(height);
        let is_figure = !matches!(page, Page::People(_));
        // As high as the longest words need, so nothing jumps from page to page.
        let high = |wide| all().into_iter().map(|words| plate::height(words, wide)).max().unwrap_or(0);
        let x = match is_figure && !upright {
            true => character::WIDTH - 20,
            false => 12,
        };
        let wide = if upright { width - 2 * x } else { left - 8 - x };
        let (first, last) = if upright { (top + 34, above - 8) } else { (12, height - 12.max(zones.bottom)) };
        let high = match page {
            Page::Planets => plate::height("", wide) + galaxies as i32 * GALAXY,
            _ => high(wide),
        };
        let plate = match () {
            () if is_figure && upright => [x, last - high, wide, high],
            () if is_figure => [x, (height - high) / 2, wide, high],
            () => {
                let most = high + FRAME + wide * 6 / 5;
                [x, first, wide, (last - first).min(if upright { most } else { i32::MAX })]
            }
        };
        let words = plate[1] + plate[3] - high;
        let figure = if upright {
            // At the edge as in a talk: some drawings end there.
            [-figure::OVER, (plate[1] - ABOVE).max(first - 4)]
        } else {
            [0, height - character::HEIGHT]
        };
        Self {
            head: upright.then_some([width / 2, top + 9]),
            plate,
            picture: [x + FRAME, plate[1] + FRAME, wide - 2 * FRAME, words - plate[1] - FRAME],
            words,
            figure,
        }
    }
}

/// Every text that can stand on a plate here.
fn all() -> Vec<&'static str> {
    let figures = figures().into_iter().flat_map(lines).map(|(_, line)| line);
    let peoples = peoples().into_iter().map(|shelf| sentence(shelf.race()));
    figures.chain(peoples).chain([word!("logbook.nobody"), word!("logbook.nowhere")]).collect()
}

#[derive(Default)]
pub(crate) struct Logbook {
    /// Which of [`Logbook::pages`].
    page: usize,
    turning: Turning,
    who: Portrait,
    /// The land of a people, by its place in the store.
    scenery: Option<(usize, Scenery)>,
    go: Option<Go>,
    /// Seconds since it was opened.
    time: f64,
}

impl Logbook {
    fn pages() -> Vec<Page> {
        let figures = figures().into_iter().map(Page::Figure);
        figures.chain((0..peoples().len()).map(Page::People)).chain([Page::Planets]).collect()
    }

    /// A name, None for what one has not met, and words.
    fn told(save: &Save, page: Page) -> (Option<&'static str>, &'static str) {
        match page {
            Page::Figure(who) if has_met(save, who) => (Some(figure::name(who)), line(save, who)),
            Page::Figure(_) => (None, word!("logbook.nobody")),
            Page::People(race) => {
                let shelf = &peoples()[race];
                match has_seen(save, shelf) {
                    true => (Some(shelf.name()), sentence(shelf.race())),
                    false => (None, word!("logbook.nowhere")),
                }
            }
            Page::Planets => (Some(word!("logbook.planets")), ""),
        }
    }

    /// "7 of 13".
    fn count(&self) -> String {
        word!("guide.page", page = self.page + 1, all = Self::pages().len())
    }

    fn draw(&mut self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        let page = Self::pages()[self.page];
        let (galaxies, (name, words)) = (won(&shared.save), Self::told(&shared.save, page));
        let plan = Plan::of(zones, page, galaxies.len());
        let time = (!shared.still).then_some(self.time);
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        // Ring keeps the count of the planets.
        let who = match page {
            Page::Figure(who) => Some(who),
            Page::Planets => Some(Figure::Ring),
            Page::People(_) => None,
        };
        if let Some(who) = who {
            let night = picture.clone();
            self.who.draw(picture, plan.figure, who, name.map(|_| Mood::Calm), time);
            // He ends behind the plate, also where it is lower than he is.
            if zones.upright {
                let below = (plan.plate[1] + plan.plate[3]) as usize * picture.width;
                picture.tones[below..].copy_from_slice(&night.tones[below..]);
            }
        }
        if let Some([x, y]) = plan.head {
            text::centred(picture, word!("logbook.title"), x, y, true, Tone::Snow);
        }
        let [_, y, _, high] = plan.plate;
        // Before a figure it goes from edge to edge, as the sheet of a talk: nothing of him stands beside it.
        let sheet = [-plate::FREE, y, zones.width + 2 * plate::FREE, high];
        let is_sheet = zones.upright && who.is_some();
        plate::bare(picture, if is_sheet { sheet } else { plan.plate });
        if let Page::People(race) = page {
            self.draw_people(picture, plan.picture, race, name.is_some(), time);
        }
        let ([x, _, wide, _], y) = (plan.plate, plan.words + FREE);
        let (left, count) = (x + FREE, self.count());
        text::line(picture, name.unwrap_or("?"), left, y, false, Tone::Night);
        // Above the counts of the planets it would read as one of them.
        if page != Page::Planets {
            text::line(picture, &count, x + wide - FREE - text::width(&count, false), y, false, Tone::Shade);
        }
        text::words(picture, words, left, y + text::line_height(false), wide - 2 * FREE, Tone::Shade);
        if page == Page::Planets {
            for ((galaxy, systems), i) in galaxies.iter().zip(1..) {
                draw_galaxy(picture, galaxy, systems, [left, y - FREE + i * GALAXY], wide - 2 * FREE);
            }
        }
        self.turning.draw(picture, zones, self.time * 1000.);
    }

    /// Its base and its units on the planet it comes from. Before one was there: night, and a question mark.
    fn draw_people(
        &mut self,
        picture: &mut Picture,
        place: Area,
        race: usize,
        seen: bool,
        time: Option<f64>,
    ) {
        let [x, y, wide, high] = place;
        if !seen {
            picture.fill(x, y, wide, high, Tone::Night);
            let sign = Sheet::SignsBig.sprite("guide").expect("the file has this sprite");
            let ink = Paint { ink: Some(Tone::Shade), ..Paint::default() };
            return sign.draw(picture, x + (wide - sign.width) / 2, y + (high - sign.height) / 2, ink);
        }
        let shelf = &peoples()[race];
        let old = self.scenery.take_if(|(of, _)| *of == race);
        let new = || (race, Scenery::new(shelf.look(), shelf.home()));
        let (_, scenery) = self.scenery.insert(old.unwrap_or_else(new));
        scenery.draw(picture, place, 1, time);
    }
}

/// The name of a galaxy, how many of its planets are won, and a dot for each, apart by solar system.
fn draw_galaxy(picture: &mut Picture, name: &str, systems: &[Vec<bool>], [left, y]: [i32; 2], room: i32) {
    let (told, dots) = counted(name, count(systems), room);
    let low = y + if dots < room { text::line_height(false) } else { 0 };
    text::line(picture, name, left, y, false, Tone::Night);
    text::line(picture, &told, left + room - text::width(&told, false), low, false, Tone::Shade);
    let (step, mut x) = (step(systems, dots), left);
    for system in systems {
        for won in system {
            let (dot, tone) = (step - 1, if *won { Tone::Red } else { Tone::Glacier });
            plate::cut(picture, [x, y + text::line_height(false), dot, dot], tone, (dot + 1) / 3);
            x += step;
        }
        x += APART;
    }
}

impl Place for Logbook {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let Some(item) = self.turning.input(&Zones::new(&shared.screen), input) else { return };
        shared.output.sounds.push(Sound::Tap);
        let many = Self::pages().len();
        // After the last page comes the first.
        match item {
            Item::Back => self.go = Some(Go::Back),
            Item::Before => self.page = (self.page + many - 1) % many,
            Item::Next => self.page = (self.page + 1) % many,
        }
        shared.stale = true;
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let beat = (self.time * BEAT) as u64;
        self.time += if shared.still { 0. } else { seconds };
        let fresh = shared.stale || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let next = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        Turning::controls(&Zones::new(&shared.screen))
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let page = Self::pages()[self.page];
        let (name, words) = Self::told(&shared.save, page);
        let name = words::commas(&[name.unwrap_or_default(), &self.count()]);
        let mut said = vec![word!("logbook.title").into(), name];
        match page {
            Page::Planets => said.extend(won(&shared.save).iter().map(|(galaxy, systems)| {
                let [won, all] = count(systems);
                words::commas(&[*galaxy, &word!("progress.line", won = won, all = all)])
            })),
            _ => said.push(words.into()),
        }
        said
    }
}

/// A scene: this page after so many planets.
fn shown(won: usize, page: usize) -> Box<dyn Place> {
    with(Box::new(Logbook { page, ..Logbook::default() }), move |save| *save = crate::map::shown(won, 0).save)
}

pub(crate) const SCENES: &[Scene] = &[
    ("logbook", || shown(1, 0)),
    ("logbook-dark", || shown(1, 1)),
    ("logbook-hood", || shown(7, 1)),
    ("logbook-lady", || shown(planets().len(), 4)),
    ("logbook-people", || shown(planets().len(), 8)),
    ("logbook-people-dark", || shown(1, 8)),
    ("logbook-planets", || shown(7, Logbook::pages().len() - 1)),
    ("logbook-planets-1", || shown(1, Logbook::pages().len() - 1)),
    ("logbook-planets-all", || shown(planets().len(), Logbook::pages().len() - 1)),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Key, Screen};

    fn after(saved: &str) -> Save {
        Shared::new(Some(saved)).save
    }

    /// Who was met says what fits, and the others have no name.
    #[test]
    fn who_was_met_has_a_name_and_a_line_of_now() {
        let told = |save: &Save, who| Logbook::told(save, Page::Figure(who));
        let new = after("");
        assert_eq!(told(&new, Figure::Ring).1, word!("logbook.ring.1"));
        assert_eq!(told(&new, Figure::Hood), (None, word!("logbook.nobody")));
        let met = after("best 31 100\nbest 32 90\nbest 33 90\nheard start47\n");
        assert_eq!(told(&met, Figure::Ring).1, word!("logbook.ring.2"));
        assert_eq!(told(&met, Figure::Hood), (Some("Hood"), word!("logbook.hood.1")));
        assert_eq!(told(&met, Figure::Lady).0, None);
        let all = crate::map::shown(planets().len(), 0).save;
        for page in Logbook::pages() {
            assert!(Logbook::told(&all, page).0.is_some(), "{page:?}");
            assert_eq!(
                Logbook::told(&new, page).0.is_some(),
                matches!(page, Page::Figure(Figure::Ring) | Page::People(0) | Page::Planets)
            );
        }
        assert_eq!(told(&all, Figure::Hood).1, word!("logbook.hood.3"));
    }

    /// Everybody who speaks on the map has a line for the first meeting, and the others wait for a galaxy of the map.
    #[test]
    fn everybody_on_the_map_has_his_lines() {
        for who in figures() {
            assert!(lines(who).first().is_some_and(|(id, _)| id.is_empty()), "{who} needs `logbook.{who}.1`");
        }
        for (id, _) in figures().into_iter().flat_map(lines).filter(|(id, _)| !id.is_empty()) {
            assert!(galaxies().iter().any(|galaxy| galaxy.id == id), "{id}");
        }
    }

    #[test]
    fn every_text_fits_its_plate_and_the_plate_its_screen() {
        let screen = |width, height, density, covered| Screen { width, height, density, covered };
        crate::words::in_each(|| {
            for screen in [
                screen(780, 1688, 2., [47., 0., 34., 0.]),
                screen(1688, 780, 2., [0., 47., 21., 47.]),
                screen(1170, 1490, 2., [0.; 4]),
                screen(520, 740, 2., [0.; 4]),
                screen(1640, 2360, 2., [24., 0., 20., 0.]),
                screen(1440, 900, 1., [0.; 4]),
            ] {
                let zones = Zones::new(&screen);
                for page in Logbook::pages() {
                    let plan = Plan::of(&zones, page, clouds().len());
                    let [x, y, wide, high] = plan.plate;
                    assert!(x >= 0 && y >= zones.top && x + wide <= zones.width, "{screen:?} {page:?}");
                    for item in Item::ALL {
                        let [left, top, ..] = item.place(&zones);
                        assert!(y + high <= top || x + wide <= left, "{screen:?} {page:?} {item:?}");
                    }
                    if let Page::People(_) = page {
                        assert!(plan.picture[3] >= 90, "{screen:?}: {:?}", plan.picture);
                    }
                    let room = wide - 2 * FREE;
                    let here = won(&crate::map::shown(planets().len(), 0).save);
                    // Also those that are not on the map yet, with as many planets as a galaxy can have.
                    let names = ["cloud.home", "cloud.lost", "cloud.swapped", "cloud.far"].map(story::line);
                    let largest = names.map(|name| (name, vec![vec![true; 5]; 6]));
                    for (galaxy, systems) in here.into_iter().chain(largest) {
                        let (told, dots) = counted(galaxy, count(&systems), room);
                        let step = step(&systems, dots);
                        assert!(text::width(galaxy, false) <= room, "{screen:?}: {galaxy}");
                        assert!(step >= 3, "{screen:?}: {galaxy}, {told}, {step}");
                    }
                    for words in all() {
                        assert!(text::rows(words, wide - 2 * FREE) <= 4, "{screen:?}: {words}");
                    }
                }
            }
        });
    }

    /// A galaxy is there once the map shows it, and its planets count as the map counts them.
    #[test]
    fn the_last_page_counts_the_planets_of_the_galaxies_one_knows() {
        let home = clouds()[0].galaxies.clone().flat_map(within).count();
        let told = |save: &Save| won(save).iter().map(|(_, systems)| count(systems)).collect::<Vec<_>>();
        assert_eq!(told(&after("")), [[0, home]]);
        assert_eq!(told(&crate::map::shown(7, 0).save), [[7, home]]);
        assert_eq!(told(&crate::map::shown(planets().len(), 0).save).len(), clouds().len());
    }

    /// From the pause of the map, round all pages, and back to it.
    #[test]
    fn it_opens_from_the_pause_of_the_map_and_leads_back() {
        let mut game = Game::scene("pause-map").unwrap();
        game.input(Input::Still(true));
        game.frame(0.);
        let (before, at) =
            (game.said(), game.controls().iter().position(|control| control.name == "Logbook"));
        game.input(Input::Control(at.expect("it has a key")));
        game.frame(0.);
        game.frame(0.);
        let all = Logbook::pages().len();
        assert!(game.said().starts_with(&format!("Logbook\nRing, 1 of {all}\n")), "{}", game.said());
        game.input(Input::Key(Key::Left));
        let last = format!("Logbook\nPlanets, {all} of {all}\nHome, ");
        assert!(game.said().starts_with(&last), "{}", game.said());
        game.input(Input::Key(Key::Right));
        game.input(Input::Key(Key::Back));
        game.frame(0.);
        game.frame(0.);
        assert_eq!(game.said(), before);
    }
}
