//! Signs over tiles: what calls, what a tap takes, how strong something is.

use kit::sprite::{Look, Paint, Sheet, Sprite};
use kit::{Picture, motion};
use rules::{Cover, Purchase, Rank, State, TileId};

use super::hand::Hand;
use super::hud::Press;
use super::lost::{self, Loss};
use super::stage::Stage;
use crate::match_::{Match, PLAYER, knows};

/// So far above what stands on the tile.
const ABOVE: i32 = 3;
/// Units above the ground where most needles end.
const NEEDLES: f64 = 18.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moves {
    Not,
    Hops,
    Flickers,
    /// It is so many pixels higher now.
    Up(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sign {
    pub at: TileId,
    pub name: &'static str,
    /// Whose colour it has, as in `kit::Tone::side`.
    side: u8,
    moves: Moves,
    look: Look,
}

impl Sign {
    /// What a skill would do here, if it were learnt.
    pub fn out(at: TileId, name: &'static str) -> Self {
        Self { at, name, side: PLAYER as u8, moves: Moves::Not, look: Look::Out }
    }

    /// The ore of a harvest, so many pixels high in its hop.
    pub fn ore(at: TileId, up: i32) -> Self {
        Self { at, name: "ore", side: PLAYER as u8, moves: Moves::Up(up), look: Look::Plain }
    }
}

pub(crate) fn rank(rank: Rank) -> &'static str {
    match rank {
        Rank::One => "rank-1",
        Rank::Two => "rank-2",
        Rank::Three => "rank-3",
    }
}

/// All signs of a moment. `pressed`: the column under the finger.
pub(crate) fn signs(game: &Match, hand: &Hand, pressed: Option<Press>) -> Vec<Sign> {
    let (state, answers) = (game.state(), game.answers());
    // When the goal is met only End calls.
    if state.side != PLAYER || state.winner.is_some() || answers.forecast.wins {
        return Vec::new();
    }
    let allows = |list: &[Purchase]| list.iter().any(|what| knows(state, *what));
    let own =
        |name, moves| move |at: &TileId| Sign { at: *at, name, side: PLAYER as u8, moves, look: Look::Plain };
    let mut signs = Vec::new();
    let mut taken = Vec::new();
    if let Some((at, side, ways)) = hand.unit(game) {
        let target = |at: &TileId| Sign {
            at: *at,
            name: "target",
            side: side as u8,
            moves: Moves::Hops,
            look: Look::Plain,
        };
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
        if allows(&[Purchase::Panels, Purchase::Drill]) { hand.dark(game, pressed) } else { Vec::new() };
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

/// Pixels to the side for the ore over a base, so that no unit behind it and no lamp of one is covered.
fn aside(stage: &Stage, state: &State, [x, y]: [i32; 2], sprite: &Sprite) -> i32 {
    let units = (0..state.tiles.len()).filter(|id| state.tiles[*id].unit.is_some());
    let units: Vec<_> = units.filter_map(|id| Some((stage.top(id)?, stage.at(id, 0.)?))).collect();
    // A lamp is as high as the ore, and both hop.
    let high = ABOVE + sprite.height + motion::HOP;
    let covers = |aside: i32| {
        units.iter().any(|([middle, head], [_, foot])| {
            let wide = (foot - head) / 3 + sprite.width / 2 + 1;
            (x + aside - middle).abs() < wide && y > head - high && y - high < *foot
        })
    };
    let ways = (0..=2 * sprite.width).flat_map(|far| [far, -far]);
    ways.into_iter().find(|aside| !covers(*aside)).unwrap_or(0)
}

/// `beat`: the picture of 12 a second. None: nothing moves. `high`: how many times higher a sign hops.
pub(crate) fn draw(
    picture: &mut Picture,
    stage: &Stage,
    state: &State,
    signs: &[Sign],
    beat: Option<u32>,
    high: i32,
) {
    for sign in signs {
        let lift = match (sign.moves, beat) {
            (Moves::Hops, Some(beat)) => high * motion::hop(beat, sign.at as u32),
            (Moves::Flickers, Some(beat)) if !motion::flicker(beat) => continue,
            (Moves::Up(up), _) => up,
            _ => 0,
        };
        // Between the needles nobody would see it.
        let needles = sign.look == Look::Out && state.tiles[sign.at].cover == Cover::Spires;
        let top = if needles { stage.at(sign.at, NEEDLES) } else { stage.top(sign.at) };
        let (Some([x, y]), Some(sprite)) = (top, Sheet::Signs.sprite(sign.name)) else {
            continue;
        };
        let paint = Paint { side: sign.side, look: sign.look, ink: None };
        let x = if sign.name == "ore" { x + aside(stage, state, [x, y], sprite) } else { x };
        sprite.draw(picture, x - sprite.width / 2, y - ABOVE - sprite.height - lift, paint);
    }
}

#[cfg(test)]
mod tests {
    use kit::Tone;
    use rules::{campaign, neighbours};

    use super::*;
    use crate::Screen;
    use crate::play::hud::Zones;
    use crate::play::stage::Room;

    #[test]
    fn the_ore_over_a_base_covers_no_unit_beside_it() {
        let first = &campaign()[2].first;
        let base = first.tiles.iter().position(|tile| tile.cover == Cover::Base && tile.side == Some(PLAYER));
        let (base, unit) = (base.unwrap(), first.tiles.iter().find_map(|tile| tile.unit));
        let ore = [Sign { at: base, name: "ore", side: PLAYER as u8, moves: Moves::Hops, look: Look::Plain }];
        for at in neighbours(first.n, base).iter().copied().filter(|at| first.tiles[*at].land) {
            let mut state = first.clone();
            state.tiles.iter_mut().for_each(|tile| tile.unit = None);
            state.tiles[at].unit = unit;
            let mut stage = Stage::new(&state);
            let zones = Zones::new(&Screen { width: 780, height: 1688, density: 2., covered: [0.; 4] });
            stage.step(0., Room::of(&zones), true);
            let ([x, head], [_, foot]) = (stage.top(at).unwrap(), stage.at(at, 0.).unwrap());
            for beat in 0..12 {
                let mut picture = Picture::new(zones.width as usize, foot as usize, Tone::Glacier);
                draw(&mut picture, &stage, &state, &ore, Some(beat), 1);
                let covered = (head..foot).any(|y| {
                    (x - 4..=x + 4)
                        .any(|x| picture.tones[y as usize * picture.width + x as usize] != Tone::Glacier)
                });
                assert!(!covered, "a unit on {at}");
            }
        }
    }
}
