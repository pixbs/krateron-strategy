mod golden;

use game::Score;
use game::match_::{Match, PLAYER, find};
use game::save::{Save, Settings};
use rivals::Mind;
use rules::*;

#[test]
fn undo_leads_back_to_the_start_of_the_turn() {
    let mut taken_back = 0;
    for (id, level, commands) in golden::games() {
        let mut playing = Match::start(&level);
        for turn in commands.split_inclusive(|&command| command == Command::End) {
            let turn = turn.strip_suffix(&[Command::End]).unwrap_or(turn);
            let mut states = Vec::new();
            for &command in turn {
                states.push((playing.state().clone(), *playing.tally()));
                playing.send(command).unwrap();
            }
            let end = playing.state().clone();
            for (state, tally) in states.iter().rev() {
                assert!(playing.undo());
                assert_eq!((playing.state(), playing.tally()), (state, tally), "{id}");
                taken_back += 1;
            }
            assert!(!playing.can_undo() && !playing.undo(), "{id}: nothing is left");
            turn.iter().for_each(|&command| drop(playing.send(command).unwrap()));
            assert_eq!(playing.state(), &end);
            if playing.state().winner.is_none() {
                playing.send(Command::End).unwrap();
            }
        }
    }
    assert!(taken_back > 1000, "{taken_back}");
}

/// Two rivals that never attack and a goal out of reach: nobody wins.
fn endless() -> Vec<Level> {
    let mut levels = campaign();
    levels.truncate(13);
    let level = &mut levels[12];
    level.first.goal = Goal::Energy(100_000);
    level.rivals.iter_mut().for_each(|rival| rival.hostility = 0);
    levels
}

/// The texts of a match after each command, and the match itself after so many rounds.
struct Played {
    game: Match,
    /// The text, and how many commands the player had given.
    saved: Vec<(String, usize)>,
    /// The player's commands.
    given: Vec<Command>,
}

fn play(level: &Level, rounds: u32) -> Played {
    let me = Rival { side: PLAYER, hostility: 0, logic: Logic::Random };
    let mut game = Match::start(level);
    let (mut saved, mut given) = (Vec::new(), Vec::new());
    let mut mind = Mind::new(game.state(), me, 5);
    while game.state().turn < rounds {
        if game.rival().is_none() {
            let command = mind.choose(game.state());
            game.send(command).unwrap();
            given.push(command);
        } else if game.state().side == PLAYER {
            mind = Mind::new(game.state(), me, 5);
        }
        let save = Save { playing: Some(game), ..Save::default() };
        saved.push((save.to_string(), given.len()));
        game = save.playing.unwrap();
    }
    Played { game, saved, given }
}

#[test]
fn a_saved_match_goes_on_the_same() {
    let levels = endless();
    let Played { game, saved, given } = play(&levels[12], 200);
    let mut moments: Vec<_> = saved.iter().step_by(saved.len() / 12).collect();
    moments.push(saved.last().unwrap());
    for (text, done) in moments {
        let mut again = Save::read(text, &levels).playing.unwrap();
        let mut rest = given[*done..].iter();
        while again.rival().is_some() || rest.next().is_some_and(|&command| again.send(command).is_ok()) {}
        assert_eq!(again.state(), game.state());
        assert_eq!(again.lost(), game.lost());
        assert_eq!(again.tally(), game.tally());
    }
}

/// The planet with this number.
fn planet(number: u32) -> &'static Level {
    find(planets(), number).unwrap()
}

/// The files in `saves` were written by version 1.1 (c55b738), whose own code won these levels with bots.
#[test]
fn a_save_of_1_1_with_free_play_opens() {
    let levels = campaign();
    let save = Save::read(include_str!("saves/1.1-free.txt"), &levels);
    assert_eq!(
        save.settings,
        Settings {
            sound: false,
            music: false,
            motion: Some(false),
            rival: 3,
            follow: true,
            north: false,
            language: None,
            retold: false,
            service: None
        }
    );
    assert_eq!(save.free.number(), 5_220_472);
    assert!(save.won.keys().copied().eq(1..=23));

    // A match by the rules of then begins anew.
    let game = save.playing.as_ref().unwrap();
    assert!(!game.can_undo());
    assert_eq!(game.state(), &Free::of(game.level()).unwrap().level().first);

    // Every planet that took the place of a level is won, with its coin and all it gave, but no score.
    let won = |planet: &&Level| save.has_won(planet);
    assert_eq!(
        planets().iter().filter(won).map(|planet| planet.id).collect::<Vec<_>>(),
        [31, 32, 33, 34, 38, 39, 36, 37, 35, 42, 43, 45, 40, 44, 41]
    );
    assert!(planets().iter().all(|planet| save.stands(planet) == &planet.first));
    assert_eq!((save.coins(), save.best.len(), save.hard.len()), (19, 0, 0));
    assert_eq!(save.found(), Skill::FIRST);
    let mut parts: Vec<_> = save.given().into_iter().filter(|word| word.parse::<Skill>().is_err()).collect();
    parts.sort_unstable();
    assert_eq!(parts, ["free", "rivals3", "sharp3", "size6"]);

    // Kept once more it says the same.
    let again = Save::read(&save.to_string(), &levels);
    assert_eq!(again.to_string(), save.to_string());
    assert_eq!((again.coins(), again.won == save.won), (19, true));
}

#[test]
fn a_match_of_1_1_still_wins_the_planet_that_took_its_place() {
    let levels = campaign();
    let mut save = Save::read(include_str!("saves/1.1-level.txt"), &levels);
    assert_eq!((save.coins(), save.has_won(planet(42)), save.is_open(planet(42))), (6, false, false));
    assert_eq!(save.win(&levels[11]), None, "nobody has won yet");
    // A new unit clears spires now, so it begins anew.
    let game = save.playing.as_ref().unwrap();
    assert_eq!((game.level(), game.can_undo(), game.state().turn), (12, false, 0));
    let mut near = levels[11].clone();
    near.first.goal = Goal::Land { percent: 1, turns: 1 };
    let mut game = Match::start(&near);
    game.win().expect("the goal is met");
    save.playing = Some(game);
    let win = save.win(&levels[11]).unwrap();
    assert_eq!((win.coins, win.gives), (2, Some("size6")));
    assert!(save.playing.is_none() && save.won.contains_key(&12) && save.has_won(planet(42)));
    assert_eq!(save.opened, [42], "the final planet still waits for The terrace");
    assert_eq!(save.coins(), 8);
}

#[test]
fn a_broken_text_costs_only_itself() {
    let levels = endless();
    let Played { game, .. } = play(&levels[12], 2);
    let mut save = Save { playing: Some(game), ..Save::default() };
    save.settings = Settings {
        sound: false,
        music: false,
        motion: Some(false),
        rival: 3,
        follow: false,
        north: true,
        language: Some("uk"),
        retold: true,
        service: Some(false),
    };
    save.won.insert(1, levels[0].first.clone());
    save.won.insert(4, levels[3].first.clone());
    let text = save.to_string();
    let read = Save::read(&text, &levels);
    assert_eq!((read.settings, &read.won), (save.settings, &save.won));
    assert_eq!(read.to_string(), text);

    let start = text.find("match").unwrap();
    for cut in 0..text.len() - 2 {
        let read = Save::read(&text[..cut], &levels);
        assert!(read.playing.is_none(), "cut at {cut}");
        assert!(cut < start || (read.settings, &read.won) == (save.settings, &save.won), "cut at {cut}");
    }
    for bad in
        ["match 13\nmove 9999 1\n.", "match 13\nmove 1\n.", "match 999\n.", "won 1\nplanet 2\nred 1\n."]
    {
        let read = Save::read(&format!("{}{bad}\n", &text[..start]), &levels);
        assert!(read.playing.is_none(), "{bad}");
        assert_eq!((read.settings, &read.won), (save.settings, &save.won), "{bad}");
    }
    for foreign in ["", "\n.\n.", "{\"sound\": false}", "won\nmatch\n.", "\0\u{ffff} ü"] {
        let read = Save::read(foreign, &levels);
        assert!(read.playing.is_none() && read.won.is_empty() && read.settings == Settings::default());
    }
}

#[test]
fn a_match_answers_for_the_side_to_move() {
    let level = &campaign()[3];
    let game = Match::start(level);
    let (state, answers) = (game.state(), game.answers());
    let list = legal(state);
    for (from, tile) in state.tiles.iter().enumerate() {
        let Some(unit) = tile.unit else {
            assert!(answers.ways(from).is_none());
            continue;
        };
        let ways = answers.ways(from).unwrap();
        let mut all: Vec<TileId> = [&ways.walk[..], &ways.claim, &ways.fight].concat();
        all.sort_unstable();
        assert_eq!(all, reach(state, from));
        for &(to, rank) in &ways.closed {
            assert!(rank.is_none_or(|rank| rank > unit.rank) && !list.contains(&Command::Move { from, to }));
        }
    }
    for holding in &answers.realms {
        assert_eq!(holding.realm.side, PLAYER);
        assert_eq!(answers.holding(holding.realm.tiles[0]).unwrap().prices, holding.prices);
        assert!(holding.prices.iter().all(|(what, _)| state.allow.contains(what)));
    }
}

/// Yellow takes a unit, and with it the tile it stood on.
#[test]
fn what_was_lost_is_known_until_the_turn_ends() {
    let mut level = campaign()[11].clone();
    level.rivals.clear();
    level.first = "planet 2\nsides red yellow\nspread 0\nland 0-11\nred 0-1\nyellow 2-4\nbase 0 4\n\
                   red rank1 1\nyellow rank2 2\nstore 0 5 5\nstore 4 5 5"
        .parse()
        .unwrap();
    let mut game = Match::start(&level);
    game.send(Command::End).unwrap();
    assert_eq!(game.lost(), &Default::default());
    game.send(Command::Move { from: 2, to: 1 }).unwrap();
    game.send(Command::End).unwrap();
    assert_eq!((&game.lost().units[..], &game.lost().land[..]), (&[1][..], &[1][..]));
    game.send(Command::End).unwrap();
    assert_eq!(game.lost(), &Default::default());
}

#[test]
fn undo_takes_a_new_start_back_until_the_first_turn_ends() {
    let level = &campaign()[1];
    let mut game = Match::start(level);
    game.again(level);
    assert!(!game.can_undo(), "nothing was left behind");
    game.send(Command::End).unwrap();
    let first = legal(game.state())[0];
    game.send(first).unwrap();
    let left = game.state().clone();
    game.again(level);
    assert_eq!(game.state(), &level.first);
    game.send(legal(game.state())[0]).unwrap();
    assert!(game.undo() && game.can_undo() && game.undo());
    assert_eq!(game.state(), &left);
    assert!(game.can_undo(), "the old turn can still be taken back");
    game.again(level);
    game.send(Command::End).unwrap();
    assert!(!game.can_undo());
}

#[test]
fn an_easier_match_stays_easier() {
    let levels = campaign();
    let ore = |game: &Match| game.state().stores.values().map(|store| store.ore).collect::<Vec<_>>();
    let (usual, mut game) = (Match::start(&levels[9]), Match::easier(&levels[9]));
    let more: Vec<i32> = ore(&game).iter().zip(ore(&usual)).map(|(more, usual)| more - usual).collect();
    assert_eq!(more.iter().sum::<i32>(), 5, "only the player gets more: {more:?}");
    let first = ore(&game);
    game.send(legal(game.state())[0]).unwrap();
    let save = Save { playing: Some(game), ..Save::default() };
    let read = Save::read(&save.to_string(), &levels).playing.unwrap();
    assert_eq!(ore(&read), first);
    let mut game = read;
    game.again(&levels[9]);
    assert_eq!(ore(&game), first);
}

fn text(game: Match) -> String {
    Save { playing: Some(game), ..Save::default() }.to_string()
}

/// What such a text brings back.
fn opened(text: &str, level: &Level) -> Match {
    Save::read(text, std::slice::from_ref(level)).playing.unwrap()
}

/// The points of a win.
fn points(mut game: Match) -> u32 {
    game.win().expect("the goal is met");
    let level = planet(game.level());
    Save { playing: Some(game), ..Save::default() }.win(level).unwrap().score.points()
}

/// Ends the player's turn, then that of every rival, who does nothing.
fn pass(game: &mut Match) {
    game.send(Command::End).unwrap();
    while game.state().side != PLAYER {
        game.send(Command::End).unwrap();
    }
}

/// Tojinbo without a rival who acts, played late and up to the first moment in which the goal is met.
fn tojinbo(turns: u32) -> (Level, Match) {
    let mut level = planet(41).clone();
    level.rivals.clear();
    level.first.goal = Goal::Land { percent: 60, turns };
    let mut game = Match::start(&level);
    // So late that each turn more costs points.
    (0..level.par.unwrap()).for_each(|_| pass(&mut game));
    let me = Rival { side: PLAYER, hostility: 0, logic: Logic::Greedy };
    let mut mind = Mind::new(game.state(), me, 5);
    while !forecast(game.state()).wins {
        match mind.choose(game.state()) {
            Command::End => {
                pass(&mut game);
                mind = Mind::new(game.state(), me, 5);
            }
            command => drop(game.send(command).unwrap()),
        }
    }
    (level, game)
}

#[test]
fn turns_after_the_goal_was_met_cost_nothing() {
    let (level, game) = tojinbo(3);
    let (first, met) = (game.tally().turns + 1, text(game));
    let at_once = points(opened(&met, &level));
    assert!((11..100).contains(&at_once), "{at_once}");

    let mut later = opened(&met, &level);
    (0..2).for_each(|_| pass(&mut later));
    let later = opened(&text(later), &level);
    assert_eq!((later.tally().met, later.tally().turns), (Some(first), first + 1));
    assert_eq!(points(later), at_once);

    let mut undone = opened(&met, &level);
    undone.send(legal(undone.state())[0]).unwrap();
    assert!(undone.undo());
    assert_eq!(points(undone), at_once);
}

#[test]
fn an_undo_that_takes_the_goal_back_takes_the_turn_back() {
    let (level, game) = tojinbo(1);
    let met = text(game);
    let at_once = points(opened(&met, &level));
    let mut game = opened(&met, &level);
    assert!(game.undo() && game.win().is_none());
    pass(&mut game);
    assert_eq!(game.tally().met, None);
    let last = met.lines().rev().nth(1).unwrap();
    let [_, from, to] = last.split(' ').collect::<Vec<_>>()[..] else { panic!("{last}") };
    game.send(Command::Move { from: from.parse().unwrap(), to: to.parse().unwrap() }).unwrap();
    assert!(points(game) < at_once);
}

/// All of Fingal is red but one tile beside a unit.
fn fingal() -> (Match, Command) {
    let mut level = planet(33).clone();
    level.rivals.clear();
    let State { tiles, stores, .. } = &mut level.first;
    for tile in tiles.iter_mut().filter(|tile| tile.side == Some(Side::Blue) || tile.side.is_none()) {
        *tile = Tile {
            side: tile.land.then_some(PLAYER),
            cover: Cover::Empty,
            base_born: None,
            unit: None,
            ..*tile
        };
    }
    stores.retain(|at, _| tiles[*at].side == Some(PLAYER) && tiles[*at].cover == Cover::Base);
    let (from, to) = (0..tiles.len())
        .filter(|&at| tiles[at].unit.is_some())
        .flat_map(|from| neighbours(3, from).iter().map(move |&to| (from, to)))
        .find(|&(_, to)| tiles[to].land && tiles[to].unit.is_none() && tiles[to].cover == Cover::Empty)
        .unwrap();
    tiles[to].side = None;
    (Match::start(&level), Command::Move { from, to })
}

#[test]
fn the_last_tile_ends_the_match() {
    let (mut game, last) = fingal();
    // The last rival is gone: red may play on, and is asked again each turn.
    for turn in 1..=2 {
        assert!(!game.send(Command::End).unwrap().contains(&Event::Won { side: PLAYER }));
        assert_eq!((game.state().side, game.winner(), game.tally().turns), (PLAYER, None, turn));
    }
    assert!(game.send(last).unwrap().contains(&Event::Won { side: PLAYER }));
    assert_eq!((game.winner(), game.tally().met, game.tally().turns), (Some(PLAYER), Some(1), 3));
}

#[test]
fn enough_ore_is_an_offer_too() {
    let mut level = planet(39).clone();
    level.first.goal = Goal::Ore(1);
    level.rivals.clear();
    let mut game = Match::start(&level);
    pass(&mut game);
    assert_eq!((game.winner(), game.tally().met), (None, Some(1)));
    // A save from before one could go on says `end` for the win itself.
    let old = text(game).replace("on\nend\n.", "end\n.");
    assert_eq!(opened(&old, &level).winner(), Some(PLAYER));
}

#[test]
fn a_rival_who_meets_his_goal_wins() {
    let mut level = planet(41).clone();
    level.rivals.clear();
    level.first.goal = Goal::Land { percent: 20, turns: 1 };
    let mut game = Match::start(&level);
    game.send(Command::End).unwrap();
    game.send(Command::End).unwrap();
    assert_eq!(game.winner(), Some(Side::Blue));
}

/// Red has 8 tiles and blue 6, all shut by units, and nobody has more than rank 1.
#[test]
fn a_match_in_which_nobody_can_go_on_is_lost() {
    let mut level = planet(31).clone();
    level.rivals.clear();
    level.first = "planet 2\nsides red blue\nallow unit\nspread 0\ngoal land 60 turns 1
        land 0 2-4 6 8-9 11-12 15-16 18-19 21\nred 0 3 6 8-9 11-12 15\nblue 2 4 16 18-19 21\nbase 0 2
        red rank1 3 8\nblue rank1 4 16 18\nstore 0 3 9\nstore 2 2 9"
        .parse()
        .unwrap();
    let mut game = Match::start(&level);
    for turn in 1..=2 {
        assert_eq!(game.winner(), None);
        game.send(Command::End).unwrap();
        game.send(Command::End).unwrap();
        assert_eq!((game.state().shut, game.tally().turns), (true, turn));
    }
    assert_eq!(game.winner(), Some(Side::Blue));
    assert_eq!(opened(&text(game), &level).winner(), Some(Side::Blue));
}

/// Red has to hold out for three rounds, and in the second one a wave comes.
fn held_out(more: &str) -> Level {
    let text = format!(
        "level 1\nplanet 2\nland 0-15\nspread 0\nallow unit\nblue 10-11\n{more}\nbase 0 10\ngoal hold 3\n"
    );
    read_levels(&text).unwrap().remove(0)
}

#[test]
fn who_holds_out_wins_with_the_full_score() {
    let quiet = "red 0-1 3\nred rank2 3\nrival blue still hostility 0\nwave 2 blue rank1 6 7";
    let level = held_out(quiet);
    let mut game = Match::start(&level);
    // Who stands there first keeps one of the two out.
    game.send(Command::Move { from: 3, to: 1 }).unwrap();
    game.send(Command::Beyond { base: 0, at: 6 }).unwrap();
    for _ in 0..3 {
        assert!(!game.answers().forecast.wins && game.win().is_none());
        game.send(Command::End).unwrap();
        while game.rival().is_some() {}
    }
    let side = |at: TileId| game.state().tiles[at].side;
    assert_eq!((side(6), side(7)), (Some(PLAYER), Some(Side::Blue)));
    assert!(game.answers().forecast.wins);
    game.win().unwrap();
    assert_eq!(game.winner(), Some(PLAYER));
    let score = Score::new(level.par, game.tally().turns, 0, 0);
    assert_eq!((game.tally().turns, score.points()), (4, 100));
}

#[test]
fn who_loses_the_last_base_has_not_held_out() {
    let level = held_out("red 0\nblue 1\nblue rank2 1\nrival blue greedy hostility 100");
    let mut game = Match::start(&level);
    game.send(Command::End).unwrap();
    while game.rival().is_some() {}
    assert_eq!((game.winner(), game.tally().bases), (Some(Side::Blue), 1));
}
