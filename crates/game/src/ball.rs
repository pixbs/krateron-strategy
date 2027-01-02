//! A planet as a ball of spots, as small as a sign: whose land lies where, and the bases.

use kit::{Picture, Tone};
use planet::build::sphere::{Point3, Tile, dot, length, sphere, sub, tile_at};
use planet::{Vec3, between};
use rules::{Cover, Logic, Rival, State, campaign};

use crate::match_::PLAYER;
use crate::place::{Place, Still};
use crate::scenes::Scene;

/// A pixel, right of and below the middle of the ball.
pub(crate) type Spot = (i32, i32, Tone);

/// The ground of all planets of one size.
pub(crate) struct Ball {
    tiles: Vec<Tile>,
}

impl Ball {
    pub fn new(n: usize) -> Self {
        Self { tiles: sphere(n) }
    }

    /// `view`: right, up and the middle of what is seen, as from `Stage::view` or [`opens`]. `radius`: pixels from
    /// the middle to the edge. The night side and the line of the air lie up to 4 pixels outside.
    pub fn spots(&self, state: &State, view: [Vec3; 3], radius: i32) -> Vec<Spot> {
        self.rim(state, view, radius, radius + 4)
    }

    /// Where the middle of a tile lies.
    pub fn up(&self, id: usize) -> Vec3 {
        let [x, y, z] = self.tiles[id].ground.up.map(|v| v as f32);
        Vec3::new(x, y, z)
    }

    /// The same down to this row, for one so large that only its upper rim is seen.
    pub fn rim(&self, state: &State, view: [Vec3; 3], radius: i32, low: i32) -> Vec<Spot> {
        let [right, up, middle] = view.map(point);
        let size = f64::from(radius) + 0.5;
        let core = self.tiles[0].room / self.tiles[0].ground.radius * 0.6;
        let mut near = tile_at(&self.tiles, middle, None);
        let mut spots = around(radius, true, low);
        for (x, y) in disc(radius).take_while(|(_, y)| *y <= low) {
            let (a, b) = (f64::from(x) / size, f64::from(-y) / size);
            let c = (1. - a * a - b * b).max(0.).sqrt();
            let to: Point3 = std::array::from_fn(|i| right[i] * a + up[i] * b + middle[i] * c);
            // From one pixel to the next it can be more than one tile.
            loop {
                let next = tile_at(&self.tiles, to, Some(near));
                if next.id == near.id {
                    break;
                }
                near = next;
            }
            let tile = &state.tiles[near.id];
            let tone = match tile.side {
                _ if !tile.land && sun(a, b) > 0.66 && (0.8..0.92).contains(&a.hypot(b)) => Tone::Glacier,
                _ if !tile.land => Tone::Night,
                // Only its heart is dark, and it keeps its colour at night: so one sees whose it is, even at the sea.
                Some(side) if tile.cover == Cover::Base => {
                    let at = near.ground.up;
                    let [i, k] = [dot(at, right), -dot(at, up)].map(|far| (far * size).floor() as i32);
                    // Two pixels wide on the smallest tiles too.
                    let small = (i..i + 2).contains(&x) && (k..k + 2).contains(&y);
                    let dark = small || length(sub(at, to)) < core;
                    if dark { Tone::Night } else { Tone::side(side as u8) }
                }
                // A clean line between dark land and the night side of the rim.
                _ if a.hypot(b) * size > size - 1. && sun(a, b) < -0.2 => Tone::Night,
                _ if a * 0.24 + b * 0.2 + c * 0.95 < 0.42 && sun(a, b) < 0. => Tone::Shade,
                Some(side) => Tone::side(side as u8),
                None if tile.cover == Cover::Spires => Tone::Shade,
                None => Tone::Snow,
            };
            spots.push((x, y, tone));
        }
        spots
    }
}

/// A planet that cannot be played yet: a ball of shade with its night side.
pub(crate) fn closed(radius: i32) -> Vec<Spot> {
    let size = f64::from(radius) + 0.5;
    let night = |x: i32, y: i32| sun(f64::from(x) / size, f64::from(-y) / size) < -0.42;
    let ball = disc(radius).map(|(x, y)| (x, y, if night(x, y) { Tone::Night } else { Tone::Shade }));
    around(radius, false, radius + 4).into_iter().chain(ball).collect()
}

pub(crate) fn draw(picture: &mut Picture, spots: &[Spot], [x, y]: [i32; 2]) {
    for &(right, down, tone) in spots {
        picture.set(x + right, y + down, tone);
    }
}

/// The sky around a planet that is drawn already becomes space: night with stars, some of which blink.
/// `is_sky`: whether this pixel shows a cloud or the plain sky.
pub(crate) fn sky(picture: &mut Picture, seconds: f64, is_sky: impl Fn(i32, i32) -> bool) {
    let (width, height) = (picture.width, picture.height);
    let mut space = vec![false; width * height];
    let mut todo = vec![0, width - 1, width * (height - 1), width * height - 1];
    while let Some(at) = todo.pop() {
        let (x, y) = (at % width, at / width);
        if space[at] || picture.tones[at] != picture.sky && !is_sky(x as i32, y as i32) {
            continue;
        }
        (picture.tones[at], space[at]) = (Tone::Night, true);
        let near = [(x > 0, 1), (y > 0, width)].map(|(is, step)| is.then(|| at - step));
        let far = [(x + 1 < width, 1), (y + 1 < height, width)].map(|(is, step)| is.then(|| at + step));
        todo.extend(near.into_iter().chain(far).flatten());
    }
    picture.sky = Tone::Night;
    let mut seed = 1_u32;
    let mut next = |most: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 12) as usize % most
    };
    let bright = picture.quiet(Tone::Night);
    for i in 0..150 {
        let at = next(height) * width + next(width);
        let blinks = ((seconds * 2.0) as usize + i).is_multiple_of(5);
        if space[at] {
            picture.tones[at] = if i.is_multiple_of(7) && !blinks { bright } else { Tone::Shade };
        }
    }
}

/// The side a planet shows at its start: between all bases, the player's below.
pub(crate) fn opens(state: &State, ball: &Ball) -> [Vec3; 3] {
    let ups = |is: &dyn Fn(&rules::Tile) -> bool| -> Vec<Vec3> {
        let tiles = ball.tiles.iter().filter(|tile| is(&state.tiles[tile.id]));
        tiles.map(|tile| tile.ground.up.map(|v| v as f32)).map(|[x, y, z]| Vec3::new(x, y, z)).collect()
    };
    let bases = ups(&|tile| tile.cover == Cover::Base);
    let land = ups(&|tile| tile.land);
    let middle = between(if bases.len() > 1 { &bases } else { &land }).unwrap_or(Vec3::new(0., 0., 1.));
    let own = between(&ups(&|tile| tile.cover == Cover::Base && tile.side == Some(PLAYER)));
    let up = (middle - own.unwrap_or(middle)).along(middle);
    let up = if up.length() > 0.01 { up } else { Vec3::new(0., 1., 0.).along(middle) };
    let up = up.unit();
    [up.cross(middle), up, middle]
}

/// The night side of the rim, and the line of the air on the other.
fn around(radius: i32, air: bool, low: i32) -> Vec<Spot> {
    let size = f64::from(radius) + 0.5;
    let reach = radius + 4;
    let all = (-reach..=reach.min(low)).flat_map(|y| (-reach..=reach).map(move |x| (x, y)));
    let tone = |(x, y): (i32, i32)| {
        let (a, b) = (f64::from(x) / size, f64::from(-y) / size);
        let away = a.hypot(b) * size - size;
        let tone = match away {
            0.0..1.6 if away > 0. && sun(a, b) < -0.2 => Tone::Shade,
            2.2..3.2 if air && sun(a, b) > 0.1 => Tone::Snow,
            _ => return None,
        };
        Some((x, y, tone))
    };
    all.filter_map(tone).collect()
}

/// The pixels of a ball, row by row.
fn disc(radius: i32) -> impl Iterator<Item = (i32, i32)> {
    let all = (-radius..=radius).flat_map(move |y| (-radius..=radius).map(move |x| (x, y)));
    // As far as radius + 0.5.
    all.filter(move |(x, y)| x * x + y * y <= radius * (radius + 1))
}

/// How far a place on the ball lies towards the sun, at the upper right.
fn sun(x: f64, y: f64) -> f64 {
    x * 0.77 + y * 0.63
}

fn point(v: Vec3) -> Point3 {
    [v.x, v.y, v.z].map(f64::from)
}

/// A level after some rounds, all sides moved by rivals.
pub(crate) fn played(level: usize, rounds: u32) -> State {
    let level = campaign().swap_remove(level - 1);
    let mut state = level.first;
    let own = Rival { side: PLAYER, hostility: 50, logic: Logic::Greedy };
    while state.turn < rounds && state.winner.is_none() {
        let mover = level.rivals.iter().find(|rival| rival.side == state.side).unwrap_or(&own);
        let mut mind = rivals::Mind::new(&state, *mover, 3);
        let side = state.side;
        while state.side == side && state.winner.is_none() {
            state = rules::apply(&state, mind.choose(&state)).expect("a rival does what is allowed").0;
        }
    }
    state
}

/// Sizes 2 to 6: at the start, after some rounds, closed. Upright below each other, lying side by side.
fn balls(picture: &mut Picture) {
    let (width, height) = (picture.width as i32, picture.height as i32);
    for (i, level) in [2, 7, 11, 13, 17].into_iter().enumerate() {
        let i = i as i32;
        let first = campaign().swap_remove(level - 1).first;
        let radius = 7 + 2 * first.n as i32 - if width > height { 2 } else { 0 };
        let ball = Ball::new(first.n);
        let view = opens(&first, &ball);
        let looks =
            [ball.spots(&first, view, radius), ball.spots(&played(level, 9), view, radius), closed(radius)];
        for (k, spots) in looks.iter().enumerate() {
            let (long, short) =
                ((2 * i + 1) * width.max(height) / 10, (k as i32 + 1) * width.min(height) / 4);
            draw(picture, spots, if width > height { [long, short] } else { [short, long] });
        }
    }
}

pub(crate) const SCENES: &[Scene] = &[("ball", || Box::new(Still(balls)) as Box<dyn Place>)];
