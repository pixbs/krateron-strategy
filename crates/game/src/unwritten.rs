//! The solar systems that nobody has written yet, for tests and pictures: no player ever gets there. Their planets are
//! those of today under other numbers.

use rules::Star::{self, Hole, Sun, Two};
use rules::{Cloud, Galaxy, Level, Map, clouds, galaxies, planets};

/// What burns in it, how large, and how many planets it has.
type System = (&'static str, Star, u32, u32);

/// Each galaxy with its solar systems.
const CLOUDS: [(&str, [System; 6]); 3] = [
    (
        "lost",
        [
            ("jet", Sun, 12, 5),
            ("slate", Two, 10, 4),
            ("mica", Hole, 15, 4),
            ("pyrite", Sun, 17, 5),
            ("pumice", Two, 10, 4),
            ("onyx", Hole, 15, 5),
        ],
    ),
    (
        "swapped",
        [
            ("salt", Sun, 17, 4),
            ("chalk", Sun, 12, 4),
            ("opal", Two, 10, 5),
            ("jasper", Two, 10, 4),
            ("gneiss", Sun, 17, 5),
            ("quartz", Hole, 15, 5),
        ],
    ),
    (
        "far",
        [
            ("marble", Sun, 21, 5),
            ("clay", Sun, 17, 4),
            ("agate", Hole, 15, 5),
            ("coral", Two, 10, 4),
            ("garnet", Two, 10, 4),
            ("krateron", Sun, 23, 5),
        ],
    ),
];

/// This thread has the whole map of 2.0 from now on: what is written as it is, the rest made up.
pub fn take_whole_map() {
    let home = clouds()[0].galaxies.clone();
    let count = galaxies()[home.clone()].iter().map(|galaxy| galaxy.planets.len()).sum();
    let mut map = Map {
        clouds: vec![clouds()[0].clone()],
        galaxies: galaxies()[home].into(),
        planets: planets()[..count].into(),
    };
    let drawn = map.galaxies.clone();
    for (cloud, systems) in CLOUDS {
        let begins = map.galaxies.len();
        for (place, (id, star, radius, count)) in systems.into_iter().enumerate() {
            let own =
                |from: usize, to: usize| map.galaxies[from..to].iter().map(|one| one.id.clone()).collect();
            let (needs, after) = match place {
                0 => (1, own(begins - 1, begins)),
                5 => (3, own(begins + 1, begins + 5)),
                _ => (1, own(begins, begins + 1)),
            };
            if let Some(written) = galaxies().iter().find(|galaxy| galaxy.id == id) {
                map.galaxies.push(Galaxy { needs, after, ..written.clone() });
                let is_own = |planet: &&Level| written.planets.contains(&planet.id);
                map.planets.extend(planets().iter().filter(is_own).cloned());
                continue;
            }
            // Behind all numbers that are given.
            let first = 900 + map.planets.len() as u32;
            let ids: Vec<u32> = (first..first + count).collect();
            let like = &drawn[map.galaxies.len() % drawn.len()].planets;
            for (i, &id) in ids.iter().enumerate() {
                let level = planets().iter().find(|planet| planet.id == like[i % like.len()]);
                let after = match i {
                    0 => Vec::new(),
                    _ if i + 1 == ids.len() => ids[1..i].into(),
                    _ => vec![ids[0]],
                };
                let other = |level: &Level| Level {
                    id,
                    after: after.clone(),
                    gives: None,
                    says: Vec::new(),
                    was: None,
                    ..level.clone()
                };
                let level = level.expect("a galaxy has its planets");
                let hard = level.hard.as_deref().map(|hard| Box::new(other(hard)));
                map.planets.push(Level { hard, ..other(level) });
            }
            map.galaxies.push(Galaxy { id: id.into(), needs, after, star: (star, radius), planets: ids });
        }
        map.clouds.push(Cloud { id: cloud.into(), galaxies: begins..map.galaxies.len() });
    }
    rules::take_map(map);
}

/// On a thread of its own: no other test gets this map.
#[cfg(test)]
pub(crate) fn on_whole_map(test: fn()) {
    let run = move || {
        take_whole_map();
        test();
    };
    std::thread::spawn(run).join().expect("the test holds");
}
