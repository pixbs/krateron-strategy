//! What towers do to free planets: the numbers of `docs/more.md`. Three greedy sides, some minutes:
//! `cargo test --release -p rivals --test towers -- --ignored --nocapture`

use std::thread;

use rivals::Mind;
use rules::*;

const PLANETS: u32 = 100;
/// A match that is not won in so many turns is not won.
const MOST: u32 = 100;
/// Others work on the same machine.
const THREADS: u32 = 3;

struct Played {
    winner: Option<Side>,
    turns: u32,
    /// By side, in the order they were learnt.
    learnt: [Vec<Skill>; 4],
    /// By side: towers and high towers built.
    built: [[usize; 2]; 4],
}

/// The sides that may not build learn all but the towers.
fn play(size: u32, planet: u32, may_build: impl Fn(Side) -> bool) -> Played {
    let level = Free { size, rivals: 2, sharp: 3, planet }.level();
    let mut state = start(&level, planet as i32);
    let without: Vec<Skill> = Skill::ALL.into_iter().filter(|&skill| skill < Skill::Tower).collect();
    for &side in level.first.sides.iter().filter(|&&side| !may_build(side)) {
        state.own_skills[side as usize] = Some(without.clone());
    }
    let mut played = Played { winner: None, turns: 0, learnt: Default::default(), built: [[0; 2]; 4] };
    while state.winner.is_none() && state.turn < MOST {
        let side = state.side;
        let mut mind = Mind::new(&state, Rival { side, ..level.rivals[0] }, planet);
        while state.side == side && state.winner.is_none() {
            let command = mind.choose(&state);
            match command {
                Command::Learn(_, skill) => played.learnt[side as usize].push(skill),
                Command::Tower(_) => played.built[side as usize][0] += 1,
                Command::High(_) => played.built[side as usize][1] += 1,
                _ => {}
            }
            state = apply(&state, command).unwrap().0;
        }
    }
    (played.winner, played.turns) = (state.winner, state.turn);
    played
}

fn shared<T: Send>(count: u32, play: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let play = &play;
    thread::scope(|scope| {
        let part = |i| (i..count).step_by(THREADS as usize);
        let parts: Vec<_> =
            (0..THREADS).map(|i| scope.spawn(move || part(i).map(play).collect::<Vec<T>>())).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    })
}

/// The one in the middle, and those a tenth from each end.
fn usual(mut all: Vec<usize>) -> String {
    all.sort_unstable();
    let at = |tenths: usize| all.get(all.len() * tenths / 10).copied().unwrap_or(0);
    format!("{} ({} to {})", at(5), at(1), at(9))
}

#[test]
#[ignore = "takes minutes: a measure, not a check"]
fn towers_on_free_planets() {
    println!(
        "size | won | turns | towers, high towers of the winner | with towers, high | first skill | one side with towers"
    );
    for size in 4..=6 {
        let all = shared(PLANETS, |planet| play(size, planet, |_| true));
        let won = || all.iter().filter_map(|played| Some((played, played.winner? as usize)));
        let built = |kind: usize| usual(won().map(|(played, side)| played.built[side][kind]).collect());
        let with = |kind: usize| all.iter().filter(|p| p.built.iter().any(|built| built[kind] > 0)).count();
        let first = Skill::ALL.map(|skill| {
            let learnt = all.iter().flat_map(|played| &played.learnt);
            (learnt.filter(|learnt| learnt.first() == Some(&skill)).count(), skill)
        });
        let (most, skill) = first.into_iter().max().unwrap();
        // Each side in turn is the one with towers.
        let sides = Free { size, rivals: 2, sharp: 3, planet: 0 }.level().first.sides;
        let one = shared(PLANETS, |planet| {
            let own = sides[planet as usize % sides.len()];
            play(size, planet, |side| side == own).winner == Some(own)
        });
        println!(
            "{size} | {} | {} | {}, {} | {}, {} | {skill} {} % | {} %",
            won().count(),
            usual(won().map(|(played, _)| played.turns as usize).collect()),
            built(0),
            built(1),
            with(0),
            with(1),
            most * 100 / (3 * all.len()),
            one.iter().filter(|won| **won).count() * 100 / one.len(),
        );
    }
}
