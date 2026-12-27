mod golden;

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
    assert_eq!(save.settings, Settings { sound: false, motion: Some(false), rival: 3 });
    assert_eq!(save.free.number(), 5_220_472);
    assert!(save.won.keys().copied().eq(1..=23));

    // The match goes on where it was. The list of skills may grow.
    let mut there: State = include_str!("saves/1.1-free-state.txt").parse().unwrap();
    let mut game = save.playing.as_ref().unwrap().state().clone();
    for state in [&mut there, &mut game] {
        state.skills.clear();
    }
    assert_eq!(game, there);

    // Every planet but the last is won, with its coin and all it gives, but no score.
    let won = |planet: &&Level| save.has_won(planet);
    assert_eq!(
        planets().iter().filter(won).map(|planet| planet.id).collect::<Vec<_>>(),
        (31..=45).collect::<Vec<_>>()
    );
    assert!(planets().iter().all(|planet| save.is_open(planet) && save.stands(planet) == &planet.first));
    assert_eq!((save.coins(), save.best.len(), save.hard.len()), (19, 0, 0));
    assert_eq!(save.found(), Skill::ALL);
    let parts: Vec<_> = save.given().into_iter().filter(|word| word.parse::<Skill>().is_err()).collect();
    assert_eq!(parts, ["free", "size6", "rivals3", "sharp3"]);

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
    // It was left before the last command.
    let game = save.playing.as_mut().unwrap();
    assert_eq!((game.level(), game.state().turn), (12, 7));
    game.send(Command::End).unwrap();
    let win = save.win(&levels[11]).unwrap();
    assert_eq!((win.score.turns.count, win.coins, win.gives), (8, 2, Some("free")));
    assert!(save.playing.is_none() && save.won.contains_key(&12) && save.has_won(planet(42)));
    assert_eq!(save.opened, [42, 43, 44], "the seventh planet opens two systems");
    assert_eq!(save.coins(), 8);
}

#[test]
fn a_broken_text_costs_only_itself() {
    let levels = endless();
    let Played { game, .. } = play(&levels[12], 2);
    let mut save = Save { playing: Some(game), ..Save::default() };
    save.settings = Settings { sound: false, motion: Some(false), rival: 3 };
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
    for bad in ["match 13\nmove 9999 1\n.", "match 13\nmove 1\n.", "match 99\n.", "won 1\nplanet 2\nred 1\n."]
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
            assert!(rank > unit.rank && !list.contains(&Command::Move { from, to }));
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
