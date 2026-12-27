//! The levels of the campaign, from `levels/campaign.txt`.

use crate::random::Random;
use crate::state::{Cover, Side, State, Store};
use crate::text::{Mistake, blank, lines, named, number, read_line, side, store};

/// How a rival thinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Logic {
    /// Ends its turn at once.
    Still,
    /// Does anything legal.
    Random,
    /// Looks for the best command, three times a turn at most.
    Short,
    /// Looks for the best command until none is worth it.
    Greedy,
}

const LOGICS: [(&str, Logic); 4] =
    [("still", Logic::Still), ("random", Logic::Random), ("short", Logic::Short), ("greedy", Logic::Greedy)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rival {
    pub side: Side,
    /// 0 never attacks, 100 always does.
    pub hostility: u32,
    pub logic: Logic,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub id: u32,
    pub title: String,
    /// The one new thing it teaches.
    pub idea: Option<String>,
    /// The one line on screen, 8 words at most.
    pub line: Option<String>,
    pub rivals: Vec<Rival>,
    /// The first moment, all but the random generator.
    pub first: State,
    /// What the win gives, by its word: a skill or a part of free play.
    pub gives: Option<String>,
    /// What the map says. `|` breaks the line.
    pub card: Option<String>,
    /// Whin: the moment, then his words. Several of one moment follow each other.
    pub says: Vec<(String, String)>,
    /// The good number of turns.
    pub par: Option<u32>,
    /// For the first win.
    pub coins: u32,
    /// The level of 1.1 whose win counts as a win here.
    pub was: Option<u32>,
    /// Lines that take the place of others when it is played hard.
    pub hard: Vec<String>,
    /// It is finished: the bots test it.
    pub checked: bool,
}

/// The first state of a match. Every `random` is another match.
pub fn start(level: &Level, random: i32) -> State {
    State { random: Random(random), ..level.first.clone() }
}

pub fn campaign() -> Vec<Level> {
    read_levels(include_str!("../levels/campaign.txt")).expect("a test reads the campaign")
}

/// The levels of a text. Its form is told at the top of `levels/campaign.txt`.
pub fn read_levels(text: &str) -> Result<Vec<Level>, Mistake> {
    let mut levels: Vec<Level> = Vec::new();
    // For each level the line it starts in and the store of each side: R-ECO-07.
    let mut heads = Vec::new();
    for (line, words) in lines(text) {
        let mistake = |what| Mistake { line, what };
        if let ["level", id, ref title @ ..] = words[..] {
            levels.push(Level {
                id: number(id).map_err(mistake)?,
                title: title.join(" "),
                idea: None,
                line: None,
                rivals: Vec::new(),
                first: blank(),
                gives: None,
                card: None,
                says: Vec::new(),
                par: None,
                coins: 0,
                was: None,
                hard: Vec::new(),
                checked: false,
            });
            heads.push((line, [Store { ore: 5, energy: 5 }; 4]));
            continue;
        }
        let (Some(level), Some((_, stock))) = (levels.last_mut(), heads.last_mut()) else {
            return Err(mistake("the first line is `level`, a number and a title".into()));
        };
        read_level_line(level, stock, &words).map_err(mistake)?;
    }
    for (level, (line, stock)) in levels.iter_mut().zip(heads) {
        fill(&mut level.first, stock).map_err(|what| Mistake { line, what })?;
    }
    Ok(levels)
}

fn read_level_line(level: &mut Level, stock: &mut [Store; 4], words: &[&str]) -> Result<(), String> {
    match words {
        ["idea", rest @ ..] => level.idea = Some(rest.join(" ")),
        ["line", rest @ ..] => level.line = Some(rest.join(" ")),
        ["stock", word, rest @ ..] => stock[side(word)? as usize] = store(rest)?,
        ["rival", word, logic, "hostility", hostility] => {
            let side = side(word)?;
            if level.first.sides.contains(&side) {
                return Err(format!("{word} plays already"));
            }
            level.first.sides.push(side);
            let (logic, hostility) = (named(&LOGICS, logic)?, number(hostility)?);
            level.rivals.push(Rival { side, hostility, logic });
        }
        ["rival", ..] => return Err("a rival is `rival yellow greedy hostility 40`".into()),
        _ => read_line(&mut level.first, words)?,
    }
    Ok(())
}

/// Gives every base its store.
fn fill(state: &mut State, stock: [Store; 4]) -> Result<(), String> {
    if state.tiles.is_empty() {
        return Err("this level has no line `planet`".into());
    }
    for (at, tile) in state.tiles.iter().enumerate().filter(|(_, t)| t.cover == Cover::Base) {
        let side = tile.side.expect("the reader refuses a base of nobody");
        state.stores.insert(at, stock[side as usize]);
    }
    let has_base = |side| state.stores.keys().any(|&at| state.tiles[at].side == Some(side));
    match state.sides.iter().find(|&&side| !has_base(side)) {
        Some(side) => Err(format!("this level has no base for {side:?}")),
        None => Ok(()),
    }
}
