//! Planets for free play. Every side sees the same land: the ball turned or mirrored lays one side on the next.

use std::collections::{HashSet, VecDeque};
use std::sync::OnceLock;

use crate::board::neighbours;
use crate::level::{LOGICS, Level, Logic, Rival, read_levels};
use crate::random::Random;
use crate::skill::Skill;
use crate::state::{Side, State, TileId};
use crate::text::name;

/// The lowest number of a free planet. No level of the campaign comes near it.
pub const FREE: u32 = 1_000_000;
/// By size and sides: steps from a base to the nearest other one, and to the middle. As far apart as all of
/// them lie within 50° of the middle, so that the first view holds them.
const SEATS: [[(usize, usize); 3]; 3] =
    [[(6, 3), (5, 3), (3, 3)], [(7, 4), (6, 4), (4, 4)], [(8, 4), (8, 4), (5, 4)]];
/// Percent of the ball that is land, one of these.
const LAND: [u32; 5] = [36, 38, 40, 42, 44];
/// One tile of land in so many carries spires.
const WILD: usize = 9;
/// Groups of spires that are tried, where there is hardly room for them.
const TRIES: usize = 20;

/// How the rivals think and how hostile they are, by how sharp they are.
const SHARP: [(Logic, u32); 3] = [(Logic::Random, 30), (Logic::Short, 40), (Logic::Greedy, 50)];

/// What can be learnt there. No draw hangs on it: a number stays the same planet.
const SKILLS: &str = "rank2 rank3 panels crossing again drill harvest deep tower high gate walk ram landing \
                      bright ember gardener salvage barter callup";

/// A try on the planet of a week has this and the number of its week for its number: no other level comes near it.
pub const WEEK: u32 = 9_000_000;
/// One planet for each week of three years: its number in free play, and its `par`.
const WEEKS: &str = include_str!("../levels/weeks.txt");

/// The planets of the weeks, each with its `par`. After the last week the first comes again.
pub fn weeks() -> impl Iterator<Item = (Free, u32)> {
    WEEKS.lines().filter(|line| !line.starts_with('#')).map(|line| {
        let read = |(free, par): (&str, &str)| Some((Free::of(free.parse().ok()?)?, par.parse().ok()?));
        line.split_once(' ').and_then(read).expect("a line is a number of free play and a `par`")
    })
}

/// The planet of the week with this number. It is another match than in free play, the same for everybody.
pub fn weekly(week: u32) -> Level {
    let at = week as usize % weeks().count();
    let (free, par) = weeks().nth(at).expect("it is one of them");
    let level = free.level();
    let id = WEEK + week;
    let random = Random(id.wrapping_mul(0x9e37_79b9) as i32);
    // It was measured with these, and all versions of the game play the same one.
    let skills = Skill::FIRST.to_vec();
    Level { id, par: Some(par), first: State { random, skills, ..level.first }, ..level }
}

/// What the seven digits of a number say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Free {
    /// 4 to 6.
    pub size: u32,
    /// 1 to 3.
    pub rivals: u32,
    /// 1 to 3.
    pub sharp: u32,
    /// 0 to 9999.
    pub planet: u32,
}

impl Free {
    /// The digits a number can go on with.
    pub fn digits(typed: &[u32]) -> std::ops::RangeInclusive<u32> {
        match typed {
            [] => 4..=6,
            [_] | [_, _] => 1..=3,
            _ => 0..=9,
        }
    }

    /// None where no planet has this number.
    pub fn of(number: u32) -> Option<Free> {
        let digits = [number / FREE, number / 100_000 % 10, number / 10_000 % 10];
        let [size, rivals, sharp] = digits;
        let fits = (0..3).all(|place| Self::digits(&digits[..place]).contains(&digits[place]));
        fits.then_some(Free { size, rivals, sharp, planet: number % 10_000 })
    }

    pub fn number(self) -> u32 {
        self.size * FREE + self.rivals * 100_000 + self.sharp * 10_000 + self.planet
    }

    /// The planet, the same everywhere.
    pub fn level(self) -> Level {
        self.told(self.number(), "goal land 60 turns 3\n")
    }

    /// Who plays there, red first.
    pub(crate) fn sides(self) -> &'static [&'static str] {
        match self.rivals {
            1 => &["red", "blue"],
            2 => &["red", "yellow", "green"],
            _ => &["red", "yellow", "green", "blue"],
        }
    }

    /// The same land as another level: its number, and its goal and all else that is not land.
    pub(crate) fn told(self, id: u32, more: &str) -> Level {
        let n = self.size as usize;
        let mut random = Random(self.number().wrapping_mul(0x9e37_79b9) as i32);
        let map = Map::new(n, self.rivals as usize + 1, &mut random);
        let (logic, hostility) = SHARP[self.sharp as usize - 1];
        let logic = name(&LOGICS, logic);
        let list =
            |tiles: &mut dyn Iterator<Item = TileId>| tiles.map(|at| format!(" {at}")).collect::<String>();
        let marked = |marks: &[bool]| list(&mut (0..marks.len()).filter(|at| marks[*at]));
        let mut text = format!(
            "level {id}\nplanet {n}\nallow unit\nskills {SKILLS}\nspread 10\nland{}\nspires{}\n{more}",
            marked(&map.land),
            marked(&map.spires),
        );
        for (side, home) in self.sides().iter().zip(&map.homes) {
            let [base, unit] = *home;
            let own = list(&mut neighbours(n, base).iter().copied().chain([base]));
            text += &format!("{side}{own}\nbase {base}\n{side} rank1 {unit}\n");
            if *side != "red" {
                text += &format!("rival {side} {logic} hostility {hostility}\n");
            }
        }
        read_levels(&text).expect("a made planet is a level").remove(0)
    }
}

/// Who plays this side of a free planet, as sharp as this: 1 to 3.
pub fn rival(side: Side, sharp: u32) -> Rival {
    let (logic, hostility) = SHARP[sharp as usize - 1];
    Rival { side, hostility, logic }
}

struct Map {
    land: Vec<bool>,
    spires: Vec<bool>,
    /// The base and the unit of each side.
    homes: Vec<[TileId; 2]>,
}

impl Map {
    fn new(n: usize, sides: usize, random: &mut Random) -> Map {
        let count = 10 * n * n + 2;
        let same = same(n, sides);
        let orbit = |at: TileId| same.iter().map(move |way| way[at]);
        // The sides sit around the place that moves least.
        let moves = |at: &TileId| {
            let far = steps(n, *at);
            orbit(*at).map(|to| far[to]).sum::<usize>()
        };
        let pole = (0..count).min_by_key(moves);
        let poles: Vec<Vec<usize>> =
            orbit(pole.expect("a planet has tiles")).map(|at| steps(n, at)).collect();
        let from_pole = &poles[0];
        let base = random.pick(&seats(n, same, &poles));
        let bases: Vec<TileId> = orbit(base).collect();
        let far: Vec<Vec<usize>> = bases.iter().map(|&base| steps(n, base)).collect();
        let nearest = |at: TileId| far.iter().map(|far| far[at]).min().unwrap_or(0);
        let front = neighbours(n, base).iter().copied().min_by_key(|&at| (from_pole[at], at));
        let homes = same.iter().map(|way| [way[base], way[front.expect("a tile has neighbours")]]).collect();

        let mut land = vec![false; count];
        let add = |land: &mut Vec<bool>, at: TileId| orbit(at).for_each(|to| land[to] = true);
        add(&mut land, base);
        neighbours(n, base).iter().for_each(|&at| add(&mut land, at));
        // All ways lead over the middle.
        let mut at = base;
        while from_pole[at] > 0 {
            let nearer: Vec<TileId> =
                neighbours(n, at).iter().copied().filter(|&near| from_pole[near] < from_pole[at]).collect();
            at = random.pick(&nearer);
            add(&mut land, at);
        }
        // A strait between the sides leaves only that way as a bridge.
        let strait = random.chance(40);
        let dry = |at: TileId| {
            let mut near: Vec<usize> = far.iter().map(|far| far[at]).collect();
            near.sort_unstable();
            2 * from_pole[at] <= 3 * n && (!strait || near[1] - near[0] > 1)
        };
        let wanted = count * random.pick(&LAND) as usize / 100;
        while land.iter().filter(|land| **land).count() < wanted {
            let touches = |at: TileId| neighbours(n, at).iter().filter(|&&near| land[near]).count();
            // The more land around it, the likelier: a shore with bays, no threads.
            let shore: Vec<TileId> = (0..count)
                .filter(|&at| !land[at] && dry(at))
                .flat_map(|at| std::iter::repeat_n(at, touches(at)))
                .collect();
            if shore.is_empty() {
                break;
            }
            let at = random.pick(&shore);
            add(&mut land, at);
        }

        let mut spires = vec![false; count];
        let wild: Vec<TileId> =
            (0..count).filter(|&at| land[at] && nearest(at) > 2 && from_pole[at] > 0).collect();
        let most = land.iter().filter(|land| **land).count() / WILD;
        for _ in 0..TRIES {
            if wild.is_empty() || spires.iter().filter(|spires| **spires).count() >= most {
                break;
            }
            let mut at = random.pick(&wild);
            for _ in 0..random.pick(&[2, 3, 4]) {
                add(&mut spires, at);
                let beside: Vec<TileId> =
                    neighbours(n, at).iter().copied().filter(|near| wild.contains(near)).collect();
                if beside.is_empty() {
                    break;
                }
                at = random.pick(&beside);
            }
        }
        Map { land, spires, homes }
    }
}

/// Where the first base may stand. `poles`: the steps from each tile in the middle.
fn seats(n: usize, same: &[Vec<TileId>], poles: &[Vec<usize>]) -> Vec<TileId> {
    let (apart, away) = SEATS[n - 4][same.len() - 2];
    let fits = |&at: &TileId| {
        let near = |at: TileId| poles.iter().map(move |far| far[at]);
        if neighbours(n, at).len() < 6 || near(at).max() != Some(away) {
            return false;
        }
        // On the smallest ball the straight way outwards ends farther off than the others with as many steps.
        let ring: usize = neighbours(n, at).iter().filter_map(|&beside| near(beside).min()).sum();
        let far = steps(n, at);
        (n > 4 || ring <= 6 * away) && same[1..].iter().map(|way| far[way[at]]).min() == Some(apart)
    };
    (0..poles[0].len()).filter(fits).collect()
}

/// Steps from this tile to each.
fn steps(n: usize, from: TileId) -> Vec<usize> {
    let mut steps = vec![usize::MAX; 10 * n * n + 2];
    steps[from] = 0;
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        for &near in neighbours(n, at) {
            if steps[near] == usize::MAX {
                steps[near] = steps[at] + 1;
                queue.push_back(near);
            }
        }
    }
    steps
}

/// Where each tile comes to lie when the first side is laid on each side. The first way changes nothing. Looked for once:
/// the map of the open sky makes many planets.
fn same(n: usize, sides: usize) -> &'static [Vec<TileId>] {
    static ALL: [OnceLock<Vec<Vec<TileId>>>; 9] = [const { OnceLock::new() }; 9];
    ALL[(n - 4) * 3 + sides - 2].get_or_init(|| find_same(n, sides))
}

fn find_same(n: usize, sides: usize) -> Vec<Vec<TileId>> {
    let all = || ways(n);
    let still: Vec<TileId> = (0..10 * n * n + 2).collect();
    let then = |first: &[TileId], next: &[TileId]| first.iter().map(|&at| next[at]).collect::<Vec<_>>();
    let twice = |way: &[TileId]| then(way, way);
    let stays = |way: &[TileId]| still.iter().filter(|&&at| way[at] == at).count();
    // Half a turn moves the tiles at its poles by a step at most, a mirror leaves a whole ring where it is.
    let half = |way: &Vec<TileId>| {
        let near = |&at: &TileId| way[at] == at || neighbours(n, at).contains(&way[at]);
        stays(way) <= 2 && twice(way) == still && still.iter().any(near)
    };
    let mirror = |way: &Vec<TileId>| stays(way) > 2 && *way != still && twice(way) == still;
    let first = |way: Option<Vec<TileId>>| way.expect("the ball has all of them");
    match sides {
        2 => vec![still.clone(), first(all().find(half))],
        3 => {
            let third = |way: &Vec<TileId>| *way != still && then(&twice(way), way) == still;
            let third = first(all().find(third));
            vec![still.clone(), third.clone(), twice(&third)]
        }
        _ => {
            let one = first(all().find(mirror));
            let across = |way: &Vec<TileId>| mirror(way) && half(&then(&one, way));
            let other = first(all().find(across));
            vec![still.clone(), one.clone(), then(&one, &other), other]
        }
    }
}

/// All 120 ways to turn or mirror the ball so that each tile lies on a tile.
fn ways(n: usize) -> impl Iterator<Item = Vec<TileId>> {
    let count = 10 * n * n + 2;
    let corners = (0..count).filter(move |&at| neighbours(n, at).len() == 5);
    let both = move |a: TileId, b: TileId| {
        neighbours(n, a).iter().copied().filter(move |c| neighbours(n, b).contains(c))
    };
    let flags =
        move |a: TileId| neighbours(n, a).iter().flat_map(move |&b| both(a, b).map(move |c| [a, b, c]));
    let from = corners.clone().flat_map(flags).next().expect("a ball has corners");
    let way = move |to: [TileId; 3]| {
        let mut way = vec![count; count];
        from.iter().zip(to).for_each(|(&at, to)| way[at] = to);
        let (mut open, mut met) = (vec![from], HashSet::new());
        while let Some(three) = open.pop() {
            let mut known = three;
            known.sort_unstable();
            if !met.insert(known) {
                continue;
            }
            for turn in 0..3 {
                let [a, b, c] = [0, 1, 2].map(|i| three[(turn + i) % 3]);
                let next = both(a, b).find(|&d| d != c).expect("two tiles lie at each edge");
                way[next] = both(way[a], way[b]).find(|&d| d != way[c]).expect("two tiles lie at each edge");
                open.push([a, b, next]);
            }
        }
        way
    };
    corners.flat_map(flags).map(way)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Rank;

    #[test]
    fn the_planet_of_a_week_keeps_the_first_ten_skills() {
        assert!((0..3).all(|week| weekly(week).first.skills == Skill::FIRST));
    }

    #[test]
    fn there_are_120_ways_and_each_keeps_the_neighbours() {
        let ways: Vec<_> = ways(3).collect();
        assert_eq!(ways.len(), 120);
        for way in ways {
            for at in 0..way.len() {
                assert!(neighbours(3, at).iter().all(|&near| neighbours(3, way[at]).contains(&way[near])));
            }
        }
    }

    #[test]
    fn a_number_is_read_as_it_is_written() {
        for number in [4_110_000, 4_239_999, 4_310_000, 5_230_471, 6_330_001] {
            assert_eq!(Free::of(number).unwrap().number(), number);
        }
        for number in [18, 3_110_000, 5_010_000, 5_140_000, 7_110_000, u32::MAX] {
            assert_eq!(Free::of(number), None, "{number}");
        }
    }

    #[test]
    fn every_side_sees_the_same_land() {
        for size in Free::digits(&[]) {
            for (rivals, planet) in Free::digits(&[size]).flat_map(|rivals| (0..20).map(move |p| (rivals, p)))
            {
                let first = Free { size, rivals, sharp: 1, planet }.level().first;
                let n = size as usize;
                // How many tiles of each kind lie so many steps away.
                let seen = |base: TileId| {
                    let mut seen = std::collections::BTreeMap::new();
                    for (tile, steps) in first.tiles.iter().zip(steps(n, base)) {
                        let own = tile.side == first.tiles[base].side;
                        let what = (steps, tile.land, tile.cover as u8, own, tile.unit.is_some());
                        *seen.entry(what).or_insert(0) += 1;
                    }
                    seen
                };
                let mut bases = first.stores.keys();
                let one = seen(*bases.next().unwrap());
                assert!(bases.all(|base| seen(*base) == one), "{size} {rivals} {planet}");
                assert_eq!(first.stores.len(), rivals as usize + 1);
                assert!(first.tiles.iter().filter_map(|tile| tile.unit).all(|unit| unit.rank == Rank::One));
                assert_eq!(first.skills, Skill::ALL);
            }
        }
    }

    /// If this changes, two people with the same number play on two planets.
    #[test]
    fn a_number_gives_the_same_planet_everywhere() {
        let sum = |free: Free| {
            let mut first = free.level().first;
            // The skills are no part of the planet.
            first.skills.clear();
            let text = first.to_string();
            text.bytes().fold(0u32, |sum, byte| (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193))
        };
        let first = Free { size: 4, rivals: 1, sharp: 1, planet: 1 };
        let tiles = first.level().first.tiles;
        let land: Vec<TileId> = (0..tiles.len()).filter(|at| tiles[*at].land).collect();
        assert_eq!(land[..12], [2, 6, 7, 10, 11, 12, 13, 14, 16, 17, 18, 19]);
        assert_eq!(land.len(), 59);
        let all = [4_239_999, 5_130_471, 5_230_471, 6_330_001].map(|number| sum(Free::of(number).unwrap()));
        assert_eq!(all, [3622278483, 1511398844, 3120973829, 505920221]);
    }
}
