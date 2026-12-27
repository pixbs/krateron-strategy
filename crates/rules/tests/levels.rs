use rules::*;

#[test]
fn every_level_is_whole() {
    // Land of each level as `docs/play.md` lists it.
    let land = [6, 12, 14, 16, 6, 12, 16, 18, 24, 24, 30, 68, 81, 72, 70, 81, 100];
    let levels = campaign();
    assert_eq!(levels.len(), land.len());
    for ((level, land), id) in levels.iter().zip(land).zip(1..) {
        let state = start(level, 1);
        assert_eq!(level.id, id);
        let count = state.tiles.iter().filter(|t| t.land).count();
        assert_eq!(count, land, "level {id}: land");
        let words = level.line.iter().flat_map(|line| line.split(' ')).count();
        assert!(words <= 8, "level {id}: the line has {words} words");

        let mut met = vec![*state.stores.keys().next().unwrap()];
        let mut next = 0;
        while next < met.len() {
            for &near in neighbours(state.n, met[next]) {
                if state.tiles[near].land && !met.contains(&near) {
                    met.push(near);
                }
            }
            next += 1;
        }
        assert_eq!(met.len(), land, "level {id}: land in reach of the first base");

        for realm in realms(&state) {
            let bases = realm.tiles.iter().filter(|&&t| state.tiles[t].cover == Cover::Base).count();
            assert_eq!(bases, 1, "level {id}: bases in the realm of tile {}", realm.tiles[0]);
        }
        for (at, tile) in state.tiles.iter().enumerate() {
            let built = matches!(tile.cover, Cover::Panels | Cover::Drill);
            assert!(!built || tile.side.is_some(), "level {id}: tile {at} is built and nobody's");
        }
        if id > 11 {
            // The two pips before the third are the warning that a rival wins.
            assert_eq!(state.goal, Goal::Land { percent: 60, turns: 3 }, "level {id}: goal");
        }
        let useful = useful(&state);
        assert!(!useful.units.is_empty() || !useful.bases.is_empty(), "level {id}: nothing to do");
        assert_eq!(state.to_string().parse(), Ok(state));
    }
}

#[test]
fn a_mistake_names_its_line() {
    let read = |text: &str| read_levels(text).unwrap_err().to_string();
    let good = "level 1 One\n\n# a word\nplanet 2\nland 0-3\nred 0-1\nbase 0\n";
    assert_eq!(read_levels(good).unwrap()[0].first.stores[&0], Store { ore: 5, energy: 5 });
    let with = |line: &str| read(&format!("{good}{line}"));
    assert_eq!(with("red rank1 9"), "line 8: tile 9 is not land");
    assert_eq!(with("yellow 1"), "line 8: tile 1 has a side already");
    assert_eq!(with("land 40-42"), "line 8: `40-42`: the tiles of this planet are 0 to 41");
    assert_eq!(with("sprires 3"), "line 8: no line starts with `sprires`");
    assert_eq!(with("allow tanks"), "line 8: `tanks` is none of: unit, rank2, rank3, panels, drill");
    assert_eq!(with("rival green greedy hostility 5"), "line 1: this level has no base for Green");
}
