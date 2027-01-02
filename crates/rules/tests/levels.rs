use rules::*;

/// How many tiles of land a walk from the first base meets. `crosses`: also over one tile of water.
fn in_reach(state: &State, crosses: bool) -> usize {
    let mut met = vec![*state.stores.keys().next().unwrap()];
    let mut next = 0;
    while next < met.len() {
        let near = neighbours(state.n, met[next]);
        let over = near.iter().filter(|_| crosses).flat_map(|&at| neighbours(state.n, at));
        for &at in near.iter().chain(over).filter(|&&at| state.tiles[at].land) {
            if !met.contains(&at) {
                met.push(at);
            }
        }
        next += 1;
    }
    met.len()
}

#[test]
fn every_level_is_whole() {
    // Land of each level as `docs/play.md` lists it.
    let land = [6, 6, 8, 9, 7, 13, 12, 10, 16, 12, 30, 29, 81, 72, 70, 81, 100, 4, 13, 19, 10, 7, 13];
    let levels = campaign();
    assert_eq!(levels.len(), land.len());
    for ((level, land), id) in levels.iter().zip(land).zip(1..) {
        let state = start(level, 1);
        assert_eq!(level.id, id);
        let count = state.tiles.iter().filter(|t| t.land).count();
        assert_eq!(count, land, "level {id}: land");

        // Where Crossing is taught, one tile of water is no end.
        let met = in_reach(&state, state.skills.contains(&Skill::Crossing));
        assert_eq!(met, land, "level {id}: land in reach of the first base");

        for realm in realms(&state) {
            let bases = realm.tiles.iter().filter(|&&t| state.tiles[t].cover == Cover::Base).count();
            assert_eq!(bases, 1, "level {id}: bases in the realm of tile {}", realm.tiles[0]);
        }
        for (at, tile) in state.tiles.iter().enumerate() {
            let built = matches!(tile.cover, Cover::Panels | Cover::Drill);
            assert!(!built || tile.side.is_some(), "level {id}: tile {at} is built and nobody's");
        }
        if (12..=17).contains(&id) {
            // The two pips before the third are the warning that a rival wins.
            assert_eq!(state.goal, Goal::Land { percent: 60, turns: 3 }, "level {id}: goal");
        }
        // A level of the skills leaves its idea to be learnt, and lists nothing a later one teaches.
        let ideas = [Skill::Harvest, Skill::Deep, Skill::Crossing, Skill::Again];
        match id.checked_sub(20) {
            Some(at) => {
                let (idea, later) = (ideas[at as usize], &ideas[at as usize + 1..]);
                assert!(state.skills.contains(&idea), "level {id}: {idea} is not listed");
                assert!(!state.learnt[Side::Red as usize].contains(&idea), "level {id}: {idea} is learnt");
                assert!(later.iter().all(|skill| !state.skills.contains(skill)), "level {id}: a later skill");
            }
            None if id >= 18 => assert!(ideas.iter().all(|skill| !state.skills.contains(skill))),
            None => assert!(state.skills.is_empty(), "level {id}: skills"),
        }
        let useful = useful(&state);
        assert!(!useful.units.is_empty() || !useful.bases.is_empty(), "level {id}: nothing to do");
        assert_eq!(state.to_string().parse(), Ok(state));
    }
}

#[test]
fn a_mistake_names_its_line() {
    let read = |text: &str| read_levels(text).unwrap_err().to_string();
    let good = "level 1\n\n# a word\nplanet 2\nland 0-3\nred 0-1\nbase 0\n";
    assert_eq!(read_levels(good).unwrap()[0].first.stores[&0], Store { ore: 5, energy: 5 });
    let with = |line: &str| read(&format!("{good}{line}"));
    assert_eq!(with("red rank1 9"), "line 8: tile 9 is not land");
    assert_eq!(with("yellow 1"), "line 8: tile 1 has a side already");
    assert_eq!(with("land 40-42"), "line 8: `40-42`: the tiles of this planet are 0 to 41");
    assert_eq!(with("sprires 3"), "line 8: no line starts with `sprires`");
    assert_eq!(
        with("allow tanks"),
        "line 8: `tanks` is none of: unit, rank2, rank3, panels, drill, tower, high"
    );
    assert_eq!(with("rival green greedy hostility 5"), "line 1: this level has no base for Green");
    assert_eq!(with("spires 1\nred rank1 1"), "line 1: tile 1 holds a unit on spires");
    let outside = |at| format!("line 1: tile {at} holds a unit outside the land of its side");
    assert_eq!(with("red rank1 2"), outside(2));
    assert_eq!(with("blue 3\nbase 3\nblue rank1 1"), outside(1));
    assert_eq!(with("red rank1 1\nhard red rank1 2"), outside(2));
}

/// Steps from a tile to every tile.
fn steps(n: usize, from: TileId) -> Vec<usize> {
    let mut far = vec![usize::MAX; 10 * n * n + 2];
    let mut met = vec![from];
    far[from] = 0;
    let mut next = 0;
    while next < met.len() {
        for &near in neighbours(n, met[next]) {
            if far[near] == usize::MAX {
                far[near] = far[met[next]] + 1;
                met.push(near);
            }
        }
        next += 1;
    }
    far
}

/// How many degrees the farthest base lies from the point that is best between them.
fn around_the_middle(state: &State) -> f64 {
    let n = state.n;
    let corners: Vec<TileId> = (0..state.tiles.len()).filter(|&at| neighbours(n, at).len() == 5).collect();
    let far: Vec<Vec<usize>> = corners.iter().map(|&corner| steps(n, corner)).collect();
    // A tile lies between the corners of its face. The angle of two corners follows from the steps.
    let dot = |a: TileId, b: TileId| {
        let mut sum = 0.0;
        for (i, one) in far.iter().enumerate().filter(|(_, far)| far[a] < n) {
            for other in far.iter().filter(|far| far[b] < n) {
                let corner = [1.0, 0.2f64.sqrt(), -(0.2f64.sqrt()), -1.0][other[corners[i]] / n];
                sum += ((n - one[a]) * (n - other[b])) as f64 * corner;
            }
        }
        sum
    };
    let near = |a, b| dot(a, b) / (dot(a, a) * dot(b, b)).sqrt();
    let bases: Vec<TileId> = state.stores.keys().copied().collect();
    let table: Vec<Vec<f64>> = bases.iter().map(|&a| bases.iter().map(|&b| near(a, b)).collect()).collect();
    // The point goes a little toward the farthest base, again and again.
    let mut pull = vec![1.0; bases.len()];
    let mut least = 0.0;
    for _ in 0..1000 {
        let to = table.iter().map(|row| row.iter().zip(&pull).map(|(near, pull)| near * pull).sum::<f64>());
        let to: Vec<f64> = to.collect();
        let length = to.iter().zip(&pull).map(|(to, pull)| to * pull).sum::<f64>().sqrt();
        let farthest = (0..to.len()).min_by(|&a, &b| to[a].total_cmp(&to[b])).unwrap();
        least = to[farthest] / length;
        pull[farthest] += 1.0;
    }
    least.min(1.0).acos().to_degrees()
}

#[test]
fn every_planet_is_whole_normal_and_hard() {
    let mut numbers: Vec<u32> = galaxies().iter().flat_map(|galaxy| galaxy.planets.clone()).collect();
    assert!(planets().iter().map(|planet| planet.id).eq(numbers.iter().copied()));
    numbers.sort_unstable();
    assert!(numbers.windows(2).all(|two| two[0] != two[1]), "two planets have one number");
    assert!((31..=45).chain(47..=52).all(|old| numbers.contains(&old)), "a save knows them by these");
    // It waits for a later galaxy.
    let kept = read_levels(include_str!("../levels/krateron.txt")).unwrap();
    for planet in planets().iter().chain(&kept) {
        let hard = planet.hard.as_deref().expect("every planet can be played hard");
        for (level, name) in [(planet, planet.id.to_string()), (hard, format!("{}, hard", planet.id))] {
            let state = &level.first;
            // The way around may be under water when red has Crossing for certain.
            let crosses = level.hard.is_none() && learnable(state, Side::Red).contains(&Skill::Crossing);
            let land = state.tiles.iter().filter(|tile| tile.land).count();
            // Towers may stand apart from all other land of their side, also as a wall that nobody reaches.
            let is_tower = |at: &TileId| state.tiles[*at].cover == Cover::Tower;
            let (apart, realms): (Vec<_>, Vec<_>) = realms(state)
                .into_iter()
                .partition(|realm| realm.base.is_none() && realm.tiles.iter().all(is_tower));
            let wall: usize = apart.iter().map(|realm| realm.tiles.len()).sum();
            let reached = in_reach(state, crosses);
            assert!(reached == land || reached + wall == land, "{name}: {reached} of {land} tiles in reach");
            assert!(realms.iter().all(|realm| realm.base.is_some()), "{name}: a realm without a base");
            assert_eq!(realms.len(), state.stores.len(), "{name}: bases in one realm");
            let angle = around_the_middle(state);
            assert!(angle <= 50.0, "{name}: a base lies {angle}° from the middle");
            assert_eq!(state.to_string().parse().as_ref(), Ok(state), "{name}");
        }
    }
}

#[test]
fn what_planets_give_and_say_fits() {
    let mut gives: Vec<&str> = planets().iter().filter_map(|planet| planet.gives.as_deref()).collect();
    for skill in ["rank2", "rank3", "panels", "drill", "harvest", "deep", "tower", "high"] {
        assert_eq!(gives.iter().filter(|gift| **gift == skill).count(), 1, "{skill}");
    }
    for part in ["free", "size6", "rivals3", "sharp3"] {
        assert_eq!(gives.iter().filter(|gift| **gift == part).count(), 1, "{part}");
    }
    gives.sort_unstable();
    assert!(gives.windows(2).all(|two| two[0] != two[1]), "two planets give the same");
    let mut was: Vec<u32> = planets().iter().filter_map(|planet| planet.was).collect();
    let count = was.len();
    was.sort_unstable();
    was.dedup();
    assert_eq!(was.len(), count, "two planets were the same level");
    assert!(was.iter().all(|was| campaign().iter().any(|level| level.id == *was)));
    // All that the first six galaxies have, with one more for each planet won hard.
    assert_eq!(planets()[..21].iter().map(|planet| planet.coins + 1).sum::<u32>(), 46);
    for planet in planets() {
        assert!(planet.par.is_some(), "{}", planet.id);
        for moment in ["start", "win"] {
            assert!(planet.says.iter().any(|say| say.moment == moment), "{}: {moment}", planet.id);
        }
    }
}

#[test]
fn every_rival_of_the_first_galaxies_has_the_race_of_his_own() {
    let homes = [None, Some("keep"), Some("saucer"), Some("tether"), Some("shell"), Some("fortress")];
    for (galaxy, home) in galaxies().iter().zip(homes) {
        for planet in planets().iter().filter(|planet| galaxy.planets.contains(&planet.id)) {
            for level in [Some(planet), planet.hard.as_deref()].into_iter().flatten() {
                for side in &level.first.sides {
                    let race = level.races.iter().find(|(of, _)| of == side).map(|(_, race)| race.clone());
                    let wanted = home.filter(|_| *side != Side::Red).map(|home| [home; 2].map(String::from));
                    assert_eq!(race, wanted, "{}: {side:?}", planet.id);
                }
            }
        }
    }
}

#[test]
fn a_galaxy_names_what_opens_it() {
    let all: Vec<_> = galaxies().iter().map(|one| (one.id.as_str(), one.needs, one.after.concat())).collect();
    let all: Vec<_> = all.iter().map(|(id, needs, after)| (*id, *needs, after.as_str())).collect();
    assert_eq!(
        all[..6],
        [
            ("tuff", 0, ""),
            ("obsidian", 1, "tuff"),
            ("galena", 1, "obsidian"),
            ("amber", 1, "obsidian"),
            ("flint", 1, "obsidian"),
            ("granite", 2, "galenaamberflint"),
        ]
    );
    let after = |id: u32| &planets().iter().find(|planet| planet.id == id).unwrap().after;
    assert_eq!((after(47).len(), after(34), after(48), after(49)), (0, &vec![47], &vec![47], &vec![34, 48]));
    assert_eq!(galaxies()[5].last(), 41);
}

const SMALL: &str = "level 1\nplanet 2\nland 0-9\nspread 10\nred 0-1\nblue 3-5\nbase 0 4\nred rank1 1\n\
                     blue rank1 3\nblue rank2 5\nstock red 1 1\nstock blue 2 2\nrival blue greedy hostility 90\n\
                     say start\nsay win\n";

#[test]
fn a_hard_line_takes_the_place_of_its_like() {
    let read = |lines: &str| read_levels(&format!("{SMALL}{lines}")).unwrap().remove(0);
    assert!(read("").hard.is_none());
    let level = read("ground moss\ncolours sand\nhard colours ice\n");
    let words = |level: &Level| [&level.ground, &level.colours].map(|word| word.clone().unwrap());
    assert_eq!(words(&level), ["moss", "sand"]);
    assert_eq!(words(&level.hard.unwrap()), ["moss", "ice"]);
    let level = read(
        "hard blue rank1 4\nhard stock blue 9 9\nhard say win hood low\nhard base 0 3 8\nhard green 7-8\n\
         hard rival green short hostility 5\n",
    );
    let hard = level.hard.unwrap();
    let ranks = |state: &State| [3, 4, 5].map(|at| state.tiles[at].unit.map(|unit| unit.rank));
    assert_eq!(ranks(&level.first), [Some(Rank::One), None, Some(Rank::Two)]);
    assert_eq!(ranks(&hard.first), [None, Some(Rank::One), Some(Rank::Two)]);
    assert_eq!(hard.first.stores[&0], Store { ore: 1, energy: 1 });
    assert_eq!(hard.first.stores[&3], Store { ore: 9, energy: 9 });
    assert!(
        hard.says
            .iter()
            .map(|say| (say.moment.as_str(), say.who, say.mood))
            .eq([("start", Figure::GUIDE, Mood::Calm), ("win", Figure::Hood, Mood::Low)])
    );
    // Blue is one step sharper by itself, the line of Green is taken as it stands.
    let rival = |side, logic, hostility| Rival { side, logic, hostility };
    assert_eq!(level.rivals, [rival(Side::Blue, Logic::Greedy, 90)]);
    assert_eq!(hard.rivals, [rival(Side::Blue, Logic::Greedy, 100), rival(Side::Green, Logic::Short, 5)]);
}

#[test]
fn a_line_names_who_speaks_and_a_file_says_what_all_its_planets_say() {
    let top = "say begin ring low\nsay loss machine calm\n";
    let level = read_levels(&format!("{top}{SMALL}say falls hood alarm drill\nsay start siren calm\n"))
        .unwrap()
        .remove(0);
    let says = level.says.iter().map(|say| (say.moment.as_str(), say.who, say.mood, say.about));
    assert!(says.eq([
        ("begin", Figure::Ring, Mood::Low, None),
        ("loss", Figure::Machine, Mood::Calm, None),
        ("start", Figure::GUIDE, Mood::Calm, None),
        ("win", Figure::GUIDE, Mood::Glad, None),
        ("falls", Figure::Hood, Mood::Alarm, Some(Cover::Drill)),
        ("start", Figure::Siren, Mood::Calm, None),
    ]));
    let wrong = |line: &str| read_levels(&format!("{SMALL}{line}")).unwrap_err().what;
    assert!(wrong("say start hod calm").starts_with("`hod` is none of: ring"));
    assert!(wrong("say start hood sad").starts_with("`sad` is none of: calm, glad"));
    assert_eq!(wrong("say warn hood alarm"), "only ring speaks at `warn`");
    assert_eq!(wrong("say start hood"), "somebody speaks like this: `say start hood calm`");
}

#[test]
fn a_level_says_what_happens_midway() {
    let lines = "when round 5 give blue 14 12-13\nwhen land 40 clear 9\nwhen base 4 falls spires 8 9\nland 12-14\n\
                 wave 4 blue rank1 7\nwhen round 5 blue rank1 14\nwhen land 40 tower 8\nwhen tile 9 taken\n\
                 when land 40 ore red 5\nwhen land 40 energy blue 3\nwhen land 40 fog off\n\
                 when land 40 colours ash\nsay midway machine calm\nsay midway3 ring alarm\n\
                 say again hood calm\nsay hardstart hood worried\nsay visit hood glad\n";
    let level = read_levels(&format!("{SMALL}{lines}hard when round 3 spires 7\n")).unwrap().remove(0);
    let one = |when, then: &[Then]| Midway { when, or: None, then: then.to_vec() };
    let land = [
        Then::Clear(vec![9]),
        Then::Tower(vec![8]),
        Then::Ore(Side::Red, 5),
        Then::Energy(Side::Blue, 3),
        Then::FogOff,
        Then::Colours("ash".into()),
    ];
    let round = [Then::Give(Side::Blue, vec![14, 12, 13]), Then::Units(Side::Blue, Rank::One, vec![14])];
    let wave = one(When::Wave(4), &[Then::Units(Side::Blue, Rank::One, vec![7])]);
    assert_eq!(
        *level.first.midway,
        [
            one(When::Round(5), &round),
            one(When::Land(40), &land),
            one(When::Falls(4), &[Then::Spires(vec![8, 9])]),
            wave.clone(),
            one(When::Taken(9), &[]),
        ]
    );
    assert_eq!(level.first.to_string().parse().as_ref(), Ok(&level.first));
    // One line of hard takes the place of them all, but not of the waves.
    let hard = level.hard.unwrap().first.midway;
    assert_eq!(*hard, [wave, one(When::Round(3), &[Then::Spires(vec![7])])]);
    let level = read_levels(&format!("{SMALL}when tile 9 taken or round 4 ore red 5\nhard when never\n"))
        .unwrap()
        .remove(0);
    let either = Midway { or: Some(When::Round(4)), ..one(When::Taken(9), &[Then::Ore(Side::Red, 5)]) };
    assert_eq!(*level.first.midway, [either]);
    assert_eq!(level.first.to_string().parse().as_ref(), Ok(&level.first));
    assert!(level.hard.unwrap().first.midway.is_empty());

    let wrong = |line: &str| read_levels(&format!("{SMALL}{line}")).unwrap_err().to_string();
    assert_eq!(
        wrong("when turn 5"),
        "line 16: it happens when `round 5`, `land 40`, `base 31 falls` or `tile 12 taken`"
    );
    assert!(wrong("when round 5 rain 3").starts_with("line 16: then comes `spires 12`, `clear 12`"));
    assert_eq!(wrong("when round 5 spires"), "line 16: here belong tiles");
    assert_eq!(wrong("wave 4 spires 7"), "line 16: a wave is `wave 4 blue rank1 12 14`");
    assert_eq!(wrong("when round 5 tower 20"), "line 1: `when round 5`: tile 20 is not land");
    assert_eq!(wrong("when round 5 ore green 2"), "line 1: `when round 5`: green does not play here");
    assert_eq!(wrong("when base 7 falls"), "line 1: `when base 7 falls`: no base stands there at the start");
    assert_eq!(wrong("when tile 1 taken"), "line 1: `when tile 1 taken`: red cannot take it");
    assert_eq!(
        wrong("wave 1 blue rank1 7"),
        "line 1: the first round is the start: what happens midway begins with round 2"
    );
    assert_eq!(
        wrong("wave 4 blue rank1 7\nsay midway"),
        "line 1: `say midway` has no line `when` of its own"
    );
}

#[test]
fn what_opens_a_cloud_opens_the_galaxies_that_name_none() {
    let map = "cloud home\ngalaxy a\ngalaxy b after a\ngalaxy c after a\n\
               cloud lost after 2 of home\ngalaxy d\ngalaxy e after d";
    let files = ["a", "b", "c", "d", "e"].map(|name| (name, SMALL));
    let map = read_map(&[&[("map", map)], &files[..]].concat()).unwrap();
    let clouds: Vec<_> = map.clouds.iter().map(|cloud| (&*cloud.id, cloud.galaxies.clone())).collect();
    assert_eq!(clouds, [("home", 0..3), ("lost", 3..5)]);
    let opens = map.galaxies.iter().map(|one| format!("{} of {}", one.needs, one.after.concat()));
    assert!(opens.eq(["0 of ", "1 of a", "1 of a", "2 of abc", "1 of d"]));
}

#[test]
fn a_mistake_on_the_map_names_file_and_line() {
    let map = "cloud home\ngalaxy tuff\n";
    let read = |map: &str, tuff: &str| read_map(&[("map", map), ("tuff", tuff)]).map(|map| map.planets);
    let of = |map: &str, tuff: &str| read(map, tuff).unwrap_err();
    assert!(!read(map, SMALL).unwrap()[0].checked);
    assert!(read(map, &format!("# Tuff\nchecked\n{SMALL}")).unwrap()[0].checked);
    let first = "map.txt, line 1: first a cloud, `cloud lost after 4 of home`, below it `galaxy flint after obsidian`";
    assert_eq!([of("planet 1", SMALL), of("galaxy tuff", SMALL)], [first; 2]);
    let next = |line: &str| of(&format!("{map}{line}"), SMALL);
    assert_eq!(next("cloud lost"), "map.txt: the cloud `lost` has no galaxy");
    assert_eq!(next("cloud lost after 1 of hone"), "map.txt, line 3: no cloud `hone` stands before this one");
    assert_eq!(next("cloud lost after 2 of home"), "map.txt, line 3: 2 of 1 galaxies");
    assert_eq!(next("cloud lost after home"), "map.txt, line 3: a cloud opens like this: `after 4 of home`");
    assert_eq!(of(&map.replace("tuff", "ruff"), SMALL), "map.txt, line 2: there is no file `ruff.txt`");
    assert_eq!(of(map, "checked"), "map.txt, line 2: `tuff.txt` holds no planet");
    assert_eq!(of(map, "star hole"), "tuff.txt, line 1: a star is `star hole 16`");
    assert_eq!(
        of(map, &format!("{SMALL}after 2")),
        "tuff.txt, line 16: no planet 2 of this galaxy stands before this one"
    );
    let two = format!("star hole 9\n{SMALL}{}after 1\n", SMALL.replace("level 1", "level 2"));
    let Map { galaxies, planets, .. } = read_map(&[("map", map), ("tuff", &two)]).unwrap();
    assert_eq!((galaxies[0].star, &galaxies[0].planets), ((Star::Hole, 9), &vec![1, 2]));
    assert_eq!((&planets[0].after, &planets[1].after), (&vec![], &vec![1]));
    assert_eq!(
        of(&map.replace("tuff", "tuff after ruff"), SMALL),
        "map.txt, line 2: no galaxy `ruff` stands before this one"
    );
    assert_eq!(of(&map.replace("tuff", "tuff after 2 of"), SMALL), "map.txt, line 2: 2 of 0 galaxies");
    let with = |line: &str| of(map, &format!("{SMALL}{line}"));
    assert_eq!(with("hard"), "tuff.txt, line 16: after `hard` comes a whole line");
    assert_eq!(
        with("par 3\nhard land 0-99"),
        "tuff.txt, line 17: `0-99`: the tiles of this planet are 0 to 41"
    );
    assert_eq!(
        with("gives gold"),
        "tuff.txt, line 16: a planet gives a skill or one of: free, size6, rivals3, sharp3, end"
    );
    assert_eq!(
        with("say never"),
        "tuff.txt, line 16: somebody speaks at one of: begin, start, claim, ore, skill, energy, dark, rival, base, \
         falls, warn, holds, count, hold, founds, poor, win, loss, midway, midway2, midway3, again, hardstart, visit"
    );
}
