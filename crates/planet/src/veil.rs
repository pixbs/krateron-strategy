//! The clouds over the tiles that nobody has seen yet. They lie over the ground and under all that stands before them,
//! and cost only for the pixels near them. Their edge is no border of tiles: it spills over, drifts and changes.

use std::sync::OnceLock;

use crate::build::chance::hash;
use crate::build::materials::Stuff;
use crate::build::mesh::{Maker, Top};
use crate::build::sphere::{Point3, inset};
use crate::build::world::{Kind, World};
use crate::look::Look;
use crate::maths::{mix, smooth};
use crate::sight::{Sight, meet};
use crate::steps::{Field, NIGHT};
use crate::{Colour, Ground, Vec3};

/// How much is known of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Known {
    /// It is in sight.
    #[default]
    Now,
    /// As it was seen last: a step darker.
    Before,
    /// It lies under the clouds.
    Never,
}

#[derive(Debug, Default)]
pub(crate) struct Veil {
    /// By tile. Empty: no fog.
    pub tiles: Vec<Known>,
    around: Vec<Around>,
    /// By cell of the picture: a cloud lies over what is on the ground there.
    covered: Vec<bool>,
}

/// What the clouds do over a tile.
#[derive(Debug)]
struct Around {
    /// They end near it.
    edge: bool,
    /// The directions of the tile and of those beside it, their numbers, and whether each is hidden.
    tiles: Vec<(Vec3, usize, bool)>,
}

/// What is known at a corner of the net on which the clouds are found: how deep it lies in a cloud, below 0 outside, here
/// and a little towards the sun, how high the cloud is, by how much higher than a little towards the sun, and how high the
/// sun stands.
type Knot = [f32; 5];
const HERE: usize = 0;
const THERE: usize = 1;
const TALL: usize = 2;
const RISES: usize = 3;
const SUN: usize = 4;

/// What the clouds can do to a pixel of a tile.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    /// Nothing.
    Free,
    /// It may lie under the edge of one.
    Edge,
    /// It lies under them.
    Hidden,
}

/// Units above the ground where they float: what stands higher looks out of them.
const HIGH: f32 = 3.;
/// What is no higher is ground.
const GROUND: f32 = 0.6;
/// Units towards the sun from which their light is found, and where their shadow falls from.
const SLOPE: f32 = 3.4;
/// So far, in units, a tile counts for the clouds over the next one.
const REACH: f32 = 19.5;
/// How much of what lies around a place has to be hidden, at least and at most, that a cloud lies there. At the border of
/// two tiles it is a half and where three meet a third, so no hidden tile ever shows its outline.
const EDGE: [f32; 2] = [0.07, 0.3];
/// They get lower towards their edge, by so much from this deep on, and that catches the light.
const LOWER: [f32; 2] = [0.3, 0.4];
/// Lower than this they are thin, if they are deeper than that.
const THIN: f32 = 0.46;
const DEEP: f32 = 0.5;
/// What rises more than this towards the sun catches its light.
const STEEP: f32 = 0.012;
/// The haze over black ground lies where the noise is higher than this.
const HAZE: f32 = 0.52;
/// Pixels from knot to knot, from afar and near.
const NET: [i32; 2] = [2, 4];

/// Cells of the noise along each side; after the last one the first comes again.
const SIDE: usize = 64;
type Noise = [f32; SIDE * SIDE * SIDE];

/// Smooth noise in a cube, 0 to 1, made once: for each knot it is only looked up.
fn noise() -> &'static Noise {
    static NOISE: OnceLock<Box<Noise>> = OnceLock::new();
    NOISE.get_or_init(|| {
        let mut noise = vec![0.; SIDE * SIDE * SIDE];
        for (step, part) in [(16, 0.5), (8, 0.33), (4, 0.17)] {
            let count = SIDE / step;
            let knot = |i: usize| [i % count, i / count % count, i / count / count, step].map(|v| v as i32);
            let knots: Vec<f32> = (0..count * count * count).map(|i| hash(knot(i)) as f32).collect();
            for (i, cell) in noise.iter_mut().enumerate() {
                let parts = [i % SIDE, i / SIDE % SIDE, i / SIDE / SIDE].map(|v| {
                    let t = (v % step) as f32 / step as f32;
                    (v / step, t * t * (3. - 2. * t))
                });
                let at = |a: usize, b: usize, c: usize| {
                    let [i, j, k] = [(parts[0].0 + a), (parts[1].0 + b), (parts[2].0 + c)].map(|v| v % count);
                    knots[(k * count + j) * count + i]
                };
                *cell += part * between(at, parts.map(|(_, t)| t));
            }
        }
        noise.into_boxed_slice().try_into().expect("it has as many cells")
    })
}

/// A value between those at the eight corners of a cell.
fn between(corner: impl Fn(usize, usize, usize) -> f32, [x, y, z]: [f32; 3]) -> f32 {
    let row = |b, c| mix(corner(0, b, c), corner(1, b, c), x);
    mix(mix(row(0, 0), row(1, 0), y), mix(row(0, 1), row(1, 1), y), z)
}

/// Cells that are added before they are cut to whole ones: so none is below 0, and no slow rounding is needed.
const SHIFT: f32 = (64 * SIDE) as f32;
/// Cells a second that the clouds drift, that their edge boils, and that the haze drifts.
const DRIFT: [f32; 3] = [1.1, 0.25, -0.5];
const BOILS: [f32; 3] = [2.3, -1.2, 0.8];
const HAZES: f32 = 0.9;
/// Seconds after which all of them have gone whole rounds through the noise and lie as at first.
const ROUND: f32 = 1280.;

fn at(noise: &Noise, p: [f32; 3]) -> f32 {
    let p = p.map(|v| v + SHIFT);
    let [i, j, k] = p.map(|v| v as u32 as usize);
    let corner = |a: usize, b: usize, c: usize| {
        let [i, j, k] = [i + a, j + b, k + c].map(|v| v & (SIDE - 1));
        noise[(k * SIDE + j) * SIDE + i]
    };
    between(corner, [p[0] - i as f32, p[1] - j as f32, p[2] - k as f32])
}

fn moved(p: Vec3, by: [f32; 3]) -> [f32; 3] {
    [p.x + by[0], p.y + by[1], p.z + by[2]]
}

/// From dark to light: where clouds are thin, their body, what the light catches. None is the tone of the sky, or a hole
/// in them would look through the planet, nor that of the ground.
fn tones(ground: Ground) -> [Colour; 3] {
    use Colour::{Dusk, Frost, Pale, Shade, Snow, Steel};
    match ground {
        Ground::Ice | Ground::Pearl => [Steel, Pale, Frost],
        Ground::Moss | Ground::Sand => [Steel, Pale, Snow],
        Ground::Lava => [Dusk, Steel, Pale],
        Ground::Moor => [Shade, Frost, Snow],
    }
}

/// A place among the clouds of this moment.
struct Clouds<'a> {
    veil: &'a Veil,
    noise: &'static Noise,
    time: f32,
    /// Of the planet.
    radius: f32,
}

impl Clouds<'_> {
    /// How deep a place lies in a cloud and how high that is. `tile`: one close to it.
    fn at(&self, up: Vec3, tile: usize) -> [f32; 2] {
        let (p, time) = (up * (self.radius + HIGH), self.time);
        let deep = match self.veil.hidden(up, tile, self.radius) {
            part if part <= 0. => -1.,
            part if part >= 1. => 1.,
            part => {
                // smaller than the clouds, and faster: their edge boils
                let grain = at(self.noise, moved(p * 1.7, BOILS.map(|speed| speed * time)));
                part - mix(EDGE[0], EDGE[1], smooth(0.34, 0.66, grain))
            }
        };
        let high = at(self.noise, moved(p, DRIFT.map(|speed| speed * time)));
        [deep, high + LOWER[0] * deep.clamp(0., LOWER[1])]
    }
}

impl Veil {
    pub fn new(tiles: &[Known], world: &World) -> Self {
        let hidden = |id: usize| tiles.get(id) == Some(&Known::Never);
        let near = |id: usize| world.tiles[id].beside.iter().copied().chain([id]);
        let around = |id: usize| {
            let up = |id: usize| {
                let [x, y, z] = world.tiles[id].ground.up;
                Vec3::new(x as f32, y as f32, z as f32)
            };
            Around {
                edge: near(id).flat_map(near).any(|other| hidden(other) != hidden(id)),
                tiles: near(id).map(|near| (up(near), near, hidden(near))).collect(),
            }
        };
        let around = if tiles.is_empty() { Vec::new() } else { (0..tiles.len()).map(around).collect() };
        Self { tiles: tiles.to_vec(), around, covered: Vec::new() }
    }

    pub fn hides(&self, tile: usize) -> bool {
        self.tiles.get(tile) == Some(&Known::Never)
    }

    /// Whether a cloud lies over the ground at a cell of the last picture.
    pub fn covers(&self, cell: usize) -> bool {
        self.covered.get(cell) == Some(&true)
    }

    /// How much of what lies around a place is hidden, 0 to 1. `tile`: one close to it.
    fn hidden(&self, up: Vec3, mut tile: usize, radius: f32) -> f32 {
        // far from the edge all is as the tile is
        if !self.around[tile].edge {
            return if self.hides(tile) { 1. } else { 0. };
        }
        // near the rim of the planet a cloud may float over another tile than the one behind it
        for _ in 0..4 {
            let tiles = self.around[tile].tiles.iter();
            let next = tiles.max_by(|a, b| a.0.dot(up).total_cmp(&b.0.dot(up))).map_or(tile, |tile| tile.1);
            if std::mem::replace(&mut tile, next) == next {
                break;
            }
        }
        let (mut all, mut dark) = (1e-6, 0.);
        for (tile, _, hidden) in &self.around[tile].tiles {
            let away = (up - *tile) * (radius / REACH);
            let counts = (1. - away.dot(away)).max(0.).powi(2);
            all += counts;
            dark += if *hidden { counts } else { 0. };
        }
        dark / all
    }

    pub fn draw(&mut self, sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
        let mut covered = std::mem::take(&mut self.covered);
        covered.clear();
        if self.tiles.iter().all(|known| *known == Known::Now) {
            return;
        }
        covered.resize(looks.cells.len(), false);
        let (camera, home) = (sight.camera, sight.scene.planet.home);
        let style = home.style();
        let [thin, body, bright] = tones(home.ground).map(|tone| tone as u8);
        // black ground cannot get a step darker: what was seen before lies under a thin haze
        let hazes = style.land as u8 == NIGHT;
        let clouds = Clouds {
            veil: self,
            noise: noise(),
            time: sight.scene.time.rem_euclid(ROUND),
            radius: sight.radius,
        };
        let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
        let up = |x: i32, y: i32| {
            let [x, y] = [x as f32 + 0.5 - half, y as f32 + 0.5 - middle];
            let ray = camera.right * x + camera.up * y - camera.toward * camera.focal;
            meet(camera.eye, sight.radius + HIGH, ray.unit()).0
        };
        // Clouds are large: they are found on a net of a few pixels, and only where one is wanted.
        let step = NET[usize::from(camera.near)];
        let wide = (looks.width / step + 2) as usize;
        let mut net: [Vec<Option<Knot>>; 2] = [vec![None; wide], vec![None; wide]];
        let knot = |x: usize, y: i32, tile: usize| -> Knot {
            let up = up(x as i32 * step, y * step);
            let [here, high] = clouds.at(up, tile);
            let [there, before] = clouds.at((up * (sight.radius + HIGH) + camera.sun * SLOPE).unit(), tile);
            [here, there, high, high - before, up.dot(camera.sun)]
        };
        let under = |tile: usize| match (self.hides(tile), self.around[tile].edge) {
            (true, _) => Under::Hidden,
            (_, true) => Under::Edge,
            _ => Under::Free,
        };
        let under: Vec<Under> = (0..self.tiles.len()).map(under).collect();
        for y in 0..looks.height {
            let (row, v) = (y / step, (y % step) as f32 / step as f32);
            if y > 0 && y % step == 0 {
                net.swap(0, 1);
                net[1].fill(None);
            }
            let from = looks.at(0, y);
            for column in 0..wide - 1 {
                let cells = column * step as usize..((column + 1) * step as usize).min(looks.width as usize);
                // the values at the left end of this piece of the row, what each pixel adds to them, and its tone, if it
                // is one
                let mut piece: Option<([Knot; 2], Option<u8>)> = None;
                for (u, x) in cells.enumerate() {
                    let i = from + x;
                    let look = looks.cells[i];
                    if look.is == 0 {
                        continue;
                    }
                    let (tile, high) = (look.tile(), look.high());
                    let low = || !look.is_figure() && high < HIGH;
                    // what stands on a seen tile looks out of the clouds
                    if under[tile] == Under::Hidden || under[tile] == Under::Edge && low() {
                        let ([left, more], tone) = *piece.get_or_insert_with(|| {
                            let mut ends: [Knot; 2] = [0, 1].map(|a| {
                                let [low, high] = [0, 1].map(|b| {
                                    let knot = || knot(column + a, row + b as i32, tile);
                                    *net[b][column + a].get_or_insert_with(knot)
                                });
                                std::array::from_fn(|k| mix(low[k], high[k], v))
                            });
                            // where both ends are alike, all between them is
                            let alike = |is: &dyn Fn(&Knot) -> bool| {
                                let [left, right] = [is(&ends[0]), is(&ends[1])];
                                (left == right).then_some(left)
                            };
                            let tone = || {
                                let deep = alike(&|end| end[HERE] > DEEP)?;
                                let low = alike(&|end| end[TALL] < THIN)?;
                                let lit =
                                    alike(&|end| end[RISES] > STEEP)? && alike(&|end| end[SUN] > sight.dusk)?;
                                let inside = alike(&|end| end[HERE] > 0.)?;
                                inside.then_some(if deep && low {
                                    thin
                                } else if lit {
                                    bright
                                } else {
                                    body
                                })
                            };
                            let tone = tone();
                            ends[1] = std::array::from_fn(|k| (ends[1][k] - ends[0][k]) / step as f32);
                            (ends, tone)
                        });
                        let value = |k: usize| left[k] + more[k] * u as f32;
                        if let Some(tone) = tone {
                            (out.cells[i], covered[i]) = (tone, true);
                            continue;
                        }
                        let here = value(HERE);
                        if under[tile] == Under::Hidden || here > 0. {
                            out.cells[i] = if here > DEEP && value(TALL) < THIN {
                                thin
                            } else if value(RISES) > STEEP && value(SUN) > sight.dusk {
                                bright
                            } else {
                                body
                            };
                            covered[i] = true;
                            continue;
                        }
                        let ground = look.way() == 0 && high.abs() < GROUND;
                        if ground && out.cells[i] == style.land as u8 && value(THERE) > 0. {
                            out.cells[i] = style.shade as u8;
                            continue;
                        }
                    }
                    if hazes
                        && out.cells[i] == NIGHT
                        && high.abs() < GROUND
                        && self.tiles[tile] == Known::Before
                    {
                        let p = up(x as i32, y) * (sight.radius + HIGH);
                        if at(clouds.noise, [p.x * 0.35 + clouds.time * HAZES, p.y * 2.1, p.z * 0.35]) > HAZE
                        {
                            out.cells[i] = Colour::Steel as u8;
                        }
                    }
                }
            }
        }
        self.covered = covered;
    }

    /// Whether clouds hide all of a tile, whatever stands on it.
    fn lies_under(&self, tile: usize) -> bool {
        self.hides(tile) && !self.around[tile].edge
    }

    /// What nobody sees takes no time.
    pub fn cover(&self, sight: &mut Sight) {
        for (id, tile) in sight.tiles.iter_mut().enumerate().take(self.tiles.len()) {
            tile.under = self.lies_under(id);
        }
    }

    /// A lid over hidden water, for steps would tell it from land, and over all that is not drawn itself.
    pub fn lay(&self, world: &World, maker: &mut Maker) {
        for tile in world.tiles.iter().filter(|tile| self.hides(tile.id)) {
            let stuff = match () {
                // it asks for no light in any pixel
                () if self.lies_under(tile.id) => Stuff::Core,
                () if world.sites[tile.id].kind == Kind::Sea => Stuff::Ice,
                () => continue,
            };
            let lid: Vec<Point3> = inset(&tile.outline, -0.02).iter().map(|[x, y]| [*x, *y, 0.]).collect();
            maker.on(tile).face(&lid, stuff, Top::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Home;

    #[test]
    fn all_that_drifts_goes_whole_rounds() {
        for speed in DRIFT.into_iter().chain(BOILS).chain([HAZES]) {
            let rounds = speed * ROUND / SIDE as f32;
            assert!((rounds - rounds.round()).abs() < 1e-3, "{speed} cells a second");
        }
    }

    #[test]
    fn no_gap_of_the_clouds_looks_like_the_sky_or_the_ground() {
        for (name, ground) in Ground::ALL {
            let style = Home { ground, ..Home::ICE }.style();
            for tone in tones(ground) {
                assert!(tone != style.sky && tone != style.land, "{name}: {tone:?}");
            }
        }
    }
}
