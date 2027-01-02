//! Signs over tiles: what calls, what a tap takes, how strong something is, where energy is missing.

use std::collections::BTreeSet;

use kit::column::signed;
use kit::sprite::{Look, Paint, Sheet, Sprite};
use kit::{Picture, Tone, motion, text};
use rules::{Cover, Purchase, Rank, Side, State, TileId, income, lit, neighbours};

use super::hand::Hand;
use super::hud::{Chosen, Press};
use super::lost::{self, Loss};
use super::stage::Stage;
use super::{fog, rival};
use crate::match_::{Match, PLAYER, colour, knows};

/// So far above what stands on the tile.
const ABOVE: i32 = 3;
/// Units above the ground where most needles end.
const NEEDLES: f64 = 18.;
/// So many stones, and pixels from one to the next, below what comes down. One of them is always out, the next one lower.
const STONES: u32 = 3;
const APART: i32 = 6;
/// A finger that misses a unit by so many pixels means it.
const MISSES: i32 = 2;
/// Half as wide as a lamp.
const LAMP: i32 = 4;
/// What spires take. It has no drawing of its own.
const COST: &str = "cost";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moves {
    Not,
    Hops,
    Flickers,
    /// It is so many pixels higher now.
    Up(i32),
    /// It comes down from the sky, along the stones of a way.
    Falls,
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
    /// The ore of a harvest, so many pixels high in its hop, in this colour.
    pub fn ore(at: TileId, up: i32, side: u8) -> Self {
        Self { at, name: "ore", side, moves: Moves::Up(up), look: Look::Plain }
    }

    /// Whether it is seen at a pixel, with its way down and its hop.
    fn shows(&self, stage: &Stage, high: i32, [x, y]: [i32; 2]) -> bool {
        let (Some([middle, top]), Some(sprite)) = (stage.top(self.at), Sheet::Signs.sprite(self.name)) else {
            return false;
        };
        let way = if self.moves == Moves::Falls { STONES as i32 * APART } else { high * motion::HOP };
        let tall = ABOVE + sprite.height + way + 1;
        (x - middle).abs() <= sprite.width / 2 + 1 && (top - tall..top).contains(&y)
    }
}

pub(crate) fn rank(rank: Rank) -> &'static str {
    match rank {
        Rank::One => "rank-1",
        Rank::Two => "rank-2",
        Rank::Three => "rank-3",
    }
}

/// Over a closed tile a lock with the rank that gets in, or the high tower that lets nobody. No head: that is a unit.
fn asks(need: Option<Rank>) -> &'static str {
    match need {
        None => "high-tower",
        Some(Rank::Three) => "need-3",
        Some(_) => "need-2",
    }
}

/// All signs of a moment. `pressed`: the key under the finger.
pub(crate) fn signs(game: &Match, hand: &Hand, pressed: Option<Press>) -> Vec<Sign> {
    let (state, answers) = (game.state(), game.answers());
    if state.side != PLAYER || state.winner.is_some() {
        return Vec::new();
    }
    let allows = |list: &[Purchase]| list.iter().any(|what| knows(state, *what));
    let mine = colour(state, PLAYER);
    let own = |name, moves| move |at: &TileId| Sign { at: *at, name, side: mine, moves, look: Look::Plain };
    let target = |at: &TileId, side: Side| Sign {
        at: *at,
        name: "target",
        side: colour(state, side),
        moves: Moves::Hops,
        look: Look::Plain,
    };
    let mut signs = Vec::new();
    let mut taken = Vec::new();
    if let Some((at, side, ways)) = hand.unit(game) {
        signs.extend(ways.fight.iter().map(|at| target(at, side)));
        // Before a unit can be raised its rank is not spoken of.
        if allows(&[Purchase::Rank2, Purchase::Rank3]) {
            // Nor is rank 3 where it cannot be had.
            let known = |(_, need): &&(TileId, Option<Rank>)| {
                *need != Some(Rank::Three) || allows(&[Purchase::Rank3])
            };
            let closed = ways.closed.iter().filter(known);
            signs.extend(closed.map(|(at, need)| own(asks(*need), Moves::Not)(at)));
        }
        if side == PLAYER {
            let joins = ways.claim.iter().filter(|at| joins(game, **at));
            signs.extend(joins.map(own("link", Moves::Not)));
        }
        taken.push(at);
        taken.extend(signs.iter().map(|sign| sign.at));
    } else if matches!(hand.chosen, Some(Chosen::Tile(at)) if state.tiles[at].cover == Cover::Base) {
        let new: Vec<TileId> =
            hand.stops(game).into_iter().filter(|at| state.tiles[*at].side != Some(PLAYER)).collect();
        let panels =
            |at: &&TileId| state.tiles[**at].side.is_some() && state.tiles[**at].cover == Cover::Panels;
        signs.extend(new.iter().filter(panels).map(|at| target(at, PLAYER)));
        signs.extend(new.iter().filter(|at| !panels(at) && joins(game, **at)).map(own("link", Moves::Not)));
    }
    let free = |at: &&TileId| !taken.contains(at);
    // Energy is taught with the first thing that gives or takes it.
    let energy = allows(&[Purchase::Panels, Purchase::Drill]);
    let [dark, idle] = if energy { hand.starved(game, pressed) } else { Default::default() };
    let wanted = if let Some(Press::Buy(what)) = pressed { Some(what) } else { hand.buying };
    let mut guards = hand.guards(game, wanted);
    // The tile itself has its rings, and there a sign would hide the ghost.
    guards.retain(|(at, _)| !dark.contains(at) && hand.chosen != Some(Chosen::Tile(*at)));
    let guarded = |at: &TileId| guards.iter().any(|(guarded, _)| guarded == at);
    let lamps = answers.useful.units.iter().filter(|at| !dark.contains(at) && !guarded(at));
    signs.extend(dark.iter().filter(free).map(own("dark", Moves::Flickers)));
    // What calls elsewhere is still while something is chosen.
    if hand.chosen.is_none() {
        signs.extend(lamps.filter(free).map(own("lamp", Moves::Hops)));
    }
    signs.extend(guards.iter().map(|(at, need)| own(asks(*need), Moves::Not)(at)));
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
    // Beside where a unit can go nobody asks what the land gives.
    let costs = if energy && hand.unit(game).is_none() { costs(game, hand) } else { Vec::new() };
    let idle = idle.iter().filter(|_| hand.unit(game).is_none()).map(own("energy-out", Moves::Flickers));
    // A high tower that stops nothing: the player's own once the turn has ended, a rival's now.
    let out = state.tiles.iter().enumerate().filter_map(|(at, tile)| {
        let side = tile.side.filter(|_| tile.cover == Cover::High)?;
        let (then, seen) = match side {
            PLAYER => (&answers.forecast.state, hand.unit(game).is_none()),
            _ => (state, true),
        };
        let sign = Sign { side: colour(state, side), ..own("energy-out", Moves::Flickers)(&at) };
        (seen && !lit(then, at)).then_some(sign)
    });
    let idle = idle.chain(out);
    let more: Vec<Sign> = idle.chain(costs.iter().map(own(COST, Moves::Not))).collect();
    let more: Vec<Sign> = more.into_iter().filter(|new| !signs.iter().any(|old| old.at == new.at)).collect();
    if !more.is_empty() {
        signs.extend(more);
        // No more than three kinds at one time: what a key says too goes first.
        for name in ["ore", "rubble", "lamp"] {
            let kinds: BTreeSet<&str> = signs.iter().map(|sign| sign.name).collect();
            if kinds.len() > 3 {
                signs.retain(|sign| sign.name != name);
            }
        }
    }
    // What comes with the next round, wherever nothing else calls.
    let waves = fog::coming(state).into_iter().filter(|(at, ..)| !signs.iter().any(|sign| sign.at == *at));
    let wave =
        |(at, side, rank)| Sign { side: colour(state, side), ..own(self::rank(rank), Moves::Falls)(&at) };
    signs.extend(waves.map(wave).collect::<Vec<_>>());
    signs
}

/// Whether this tile lies between two own realms.
fn joins(game: &Match, at: TileId) -> bool {
    let near =
        neighbours(game.state().n, at).iter().filter(|at| game.state().tiles[**at].side == Some(PLAYER));
    let realms = near.filter_map(|at| Some(game.answers().holding(*at)?.realm.tiles[0]));
    realms.collect::<BTreeSet<_>>().len() > 1
}

/// Own spires that take a tile its energy: those that grew since the last own turn, and all of the realm of a chosen tile.
/// Not while a base is chosen: a unit from there clears them.
fn costs(game: &Match, hand: &Hand) -> Vec<TileId> {
    let tiles = match hand.chosen {
        Some(Chosen::Tile(at)) if game.state().tiles[at].cover != Cover::Base => {
            game.answers().holding(at).map_or(&[][..], |holding| &holding.realm.tiles)
        }
        Some(_) => &[],
        None => lost::open(game).map_or(&[][..], |lost| &lost.grown),
    };
    tiles.iter().copied().filter(|at| game.state().tiles[*at].cover == Cover::Spires).collect()
}

/// "-1" and the sign of energy on night, as a card tells what a thing takes each turn. In the middle of the tile, for
/// needles are high enough to hide it.
fn draw_cost(picture: &mut Picture, energy: &Sprite, [x, y]: [i32; 2]) {
    let less = signed(income(Cover::Spires).energy - income(Cover::Empty).energy);
    let (wide, high) = (text::width(&less, false) + energy.width + 5, energy.height + 2);
    let (x, y) = (x - wide / 2, y - high / 2);
    picture.fill(x, y, wide, high, Tone::Night);
    text::line(picture, &less, x + 2, y + 3, false, Tone::Snow);
    energy.draw(picture, x + wide - energy.width - 2, y + 1, Paint::default());
}

/// Pixels to the side for the ore over a base, so that no figure of a unit behind it and no lamp of one is covered.
fn aside(stage: &Stage, state: &State, [x, y]: [i32; 2], sprite: &Sprite, hop: i32) -> i32 {
    // A lamp is as high as the ore, and both hop.
    let high = ABOVE + sprite.height + hop;
    let wide = sprite.width / 2 + 1;
    let units = (0..state.tiles.len()).filter(|id| state.tiles[*id].unit.is_some());
    let kept = units.flat_map(|id| {
        let lamp = stage.top(id).map(|[middle, top]| [middle - LAMP, top - high, middle + LAMP, top]);
        stage.figures(id).into_iter().chain(lamp)
    });
    let kept: Vec<_> = kept.filter(|[_, top, _, bottom]| y > *top && y - high <= *bottom).collect();
    let covers = |aside: i32| {
        let hits = |[left, _, right, _]: &&[i32; 4]| x + aside + wide > *left && x + aside - wide < *right;
        kept.iter().filter(hits).count()
    };
    let ways = (0..=2 * sprite.width).flat_map(|far| [far, -far]);
    ways.min_by_key(|aside| covers(*aside)).unwrap_or(0)
}

/// The unit that is ready and whose sign or body is seen at a pixel. `high`: how many times higher a sign hops.
pub(crate) fn ready(
    stage: &Stage,
    game: &Match,
    signs: &[Sign],
    high: i32,
    spot: [i32; 2],
) -> Option<TileId> {
    let units = &game.answers().useful.units;
    let sign = signs.iter().rev().filter(|sign| units.contains(&sign.at));
    let sign = sign.into_iter().find(|sign| sign.shows(stage, high, spot));
    sign.map(|sign| sign.at).or_else(|| stage.body(spot).filter(|at| units.contains(at)))
}

/// The unit that is ready and that a finger at this pixel has just missed. None if it has met another one.
pub(crate) fn missed(stage: &Stage, game: &Match, [x, y]: [i32; 2]) -> Option<TileId> {
    if stage.body([x, y]).is_some() {
        return None;
    }
    let ways = (-MISSES..=MISSES).flat_map(|down| (-MISSES..=MISSES).map(move |right| [right, down]));
    let near = ways.filter_map(|[right, down]| {
        let at = stage.body([x + right, y + down])?;
        game.answers().useful.units.contains(&at).then_some((right * right + down * down, at))
    });
    near.min().map(|(_, at)| at)
}

/// The tile whose target, or whose unit that comes down, is seen at a pixel: it hangs before the land behind it.
pub(crate) fn hangs(stage: &Stage, signs: &[Sign], high: i32, spot: [i32; 2]) -> Option<TileId> {
    let hangs = |sign: &&Sign| sign.name == "target" || sign.moves == Moves::Falls;
    signs.iter().rev().filter(hangs).find(|sign| sign.shows(stage, high, spot)).map(|sign| sign.at)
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
        if sign.name == COST {
            if let (Some(place), Some(energy)) = (stage.at(sign.at, 0.), Sheet::Signs.sprite("energy")) {
                draw_cost(picture, energy, place);
            }
            continue;
        }
        let lift = match (sign.moves, beat) {
            (Moves::Hops, Some(beat)) => high * motion::hop(beat, sign.at as u32),
            (Moves::Flickers, Some(beat)) if !motion::flicker(beat) => continue,
            (Moves::Up(up), _) => up,
            (Moves::Falls, _) => STONES as i32 * APART,
            _ => 0,
        };
        // Between the needles nobody would see it.
        let needles = sign.look == Look::Out && state.tiles[sign.at].cover == Cover::Spires;
        let top = if needles { stage.at(sign.at, NEEDLES) } else { stage.top(sign.at) };
        let (Some([x, y]), Some(sprite)) = (top, Sheet::Signs.sprite(sign.name)) else {
            continue;
        };
        let paint = Paint { side: sign.side, look: sign.look, ink: None };
        let calls = matches!(sign.name, "ore" | "energy-out");
        let x = if calls { x + aside(stage, state, [x, y], sprite, high * motion::HOP) } else { x };
        if sign.name == "energy-out" {
            // On a card: a white sign is not seen on snow.
            let (wide, high) = (sprite.width + 6, sprite.height + 4);
            let (left, top) = (x - sprite.width / 2 - 3, y - ABOVE - sprite.height - 2);
            picture.fill(left, top, wide, high, Tone::Night);
            picture.fill(left + 1, top + 1, wide - 2, high - 2, Tone::Snow);
        }
        if sign.moves == Moves::Falls {
            for stone in (0..STONES).filter(|stone| beat.is_none_or(|beat| beat / 2 % (STONES + 1) != *stone))
            {
                let low = (STONES - stone) as i32 * APART - APART / 2;
                rival::stone(picture, [x, y - low], Side::ALL[sign.side as usize]);
            }
        }
        sprite.draw(picture, x - sprite.width / 2, y - ABOVE - sprite.height - lift, paint);
    }
}

#[cfg(test)]
mod tests {
    use rules::{Level, campaign};

    use super::*;
    use crate::Screen;
    use crate::play::hud::Zones;
    use crate::play::stage::Room;
    use crate::play::table::{PHONE, Table};
    use crate::play::{Play, means};

    #[test]
    fn a_tap_on_a_unit_that_comes_down_means_its_tile() {
        let mut table = Table::on(PHONE, None, Play::start(58, false));
        while fog::coming(table.game().state()).is_empty() {
            table.end();
        }
        let (at, ..) = fog::coming(table.game().state())[0];
        table.play.stage.as_mut().unwrap().turn_to(at);
        table.wait();
        let stage = table.play.stage.as_ref().unwrap();
        let [x, top] = stage.top(at).unwrap();
        let tap = stage.under([x, top - ABOVE - STONES as i32 * APART - 4]).unwrap();
        assert_ne!(tap.tile, Some(at), "the sign hangs before other land");
        assert_eq!(means(table.game(), stage, &Hand::default(), &table.play.teach, tap), Some(at));
    }

    #[test]
    fn a_finger_that_misses_a_unit_by_two_pixels_means_it() {
        let table = Table::on(PHONE, None, Play::start(58, false));
        let stage = table.play.stage.as_ref().unwrap();
        let units = &table.game().answers().useful.units;
        let mut seen = 0;
        for &at in units {
            for [left, top, _, bottom] in stage.figures(at) {
                let y = (top + bottom) / 2;
                let Some(edge) = (left - 4..left + 8).find(|x| stage.body([*x, y]) == Some(at)) else {
                    continue;
                };
                let spot = [edge - MISSES, y];
                if stage.body(spot).is_some() {
                    continue;
                }
                let tap = stage.under(spot).unwrap();
                let meant = means(table.game(), stage, &Hand::default(), &table.play.teach, tap);
                assert!(meant.is_some_and(|at| units.contains(&at)), "{at}: {spot:?} is {meant:?}");
                seen += 1;
            }
        }
        assert!(seen > 2, "{seen}");
    }

    #[test]
    fn the_ore_over_a_base_covers_no_figure_beside_it() {
        // The base of basalt, and that of the officers.
        for id in [33, 51] {
            let level = rules::planets().iter().find(|level| level.id == id).unwrap();
            let first = &level.first;
            let own = |tile: &rules::Tile| tile.cover == Cover::Base && tile.side == Some(PLAYER);
            let base = first.tiles.iter().position(own).unwrap();
            let unit = first.tiles.iter().find_map(|tile| tile.unit);
            let (name, side) = ("ore", PLAYER as u8);
            let ore = [Sign { at: base, name, side, moves: Moves::Hops, look: Look::Plain }];
            for at in neighbours(first.n, base).iter().copied().filter(|at| first.tiles[*at].land) {
                let mut state = first.clone();
                state.tiles.iter_mut().for_each(|tile| tile.unit = None);
                state.tiles[at].unit = unit;
                let mut stage = Stage::new(&state);
                let zones = Zones::new(&Screen { width: 780, height: 1688, density: 2., covered: [0.; 4] });
                stage.step(0., Room::of(&zones), true);
                let figures = stage.figures(at);
                assert_eq!(figures.len(), 3);
                for beat in 0..12 {
                    let mut picture =
                        Picture::new(zones.width as usize, zones.height as usize, Tone::Glacier);
                    draw(&mut picture, &stage, &state, &ore, Some(beat), 1);
                    for [left, top, right, bottom] in &figures {
                        let free = |y: i32| {
                            let row = y as usize * picture.width;
                            picture.tones[row + *left as usize..=row + *right as usize]
                                .iter()
                                .all(|tone| *tone == Tone::Glacier)
                        };
                        assert!((*top..=*bottom).all(free), "a unit on {at} of planet {}", level.id);
                    }
                }
            }
        }
    }

    #[test]
    fn who_plays_on_while_the_win_is_offered_sees_the_signs() {
        let state = "planet 3\nland 2 3 5 6 8 15 33-42 63 65 66 68 73 87 88\nsides red blue\n\
                     goal land 40 turns 1\nred 2 3 5 6 8 36-42 66 87\nblue 15 34 35\nbase 34 40\npanels 6\n\
                     store 40 6 9\nred rank3 36";
        let game = Match::start(&Level { first: state.parse().unwrap(), ..campaign().swap_remove(10) });
        assert!(game.answers().forecast.wins);
        let at = |name, hand| {
            let signs = signs(&game, &hand, None).into_iter().filter(|sign| sign.name == name);
            signs.map(|sign| sign.at).collect::<Vec<_>>()
        };
        assert_eq!(at("lamp", Hand::default()), [36]);
        let targets = at("target", Hand { chosen: Some(Chosen::Unit(36)), ..Hand::default() });
        assert!(!targets.is_empty());
        assert_eq!(targets, game.answers().ways(36).unwrap().fight);
    }
}
