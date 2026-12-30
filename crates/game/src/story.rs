//! What the galaxies and planets are called and what is said on them: `words/en-story.txt`. The levels say who speaks,
//! and when.

use rules::{Cover, Figure, Free, Galaxy, Level, Mood, Say, Side, galaxies};

use crate::free;
use crate::play::line;
use crate::words::{self, Value};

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

pub(crate) fn planet(id: u32) -> &'static str {
    words::seen(&format!("planet.{id}")).unwrap_or_default()
}

pub(crate) fn galaxy(galaxy: &Galaxy) -> &'static str {
    words::seen(&format!("galaxy.{}", galaxy.id)).unwrap_or_default()
}

/// One line by its name in the file, for the scenes.
pub(crate) fn line(name: &str) -> &'static str {
    words::seen(name).expect("the story has it")
}

/// What a level is called. A free planet has only its number.
pub fn name(level: &Level) -> String {
    Free::of(level.id).map_or_else(|| planet(level.id).into(), free::title)
}

/// What the map says of a planet. `|` breaks the line.
pub(crate) fn card(level: &Level) -> &'static str {
    words::seen(&format!("planet.{}.card", level.id)).unwrap_or_default()
}

/// What is said on a level at a moment, each with its name in the file.
fn says<'a>(level: &'a Level, moment: &'a str) -> impl Iterator<Item = (String, &'a Say)> {
    let whole = galaxies().iter().find(|galaxy| galaxy.planets.contains(&level.id));
    // These two stand at the top of a galaxy and are said on all its planets.
    let of = match whole.filter(|_| matches!(moment, "begin" | "loss")) {
        Some(galaxy) => format!("galaxy.{}", galaxy.id),
        None => format!("planet.{}", level.id),
    };
    let says = (1..).zip(level.says.iter().filter(move |say| say.moment == moment));
    says.map(move |(at, say)| (format!("{of}.{moment}.{at}.{}", say.who), say))
}

/// What is said on a level at a moment. A made-up level has no words: there it is the name they would have.
pub(crate) fn pages(level: &Level, moment: &str, given: &[(&str, Value)]) -> Vec<Page> {
    let page = |(name, say): (String, &Say)| Page {
        moment: say.moment.clone(),
        who: say.who,
        mood: say.mood,
        about: say.about,
        words: words::told(&name, given).unwrap_or(name),
    };
    says(level, moment).map(page).collect()
}

/// All that is said on a level, by moments, as if a rival would win in two turns.
pub(crate) fn all(level: &Level) -> Vec<Page> {
    let mut moments: Vec<&str> = Vec::new();
    for say in &level.says {
        if !moments.contains(&say.moment.as_str()) {
            moments.push(&say.moment);
        }
    }
    let given = [("who", line::side(Side::Yellow).into()), ("turns", 2.into())];
    moments.into_iter().flat_map(|moment| pages(level, moment, &given)).collect()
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
    fn cards_and_what_is_said_are_short() {
        for planet in planets() {
            let rows: Vec<&str> = card(planet).split('|').collect();
            assert!(rows.len() <= 2 && rows.iter().all(|row| row.chars().count() <= 30), "{rows:?}");
            for Page { words, .. } in all(planet) {
                assert!(words.chars().count() <= 136, "{words}");
            }
        }
    }
}
