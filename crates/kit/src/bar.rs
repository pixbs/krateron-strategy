//! The goal in the middle above: a bar of stones, or plates that light up.

use crate::column::{Place, plate};
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

const STONE: i32 = 9;
/// The stones of the side whose turn it is.
const TALL: i32 = 13;

/// A stone for each tile, or for each 2 or 3 where the room is short.
#[derive(Clone, Copy, Debug)]
pub struct Land<'a> {
    pub tiles: i32,
    /// Sides and their tiles, the player first.
    pub sides: &'a [(u8, i32)],
    pub turn: u8,
    /// So many tiles are wanted. None: no mark below the bar.
    pub goal: Option<i32>,
    /// Wanted is that the others have none: the mark is a target, below their stones.
    pub hunts: bool,
    /// So many turns the goal has to be held, and was.
    pub turns: i32,
    pub held: i32,
    /// A side that holds the goal as well, and for how many turns: its mark counts from the other end.
    pub rival: Option<(u8, i32)>,
}

impl Land<'_> {
    /// `room`: how wide it may be. Gives the place of the bar.
    pub fn draw(&self, picture: &mut Picture, middle: i32, y: i32, room: i32) -> Place {
        let each = shared(self.tiles * 3, room - 1).max(1);
        let stones = shared(self.tiles, each).max(1);
        let step = (room - 1) / stones;
        let width = stones * step + 1;
        let x = middle - width / 2;
        let counts = self.counts(each, stones);
        let mine = counts.first().copied().unwrap_or(0);
        let others: i32 = counts.iter().skip(1).sum();

        for i in mine..stones - others {
            stone(picture, [x + i * step, y + TALL - STONE, step + 1, STONE], None);
        }
        // The tall stones come last: their edges lie over those of the neighbours.
        for tall in [false, true] {
            let mut at = 0;
            for (i, (&(side, _), &count)) in self.sides.iter().zip(&counts).enumerate() {
                if i == 1 {
                    at = stones - others;
                }
                let height = if tall { TALL } else { STONE };
                for k in (at..at + count).filter(|_| (side == self.turn) == tall) {
                    let place = [x + k * step, y + TALL - height, step + 1, height];
                    stone(picture, place, Some(side));
                }
                at += count;
            }
        }
        if self.hunts {
            let target = sign("target");
            let at = x + stones * step - (others * step + target.width) / 2;
            let paint = Paint { side: self.sides[0].0, ..Paint::default() };
            target.draw(picture, at, y + TALL + 2, paint);
        } else if let Some(goal) = self.goal {
            let at = x + shared(goal, each) * step;
            sign("goal").draw(picture, at - 3, y + TALL, Paint::default());
            for k in 0..self.turns {
                let turn = sign(if k < self.held { "turn-held" } else { "turn" });
                turn.draw(picture, at + 7 + k * 11, y + 14, Paint::default());
            }
            if let Some((side, held)) = self.rival {
                let (at, paint) =
                    (x + (stones - shared(goal, each)) * step, Paint { side, ..Paint::default() });
                sign("goal").draw(picture, at - 3, y + TALL, paint);
                for k in 0..self.turns {
                    let turn = sign(if k < held { "turn-held" } else { "turn" });
                    turn.draw(picture, at - 7 - turn.width - k * 11, y + 14, paint);
                }
            }
        }
        [x, y, width, TALL]
    }

    /// The stones of each side. Who has a tile has a stone, so the largest gives way where all are taken.
    fn counts(&self, each: i32, stones: i32) -> Vec<i32> {
        let count = |tiles: i32| if tiles > 0 { (tiles / each).max(1) } else { 0 };
        let mut counts: Vec<i32> = self.sides.iter().map(|(_, tiles)| count(*tiles)).collect();
        for _ in stones..counts.iter().sum() {
            if let Some(largest) = counts.iter_mut().max() {
                *largest -= 1;
            }
        }
        counts
    }
}

/// Divided, and rounded up.
fn shared(number: i32, by: i32) -> i32 {
    (number + by - 1) / by
}

/// A side has as many cuts as it has sides before it: so it is known without its colour.
pub fn stone(picture: &mut Picture, [x, y, width, height]: Place, side: Option<u8>) {
    picture.fill(x, y, width, height, Tone::Night);
    let ground = side.map_or(Tone::Snow, Tone::side);
    picture.fill(x + 1, y + 1, width - 2, height - 2, ground);
    let cuts = side.map_or(0, i32::from);
    let free = height - 2 - cuts;
    for cut in 1..=cuts {
        let above = (2 * cut * free + cuts + 1) / (2 * (cuts + 1));
        picture.fill(x + 1, y + above + cut, width - 2, 1, Tone::Night);
    }
}

/// As many plates as are wanted, lit by what comes in. Gives their place.
pub fn income(picture: &mut Picture, middle: i32, y: i32, kind: &Sprite, wanted: i32, comes: i32) -> Place {
    let width = wanted * 19 + 1;
    let x = middle - width / 2;
    for i in 0..wanted {
        let off = i >= comes;
        let left = x + i * 19;
        plate(picture, [left, y, 20, 17], off);
        let look = if off { Look::Off } else { Look::Plain };
        let paint = Paint { look, ..Paint::default() };
        kind.draw(picture, left + 10 - kind.width / 2, y + 3, paint);
    }
    sign("goal").draw(picture, x + width - 4, y + 17, Paint::default());
    // It is what comes each turn, as in the store, and not what is there.
    text::line(picture, "+", x - 14, y + 1, true, Tone::Snow);
    [x, y, width, 17]
}

fn sign(name: &str) -> &'static Sprite {
    Sheet::Signs.sprite(name).expect("the file has this sign")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_has_a_tile_has_a_stone() {
        let land = |sides| Land {
            tiles: 102,
            sides,
            turn: 0,
            goal: None,
            hunts: false,
            turns: 0,
            held: 0,
            rival: None,
        };
        assert_eq!(land(&[(0, 100), (1, 1), (3, 1)]).counts(3, 34), [32, 1, 1]);
        assert_eq!(land(&[(0, 50), (1, 0), (3, 2)]).counts(3, 34), [16, 0, 1]);
    }
}
