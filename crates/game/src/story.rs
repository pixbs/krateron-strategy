//! What the galaxies and planets are called and what is said on them: `words/en`, one file for each galaxy. The levels say who speaks,
//! and when.

use planet::build::world::Race;
use rules::{Cloud, Cover, Figure, Free, Galaxy, Level, Mood, Say, Side, galaxies, sky};

use crate::play::line;
use crate::tabs;
use crate::week;
use crate::words::{self, Value, word};

/// One plate of words, and who says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Page {
    pub moment: String,
    pub who: Figure,
    pub mood: Mood,
    /// What of a rival he speaks of, if it is that.
    pub about: Option<Cover>,
    pub words: String,
}

impl Page {
    /// Ring says on a new device that the progress of the player is here: the star leads to it, Skip plays on.
    pub fn news(won: usize, all: usize) -> Self {
        let words = word!("progress.ring", won = won, all = all);
        Self { moment: NEWS.into(), who: Figure::GUIDE, mood: Mood::Glad, about: None, words }
    }

    pub fn is_news(&self) -> bool {
        self.moment == NEWS
    }
}

/// No planet writes this one.
const NEWS: &str = "news";

pub(crate) fn planet(id: u32) -> &'static str {
    let name = match sky::Place::of(id) {
        Some(place) => format!("sky.{}.name.{}", place.wish().id, place.name()),
        None => format!("planet.{id}"),
    };
    words::seen(&name).unwrap_or_default()
}

/// What the player calls a galaxy.
pub(crate) fn cloud(cloud: &Cloud) -> &'static str {
    let name = match sky::of_cloud(&cloud.id) {
        Some(galaxy) => format!("sky.galaxy.{}", sky::theme(galaxy)),
        None => format!("cloud.{}", cloud.id),
    };
    words::seen(&name).unwrap_or_default()
}

/// What he calls a solar system.
pub(crate) fn galaxy(galaxy: &'static Galaxy) -> &'static str {
    let name = match sky::name_of(&galaxy.id) {
        Some(at) => format!("sky.sun.{}", at + 1),
        None => format!("galaxy.{}", galaxy.id),
    };
    words::seen(&name).unwrap_or(&galaxy.id)
}

/// The name in the file under which a planet has its card and what is said on it.
fn of(level: &Level) -> String {
    sky::Place::of(level.id)
        .map_or_else(|| format!("planet.{}", level.id), |place| format!("sky.{}", place.wish().id))
}

/// One line by its name in the file, for the scenes.
pub(crate) fn line(name: &str) -> &'static str {
    words::seen(name).expect("the story has it")
}

/// What a level is called. A free planet has only its number, and that of the week is shown nowhere.
pub fn name(level: &Level) -> String {
    match (Free::of(level.id), week::of(level.id)) {
        (Some(free), _) => tabs::name(free),
        (_, Some(_)) => word!("week.name").into(),
        _ => planet(level.id).into(),
    }
}

/// Whether the player's buildings were bought: the lady has other words for them, `bought=1`.
fn bought(own: Race) -> (&'static str, Value) {
    ("bought", u32::from(own != Race::Basalt).into())
}

/// What the map says of a planet, to a player with these buildings. `|` breaks the line.
pub(crate) fn card(level: &Level, own: Race) -> String {
    words::told(&format!("{}.card", of(level)), &[bought(own)]).unwrap_or_default()
}

/// What the map says of a planet that was won, by who lives there: as long as a card, so no name stands before it.
/// None: its card stays.
pub(crate) fn visit(level: &Level, own: Race) -> Option<String> {
    Some(pages(level, "visit", own, Vec::new()).into_iter().next()?.words)
}

/// What is said on a level at a moment, each with its name in the file.
fn says<'a>(level: &'a Level, moment: &'a str) -> impl Iterator<Item = (String, &'a Say)> {
    let whole = galaxies().iter().find(|galaxy| galaxy.planets.contains(&level.id));
    // These two stand at the top of a galaxy and are said on all its planets.
    let of = match whole.filter(|_| matches!(moment, "begin" | "loss")) {
        Some(galaxy) => format!("galaxy.{}", galaxy.id),
        None if moment == "begin" => "sky".into(),
        None => of(level),
    };
    let says = (1..).zip(level.says.iter().filter(move |say| say.moment == moment));
    says.map(move |(at, say)| (format!("{of}.{moment}.{at}.{}", say.who), say))
}

/// What is said on a level at a moment, to a player with these buildings. A made-up level has no words: there it is
/// the name they would have.
pub(crate) fn pages(level: &Level, moment: &str, own: Race, mut given: Vec<(&str, Value)>) -> Vec<Page> {
    given.push(bought(own));
    let page = |(name, say): (String, &Say)| Page {
        moment: say.moment.clone(),
        who: say.who,
        mood: say.mood,
        about: say.about,
        words: words::told(&name, &given).unwrap_or(name),
    };
    says(level, moment).map(page).collect()
}

/// All that is said in a match on a level to a player with these buildings, by moments, as if a rival would win in two
/// turns.
pub(crate) fn all(level: &Level, own: Race) -> Vec<Page> {
    let mut moments: Vec<&str> = Vec::new();
    for say in level.says.iter().filter(|say| say.moment != "visit") {
        if !moments.contains(&say.moment.as_str()) {
            moments.push(&say.moment);
        }
    }
    let given = || vec![("who", line::side(&level.first, Side::Yellow).into()), ("turns", 2.into())];
    moments.into_iter().flat_map(|moment| pages(level, moment, own, given())).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rules::{campaign, planets};

    use super::*;

    #[test]
    fn a_level_has_all_the_words_it_wants_and_none_is_left_over() {
        let mut wanted: BTreeSet<String> =
            galaxies().iter().map(|galaxy| format!("galaxy.{}", galaxy.id)).collect();
        wanted.extend(campaign().iter().map(|level| format!("planet.{}", level.id)));
        for planet in planets() {
            wanted.extend([format!("planet.{}", planet.id), format!("planet.{}.card", planet.id)]);
            for level in [Some(planet), planet.hard.as_deref()].into_iter().flatten() {
                let names = level.says.iter().flat_map(|say| says(level, &say.moment));
                wanted.extend(names.map(|(name, _)| name));
            }
        }
        let there =
            words::names().filter(|name| ["galaxy", "planet"].contains(&name.split('.').next().unwrap()));
        assert_eq!(there.map(str::to_owned).collect::<BTreeSet<_>>(), wanted);
    }

    #[test]
    fn the_open_sky_has_all_its_words_and_none_is_left_over() {
        // All planets have had both their names after twelve galaxies.
        let clouds = (0..12).map(|galaxy| format!("sky.galaxy.{}", sky::theme(galaxy)));
        let suns = (1..=sky::NAMES).map(|name| format!("sky.sun.{name}"));
        let mut wanted: BTreeSet<String> = clouds.chain(suns).collect();
        for place in (0..12).flat_map(sky::Place::all) {
            let level = place.level();
            wanted.insert(format!("sky.{}.name.{}", place.wish().id, place.name()));
            wanted.insert(format!("{}.card", of(&level)));
            wanted.extend(
                ["begin", "start", "win"].iter().flat_map(|at| says(&level, at)).map(|(name, _)| name),
            );
            // No ground, colours or people that nobody knows, and no pair that is hard to see.
            crate::free::scenery(&level);
            let rows = card(&level, Race::Basalt);
            assert!(
                rows.split('|').count() == 2 && rows.split('|').all(|row| row.chars().count() <= 30),
                "{rows}"
            );
            assert!(all(&level, Race::Basalt).iter().all(|page| page.words.chars().count() <= 136));
        }
        let there = words::names().filter(|name| name.starts_with("sky."));
        assert_eq!(there.map(str::to_owned).collect::<BTreeSet<_>>(), wanted);
    }

    #[test]
    fn with_bought_buildings_of_any_race_the_lady_has_other_words_for_them() {
        let speaks = |own| {
            let flint = planets().iter().filter(|planet| [52, 42, 43, 45].contains(&planet.id));
            let of = |planet| {
                std::iter::once(card(planet, own)).chain(all(planet, own).into_iter().map(|page| page.words))
            };
            flint.flat_map(of).collect::<Vec<_>>()
        };
        let plain = speaks(Race::Basalt);
        assert_eq!(plain.iter().filter(|words| words.contains("olumn")).count(), 5);
        for (_, own) in Race::ALL.into_iter().filter(|(_, own)| *own != Race::Basalt) {
            let bought = speaks(own);
            assert_eq!(plain.iter().zip(&bought).filter(|(plain, bought)| plain != bought).count(), 6);
            assert!(
                !bought.iter().any(|words| words.contains("olumn") || words.contains("black")),
                "{bought:?}"
            );
        }
    }

    #[test]
    fn cards_and_what_is_said_are_short() {
        for (planet, own) in
            planets().iter().flat_map(|planet| [Race::Basalt, Race::Shell].map(|own| (planet, own)))
        {
            let visit = pages(planet, "visit", own, Vec::new());
            assert!(visit.len() <= 1, "planet {}: who lives there says one line", planet.id);
            for card in visit.into_iter().map(|page| page.words).chain([card(planet, own)]) {
                let rows: Vec<&str> = card.split('|').collect();
                assert!(rows.len() <= 2 && rows.iter().all(|row| row.chars().count() <= 30), "{rows:?}");
            }
            for Page { words, .. } in all(planet, own) {
                assert!(words.chars().count() <= 136, "{words}");
            }
        }
    }
}
