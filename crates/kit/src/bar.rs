//! The goal in the middle above: a bar of stones, or plates that light up.

use crate::column::{Place, plate};
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

/// Between the two lines of night of the bar.
const HIGH: i32 = 6;
/// A lamp of the flag, and the way to the next one.
const LAMP: i32 = 5;

/// A stone for each tile, or for each 2 or 3 where the room is short.
#[derive(Clone, Copy, Debug)]
pub struct Land<'a> {
    pub tiles: i32,
    /// Sides and their tiles, the player first.
    pub sides: &'a [(u8, i32)],
    /// So many tiles are wanted. None: no flag below the bar.
    pub goal: Option<i32>,
    /// Wanted is that the others have none: the mark is a target, below their stones.
    pub hunts: bool,
    /// So many turns the goal has to be held, and was.
    pub turns: i32,
    pub held: i32,
    /// A side that holds the goal as well, and for how many turns: its flag counts from the other end.
    pub rival: Option<(u8, i32)>,
}

impl Land<'_> {
    /// All of this width is filled. A line of night goes around it.
    pub fn draw(&self, picture: &mut Picture, [x, y, width]: [i32; 3]) {
        let each = shared(self.tiles * 3, width + 1).max(1);
        let stones = shared(self.tiles, each).max(1);
        let edge = |i: i32| x - 1 + i * (width + 1) / stones;
        let counts = self.counts(each, stones);
        let others: i32 = counts.iter().skip(1).sum();
        // Two are told apart by their ends of the bar, more of them by their cuts too.
        let cut = self.sides.len() > 2;
        let mut owners = vec![None; stones as usize];
        let mut at = 0;
        for (i, (&(side, _), &count)) in self.sides.iter().zip(&counts).enumerate() {
            at = if i == 1 { stones - others } else { at };
            owners.iter_mut().skip(at as usize).take(count as usize).for_each(|owner| *owner = Some(side));
            at += count;
        }
        for (i, owner) in (0..).zip(owners) {
            let place = [edge(i), y - 1, edge(i + 1) - edge(i) + 1, HIGH + 2];
            stone(picture, place, owner.filter(|_| cut));
            if let Some(side) = owner.filter(|_| !cut) {
                picture.fill(place[0] + 1, y, place[2] - 2, HIGH, Tone::side(side));
            }
        }
        if self.hunts {
            let target = sign("target");
            let at = edge(stones) - (edge(stones) - edge(stones - others) + target.width) / 2;
            target.draw(picture, at, y + HIGH + 3, Paint { side: self.sides[0].0, ..Paint::default() });
        } else if let Some(goal) = self.goal {
            let mut flag = |at: i32, side: u8, held: i32, left: bool| {
                let wide = 11 + self.turns * (LAMP + 2);
                // It hangs on its line, on the side where the bar goes on.
                let left = if left { at - wide >= x } else { at + wide > x + width };
                let from = if left { at - wide } else { at };
                picture.fill(at, y - 3, 1, HIGH + 6, Tone::Night);
                picture.fill(from, y + HIGH + 1, wide + 1, 11, Tone::Night);
                sign("goal").draw(picture, from + 2, y + HIGH + 2, Paint { side, ..Paint::default() });
                for k in 0..self.turns {
                    let tone = if k < held { Tone::side(side) } else { Tone::Shade };
                    picture.fill(from + 11 + k * (LAMP + 2), y + HIGH + 4, LAMP, LAMP, tone);
                }
            };
            let far = shared(goal, each).min(stones);
            flag(edge(far), self.sides[0].0, self.held, false);
            if let Some((side, held)) = self.rival {
                flag(edge(stones - far), side, held, true);
            }
        }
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

/// Before the plates: the plus and the way to them.
const PLUS: i32 = 14;

/// As many plates as are wanted, lit by what comes in, narrower where the room is short. Gives their place.
pub fn income(
    picture: &mut Picture,
    [x, y, room]: [i32; 3],
    kind: &Sprite,
    wanted: i32,
    comes: i32,
) -> Place {
    let step = 19.min((room - PLUS - 1) / wanted);
    let width = wanted * step + 1;
    let x = (x + (room - width) / 2).max(x + PLUS);
    for i in 0..wanted {
        let off = i >= comes;
        let left = x + i * step;
        plate(picture, [left, y, step + 1, 17], off);
        let look = if off { Look::Off } else { Look::Plain };
        let paint = Paint { look, ..Paint::default() };
        kind.draw(picture, left + (step + 1) / 2 - kind.width / 2, y + 3, paint);
    }
    sign("goal").draw(picture, x + width - 4, y + 17, Paint::default());
    // It is what comes each turn, as in the store, and not what is there.
    text::line(picture, "+", x - PLUS, y + 1, true, Tone::Snow);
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
        let land =
            |sides| Land { tiles: 102, sides, goal: None, hunts: false, turns: 0, held: 0, rival: None };
        assert_eq!(land(&[(0, 100), (1, 1), (3, 1)]).counts(3, 34), [32, 1, 1]);
        assert_eq!(land(&[(0, 50), (1, 0), (3, 2)]).counts(3, 34), [16, 0, 1]);
    }
}
