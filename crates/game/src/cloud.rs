//! A galaxy, seen from far away: a cloud of stars with a form of its own. In the code it is a cloud, and its solar
//! systems are galaxies.

use std::f64::consts::TAU;
use std::sync::OnceLock;

use kit::{Picture, Tone};
use rules::clouds;

/// So many stars each cloud has.
const STARS: usize = 640;
/// Where its solar systems stand, from the first to the last: to the right and down from the middle, both up to 1, as
/// it is seen upright. Lying it all lies on its side.
type Places = [[f64; 2]; 6];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    /// Home: a round heap. Its solar systems stand as they open each other.
    Heap,
    /// Lost things: a ring around nothing.
    Ring,
    /// Swapped houses: a bar with two arms, one the other one turned round.
    Arms,
    /// Far out: one arm that winds to the last one.
    Spiral,
}

impl Form {
    pub fn of(cloud: usize) -> Self {
        match &*clouds()[cloud].id {
            "lost" => Self::Ring,
            "swapped" => Self::Arms,
            "far" => Self::Spiral,
            _ => Self::Heap,
        }
    }

    pub fn places(self) -> Option<&'static Places> {
        match self {
            Self::Heap => None,
            Self::Ring => {
                Some(&[[0., 1.], [-0.95, 0.42], [0.95, 0.42], [-0.95, -0.42], [0.95, -0.42], [0., -1.]])
            }
            Self::Arms => {
                Some(&[[-0.9, 0.72], [0.45, 1.], [0.75, 0.16], [-0.75, -0.2], [-0.45, -1.], [0.9, -0.76]])
            }
            Self::Spiral => {
                Some(&[[-0.7, 1.], [0.8, 0.72], [0.95, -0.42], [0., -1.], [-0.95, -0.36], [-0.05, 0.14]])
            }
        }
    }

    /// The lines that make the form, by the places of its solar systems.
    pub fn lines(self) -> &'static [[usize; 2]] {
        match self {
            Self::Ring => &[[0, 1], [0, 2], [1, 3], [2, 4], [3, 5], [4, 5]],
            _ => &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5]],
        }
    }

    /// How round it is seen, how far it leans, and how it lies at the start.
    fn lies(self) -> [f64; 3] {
        match self {
            Self::Heap => [0.86, 0., 0.],
            Self::Ring => [0.62, 0.3, 0.],
            Self::Arms => [0.74, 0.2, 0.35],
            Self::Spiral => [0.66, -0.28, 0.9],
        }
    }

    fn stars(self) -> &'static [Star] {
        static ALL: [OnceLock<Vec<Star>>; 4] = [const { OnceLock::new() }; 4];
        ALL[self as usize].get_or_init(|| {
            let mut next = random(11 + self as u32);
            (0..STARS).map(|i| self.star(i, [next(), next(), next()])).collect()
        })
    }

    fn star(self, i: usize, [a, b, c]: [f64; 3]) -> Star {
        let part = (i as f64 + 0.5) / STARS as f64;
        // From -1 to 1, mostly near 0.
        let off = (a + b + c) / 1.5 - 1.;
        let [far, turn, order, bright] = match self {
            Self::Heap => {
                // The golden part of a turn from one to the next: none lies on the one before.
                let far = part.powf(1.1) * (0.9 + 0.2 * a);
                [far, (i as f64 * 0.381_966 + off * 0.06) * TAU, far, 1. - far * 1.15]
            }
            Self::Ring => {
                let turn = part * TAU;
                // One side is thicker.
                let far = 0.84 + off * (0.19 + 0.07 * (turn + 0.6).sin());
                [far, turn, (part + 0.25).fract(), 1. - off.abs() * 1.9]
            }
            Self::Arms => {
                let (side, along) = ((i % 2) as f64, (i / 2) as f64 / (STARS / 2) as f64);
                let [far, turn, bright] = if along < 0.36 {
                    let out = along / 0.36;
                    let (x, y) = (out * 0.46, off * 0.17 * (1.15 - out * 0.6));
                    [x.hypot(y), y.atan2(x), 1. - out * 0.5 - off.abs() * 0.5]
                } else {
                    let out = (along - 0.36) / 0.64;
                    let far = 0.43 + out * 0.57 + off * 0.13 * (1.1 - out * 0.5);
                    [far, out * 2.5 + off * 0.1, 0.85 - out * 0.45 - off.abs() * 1.1]
                };
                // From the end of one arm through the bar to the end of the other.
                [far, turn + side * TAU / 2., 0.5 + (side - 0.5) * along, bright]
            }
            Self::Spiral if i.is_multiple_of(5) => [a * 0.2, b * TAU, 1. - a * 0.1, 1. - a * 0.6],
            Self::Spiral => {
                let out = part.powf(0.72);
                let far = 0.17 + out * 0.83 + off * (0.05 + 0.07 * out);
                [far, out * TAU * 1.6 + off * 0.1, (1. - out) * 0.9, 0.95 - out * 0.5 - off.abs() * 1.2]
            }
        };
        Star { far, turn, order, bright }
    }
}

struct Star {
    /// From the middle, up to 1.
    far: f64,
    turn: f64,
    /// Which part of the planets has to be won until it shines.
    order: f64,
    /// Up to 1: the edges of a form are darker.
    bright: f64,
}

/// How a cloud stands.
#[derive(Clone, Copy)]
pub(crate) struct Stands {
    pub open: bool,
    /// Which part of its planets is won: so far along its form the stars shine.
    pub won: f64,
}

/// `there`: the part of its stars that is seen. They turn slowly.
pub(crate) fn draw(
    picture: &mut Picture,
    form: Form,
    [x, y]: [i32; 2],
    size: f64,
    there: f64,
    Stands { open, won }: Stands,
    seconds: f64,
) {
    let [round, lean, lies] = form.lies();
    // The brighter ones lie over the others.
    for shown in [Tone::Shade, Tone::Glacier, Tone::Snow] {
        for (i, star) in form.stars().iter().enumerate() {
            // The same mix of all along the form.
            let (part, chance) = ((i * 37 % 100) as f64 / 100., (i * 7 % 10) as f64 / 10. + 0.05);
            let bright = star.bright;
            let tone = match () {
                () if part >= there => continue,
                // Farther stars of a closed one are not seen at all.
                () if !open && chance > 0.55 + bright * 0.5 => continue,
                () if !open => Tone::Shade,
                () if star.order < won && chance < bright * 1.15 => Tone::Snow,
                () if star.order < won && chance < bright + 0.55 => Tone::Glacier,
                () if star.order >= won && chance < bright * 0.45 => Tone::Glacier,
                () => Tone::Shade,
            };
            if tone == shown {
                let (sin, cos) = (star.turn + seconds * 0.05 + lies).sin_cos();
                let (right, down) = (star.far * cos * size, star.far * sin * size * round);
                let (right, down) = (right + down * lean, down - right * lean);
                picture.set(x + right.round() as i32, y + down.round() as i32, tone);
            }
        }
    }
}

/// Behind all galaxies: a thin band of stars from edge to edge, `high` from its middle up and down.
pub(crate) fn draw_sky(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    high: f64,
    there: f64,
    open: bool,
    seconds: f64,
) {
    let wide = picture.width as f64;
    let mut next = random(77);
    let count = (wide * 2.2 * there) as usize;
    for i in 0..count {
        let (along, off) = (next(), (next() + next() + next()) / 1.5 - 1.);
        // It sags a little, and is thicker in the middle.
        let bow = ((along - 0.5) * 3.).powi(2);
        let down = off * high * (1.25 - bow * 0.3) + bow * high * 0.5;
        let spot = [x + ((along - 0.5) * wide) as i32, y + down.round() as i32];
        let blinks = ((seconds * 2.) as usize + i).is_multiple_of(9);
        let tone = match i % 8 {
            _ if !open => Tone::Shade,
            0 if !blinks => Tone::Snow,
            0..=3 => Tone::Glacier,
            _ => Tone::Shade,
        };
        picture.set(spot[0], spot[1], tone);
    }
}

/// The same numbers from 0 to 1 each time.
fn random(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(seed >> 12) / f64::from(1 << 20)
    }
}
