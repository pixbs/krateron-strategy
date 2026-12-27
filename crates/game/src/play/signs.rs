//! Signs over tiles: what calls, what a tap takes, how strong something is.

use kit::sprite::{Paint, Sheet};
use kit::{Picture, motion};
use rules::{Purchase, Rank, TileId};

use super::hand::Hand;
use super::lost::{self, Loss};
use super::stage::Stage;
use crate::match_::{Match, PLAYER, knows};

/// So far above what stands on the tile.
const ABOVE: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moves {
    Not,
    Hops,
    Flickers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sign {
    pub at: TileId,
    pub name: &'static str,
    /// Whose colour it has, as in `kit::Tone::side`.
    side: u8,
    moves: Moves,
}

fn rank(rank: Rank) -> &'static str {
    match rank {
        Rank::One => "rank-1",
        Rank::Two => "rank-2",
        Rank::Three => "rank-3",
    }
}

/// All signs of a moment. `pointed`: the column under the finger.
pub(crate) fn signs(game: &Match, hand: &Hand, pointed: Option<Purchase>) -> Vec<Sign> {
    let (state, answers) = (game.state(), game.answers());
    // When the goal is met only End calls.
    if state.side != PLAYER || state.winner.is_some() || answers.forecast.wins {
        return Vec::new();
    }
    let allows = |list: &[Purchase]| list.iter().any(|what| knows(state, *what));
    let own = |name, moves| move |at: &TileId| Sign { at: *at, name, side: PLAYER as u8, moves };
    let mut signs = Vec::new();
    let mut taken = Vec::new();
    if let Some((at, side, ways)) = hand.unit(game) {
        let target = |at: &TileId| Sign { at: *at, name: "target", side: side as u8, moves: Moves::Hops };
        signs.extend(ways.fight.iter().map(target));
        // Before a unit can be raised its rank is not spoken of.
        if allows(&[Purchase::Rank2, Purchase::Rank3]) {
            let own_rank = state.tiles[at].unit.map(|unit| own(rank(unit.rank), Moves::Not)(&at));
            signs.extend(own_rank);
            // Nor is rank 3 where it cannot be had.
            let known = |(_, needs): &&(TileId, Rank)| *needs < Rank::Three || allows(&[Purchase::Rank3]);
            let closed = ways.closed.iter().filter(known);
            signs.extend(closed.map(|(at, needs)| own(rank(*needs), Moves::Not)(at)));
        }
        taken.push(at);
        taken.extend(signs.iter().map(|sign| sign.at));
    }
    let free = |at: &&TileId| !taken.contains(at);
    // Energy is taught with the first thing that gives or takes it.
    let dark =
        if allows(&[Purchase::Panels, Purchase::Drill]) { hand.dark(game, pointed) } else { Vec::new() };
    let lamps = answers.useful.units.iter().filter(|at| !dark.contains(at));
    signs.extend(dark.iter().filter(free).map(own("dark", Moves::Flickers)));
    signs.extend(lamps.filter(free).map(own("lamp", Moves::Hops)));
    if hand.chosen.is_none() {
        let bases = answers.useful.bases.iter().filter(|at| !signs.iter().any(|sign| sign.at == **at));
        signs.extend(bases.map(own("ore", Moves::Hops)).collect::<Vec<_>>());
    }
    let lost = lost::open(game).map_or(Vec::new(), |lost| Loss::ALL.map(|loss| loss.tiles(lost)).concat());
    for at in lost {
        if !signs.iter().any(|sign| sign.at == at) {
            signs.push(own("rubble", Moves::Not)(&at));
        }
    }
    signs
}

/// `beat`: the picture of 12 a second. None: nothing moves. `high`: how many times higher a sign hops.
pub(crate) fn draw(picture: &mut Picture, stage: &Stage, signs: &[Sign], beat: Option<u32>, high: i32) {
    for sign in signs {
        let lift = match (sign.moves, beat) {
            (Moves::Hops, Some(beat)) => high * motion::hop(beat, sign.at as u32),
            (Moves::Flickers, Some(beat)) if !motion::flicker(beat) => continue,
            _ => 0,
        };
        let (Some([x, y]), Some(sprite)) = (stage.top(sign.at), Sheet::Signs.sprite(sign.name)) else {
            continue;
        };
        let paint = Paint { side: sign.side, ..Paint::default() };
        sprite.draw(picture, x - sprite.width / 2, y - ABOVE - sprite.height - lift, paint);
    }
}
