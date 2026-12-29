//! The steps over the whole picture: calm shadows, lines between tops, straight corners, the air and the night side.

use std::ops::Range;

use kit::Tone;

use crate::camera::{AIRS, thick};
use crate::look::{self, DARK, HOT, JOINTS, LIT, LOOSE, Look, NEAR, OPEN, RIM, SHINES, TOP, WALL, WAY};
use crate::maths::{mix, sin};
use crate::sight::Sight;
use crate::{Colour, Vec3};

pub const NIGHT: u8 = Colour::Night as u8;
pub const SHADE: u8 = Colour::Shade as u8;
pub const GLACIER: u8 = Colour::Glacier as u8;
pub const SNOW: u8 = Colour::Snow as u8;
pub const OWNER: u8 = Colour::Owner as u8;
const DUSK: u8 = Colour::Dusk as u8;
const STEEL: u8 = Colour::Steel as u8;

/// The bits of a tone.
pub const TONE: u8 = look::TONE as u8;
/// Behind a tone: whether it is in the light.
const BRIGHT: u8 = 1 << 4;
/// Behind an inked tone: whether this is a line on snow around a higher top.
const EDGE: u8 = 1 << 4;

/// The number of the palette for a tone, on the ground of an owner: 0 for nobody.
pub fn colour(tone: u8, owner: u8) -> u8 {
    match (tone, owner) {
        (OWNER, 0) => GLACIER,
        (OWNER, side) => 3 + side,
        _ => tone,
    }
}

/// The tone with this number of the palette. Not `Tone::ALL`: a look into a list for each pixel costs 3 % of a picture.
pub fn tone(colour: u8) -> Tone {
    match colour {
        1 => Tone::Shade,
        2 => Tone::Glacier,
        3 => Tone::Snow,
        4 => Tone::Red,
        5 => Tone::Yellow,
        6 => Tone::Green,
        7 => Tone::Blue,
        8 => Tone::Dusk,
        9 => Tone::Steel,
        10 => Tone::Pale,
        11 => Tone::Frost,
        _ => Tone::Night,
    }
}

/// So many empty pixels lie around the picture, so that a step may look beyond its edge.
const EDGE_ROOM: usize = 4;

/// A number for each pixel, from the lower left, with room around it.
#[derive(Default)]
pub struct Field<T> {
    pub width: i32,
    pub height: i32,
    /// From one pixel to the one above it.
    pub row: usize,
    pub cells: Vec<T>,
}

impl<T: Copy> Field<T> {
    pub fn start(&mut self, width: usize, height: usize, value: T) {
        (self.width, self.height, self.row) = (width as i32, height as i32, width + 2 * EDGE_ROOM);
        self.cells.clear();
        self.cells.resize(self.row * (height + 2 * EDGE_ROOM), value);
    }

    /// The cell of a pixel of the picture.
    pub fn at(&self, x: i32, y: i32) -> usize {
        (y as usize + EDGE_ROOM) * self.row + x as usize + EDGE_ROOM
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    /// The cells of the picture, row by row.
    fn rows(&self) -> impl Iterator<Item = (i32, Range<usize>)> + use<T> {
        let (row, width) = (self.row, self.width as usize);
        (0..self.height).map(move |y| {
            let from = (y as usize + EDGE_ROOM) * row + EDGE_ROOM;
            (y, from..from + width)
        })
    }
}

/// A row of the picture with the one above and the one below: so a step finds what lies beside a pixel at once.
struct Around<'a> {
    row: &'a [Look],
    above: &'a [Look],
    below: &'a [Look],
}

impl<'a> Around<'a> {
    fn new(look: &'a [Look], up: usize, row: &Range<usize>) -> Self {
        let wide = row.len();
        Self {
            row: &look[row.start - 1..][..wide + 2],
            above: &look[row.start + up..][..wide],
            below: &look[row.start - up..][..wide],
        }
    }

    fn at(&self, x: usize) -> (Look, [Look; 4]) {
        (self.row[x + 1], [self.row[x], self.row[x + 2], self.above[x], self.below[x]])
    }
}

/// Shadows on open ground without single pixels and teeth, and the light that the great fault throws on the rock beside it.
pub fn tones(sight: &Sight, looks: &Field<Look>, out: &mut Field<u8>) {
    out.start(looks.width as usize, looks.height as usize, NIGHT);
    let (look, up) = (&looks.cells, looks.row);
    let breath = if sight.scene.glow { 1.6 * sin(f64::from(sight.scene.time * 1.3)) as f32 } else { 0. };
    for (_, row) in looks.rows() {
        let around = Around::new(look, up, &row);
        for (x, (i, out)) in row.clone().zip(&mut out.cells[row]).enumerate() {
            let (l, beside) = around.at(x);
            if l.is == 0 {
                *out = GLACIER;
                continue;
            }
            let mut tone = (l.is & look::TONE) as u8;
            let mut lit = l.has(LIT);
            if l.has(OPEN) {
                let other = beside.iter().fold(0, |other, n| other | (n.is ^ l.is));
                if other & (OPEN | LIT) != 0 {
                    let vote = |n: Look| match (n.has(OPEN), n.has(LIT)) {
                        (false, _) => 0,
                        (true, lit) => i32::from(lit) * 2 - 1,
                    };
                    let votes: i32 = beside.into_iter().map(vote).sum();
                    if votes.abs() >= 3 && lit != (votes > 0) {
                        lit = votes > 0;
                        tone = sight.scene.planet.materials[l.material()].top[usize::from(!lit)] as u8;
                    }
                }
            } else if l.way() == WALL && l.has(DARK) && !l.has(LOOSE) {
                let one = (look[i - 1].is | look[i + 1].is) & HOT != 0;
                let two = (look[i - 2].is | look[i + 2].is) & HOT != 0;
                if one || two && l.high() < 4.4 + breath {
                    tone = SHADE;
                }
            }
            *out = tone | if lit { BRIGHT } else { 0 };
        }
    }
}

/// Joints between tops, the line where a higher top meets white or bare ground below it, rims.
pub fn ink(sight: &Sight, looks: &Field<Look>, tones: &Field<u8>, out: &mut Field<u8>) {
    out.start(looks.width as usize, looks.height as usize, NIGHT);
    for (_, row) in looks.rows() {
        let around = Around::new(&looks.cells, looks.row, &row);
        let pixels = tones.cells[row.clone()].iter().zip(&mut out.cells[row.clone()]);
        for (x, (i, (tone, out))) in row.zip(pixels).enumerate() {
            let (l, beside) = around.at(x);
            // open ground that has only the same around it stays as it is
            let other = |n: Look| n.number ^ l.number | n.height ^ l.height | !n.is & TOP;
            let even = beside.into_iter().fold(l.is & RIM, |all, n| all | other(n)) == 0;
            *out = if l.is == 0 {
                GLACIER
            } else if l.has(TOP) && !even {
                ink_top(sight, looks, tones, i)
            } else {
                tone & TONE
            };
        }
    }
}

fn ink_top(sight: &Sight, looks: &Field<Look>, tones: &Field<u8>, i: usize) -> u8 {
    let (look, up) = (&looks.cells, looks.row);
    let materials = &sight.scene.planet.materials;
    let c = look[i];
    let plain = tones.cells[i] & TONE;
    let lit = tones.cells[i] & BRIGHT != 0;
    let mut ink = plain;
    let mut edge = false;

    for (n, joined) in [(i - 1, true), (i + 1, false), (i + up, true), (i - up, false)] {
        let a = look[n];
        if !a.has(TOP) {
            continue;
        }
        let step = (i32::from(a.height) - i32::from(c.height)) as f32 / 256.;
        if joined && a.number != c.number && step.abs() < 0.3 {
            let (one, two) = (a.has(JOINTS), c.has(JOINTS));
            if one && two || (one || two) && !a.has(DARK) && !c.has(DARK) {
                let paler = if plain == SNOW || tones.cells[n] & TONE != SNOW { c } else { a };
                ink = materials[paler.material()].joint[usize::from(!lit)] as u8;
            }
        }
        let bare = plain == SHADE && materials[c.material()].uncovered();
        if (plain == SNOW || bare) && step >= if c.has(NEAR) { 0.3 } else { 1.6 } {
            edge = !bare;
            ink = if c.has(NEAR) && step > 1.6 && !bare { SHADE } else { GLACIER };
        }
    }

    if c.has(RIM) {
        let same = |k: usize| look[k].has(RIM) && look[k].number == c.number;
        let within = |k: usize| same(k) && same(k - 1) && same(k + 1) && same(k + up) && same(k - up);
        let shines = c.has(SHINES);
        let beside = same(i - 1) && same(i + 1);
        let mut inside = beside && same(i + up) && same(i - up);
        // no single pixel at the tip of a pan
        if inside && !shines && !within(i - 1) && !within(i + 1) {
            inside = false;
        }
        // a roof of the owner that shows little of itself does without its rim above and below
        if shines && beside && !inside {
            let above = (1..4).take_while(|k| same(i + up * k)).count();
            let below = (1..4).take_while(|k| same(i - up * k)).count();
            inside = above + below < 3;
        }
        let pale = materials[c.material()].rim[usize::from(!lit)] as u8;
        ink = if inside || !c.has(NEAR) { plain } else { pale };
        // from far away one line between two pans
        let other = |n: usize| look[n].has(RIM) && look[n].number != c.number;
        if !c.has(NEAR) && !shines && (other(i - 1) || other(i + up)) {
            ink = pale;
        }
    }
    ink | if edge { EDGE } else { 0 }
}

/// Straight roof corners, no single pixels, the sky and the night side. Gives numbers of the palette.
pub fn finish(sight: &Sight, looks: &Field<Look>, inked: &Field<u8>, out: &mut Field<u8>) {
    out.start(looks.width as usize, looks.height as usize, GLACIER);
    let camera = sight.camera;
    let air = Air::new(sight);
    let (half, middle) = (camera.width as f32 * 0.5, camera.height as f32 * 0.5 + camera.shift);
    for (y, row) in looks.rows() {
        let pixels = looks.cells[row.clone()].iter().zip(&inked.cells[row.clone()]);
        for (x, ((i, (l, ink)), out)) in row.clone().zip(pixels).zip(&mut out.cells[row]).enumerate() {
            if l.is == 0 {
                *out = air.tone(x as i32, y);
                continue;
            }
            let tile = &sight.tiles[l.tile()];
            // most pixels are such that nothing in `straighten` looks at them
            let calm = l.is & (NEAR | LOOSE) == NEAR
                && l.is & (TOP | OPEN) != TOP
                && ink & EDGE == 0
                && (ink & TONE != GLACIER || l.is & (WAY | LIT) != 0);
            let mut c = if calm { ink & TONE } else { straighten(looks, inked, i) };
            if !tile.day && !l.is_figure() {
                // from far away the night side is one calm crescent; land that ends there goes a little earlier
                let (dx, dy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - middle);
                let ray = (camera.right * dx + camera.up * dy - camera.toward * camera.focal).unit();
                let least = sight.dusk + if c == SNOW { 0.06 } else { 0. };
                if sight.ground(ray).dot(camera.sun) < least {
                    c = dark(c);
                }
            }
            *out = colour(c, tile.owner);
        }
    }
}

/// The night side is one flat blue. Only the tones of the five races stay darker than it, so that their dark walls show.
fn dark(tone: u8) -> u8 {
    match tone {
        DUSK => NIGHT,
        STEEL => DUSK,
        _ => SHADE,
    }
}

fn straighten(looks: &Field<Look>, inked: &Field<u8>, i: usize) -> u8 {
    let (look, up) = (&looks.cells, looks.row);
    let tone = |k: usize| inked.cells[k] & TONE;
    let l = look[i];
    if l.is_figure() {
        return tone(i);
    }
    let (u, d) = (look[i + up], look[i - up]);
    let roof = |k: usize, like: Look| {
        let a = look[k];
        a.is & (TOP | OPEN) == TOP && a.number == like.number
    };
    let mut c = tone(i);
    if l.is & (TOP | OPEN) == TOP && !roof(i - 1, l) && !roof(i + 1, l) && u.is != 0 && d.is != 0 {
        // the corner of a roof caught a single pixel of a row
        c = if roof(i - up, l) || tone(i - up) == OWNER { tone(i + up) } else { tone(i - up) };
    } else if d.is & (TOP | OPEN) == TOP
        && inked.cells[i] & EDGE != 0
        && !roof(i - up - 1, d)
        && !roof(i - up + 1, d)
        && roof(i - 2 * up, d)
    {
        // then the line around it runs straight on
        c = SNOW;
    }
    if !l.has(NEAR) {
        if l.way() == WALL && !l.has(SHINES) && u.has(TOP) && d.has(TOP) && (u.high() - d.high()).abs() < 1.3
        {
            c = tone(i - up); // a low step is a row of dots
        }
        let shaded = |k: usize| tone(k) == SHADE;
        if l.has(OPEN) && (shaded(i - 1) && shaded(i + 1) || shaded(i + up) && shaded(i - up)) {
            c = SHADE; // so is open ground one pixel wide between two blue areas
        }
    }
    if l.has(LOOSE) && u.is != 0 && d.is != 0 {
        // single pixels of what grows
        let around = [i - 1, i + 1, i + up - 1, i + up, i + up + 1, i - up - 1, i - up, i - up + 1];
        if around.iter().all(|k| tone(*k) != c) {
            c = tone(i - up);
        }
    }
    // a top in the shade has the colour of the sky; one that stands before the sky would look like a hole
    if c == GLACIER && l.is & (WAY | LIT) == 0 {
        let row = up as isize;
        let sky = [-1, 1, row, -row].iter().any(|way| {
            for k in 1..5 {
                let n = look[i.wrapping_add_signed(way * k)];
                if n.is == 0 || n.number != l.number {
                    return n.is == 0;
                }
            }
            false
        });
        if sky {
            c = SHADE;
        }
    }
    c
}

/// The air is one thin shell: its edge catches the sun as a white line, and where the planet throws its shadow into it, it
/// is blue. It is measured in the frame of the camera, where rim and sun stand still, so no pixel of it ever flickers.
struct Air {
    width: i32,
    height: i32,
    radius: f32,
    focal: f32,
    shift: f32,
    eye: Vec3,
    sun: Vec3,
    /// The edge reaches less high around a small planet.
    share: f32,
    /// Beyond the root of it from the middle of the planet there is nothing but sky.
    outside: f32,
}

impl Air {
    fn new(sight: &Sight) -> Self {
        let camera = sight.camera;
        let seen = |v: Vec3| Vec3::new(v.dot(camera.right), v.dot(camera.up), v.dot(camera.toward));
        Self {
            width: camera.width as i32,
            height: camera.height as i32,
            radius: sight.radius,
            focal: camera.focal,
            shift: camera.shift,
            eye: seen(camera.eye),
            sun: seen(camera.sun),
            share: thick(sight.radius),
            outside: (sight.radius + 8. + 3. * camera.eye.length() / camera.focal).powi(2),
        }
    }

    fn ray(&self, x: i32, y: i32) -> Vec3 {
        let (width, height) = (self.width as f32, self.height as f32);
        let y = y as f32 + 0.5 - height * 0.5 - self.shift;
        Vec3::new(x as f32 + 0.5 - width * 0.5, y, -self.focal)
    }

    /// How high the view through a pixel passes above the edge of the air and above the edge of the shadow, and one over
    /// the distance of that place.
    fn over(&self, x: i32, y: i32) -> [f32; 3] {
        let ray = self.ray(x, y).unit();
        let way = -self.eye.dot(ray);
        let place = self.eye + ray * way;
        let length = place.length();
        // it reaches far towards the sun and not at night: one height all around would look like the rim of a coin
        let sun = place.dot(self.sun) / length;
        let top = (AIRS[0] + AIRS[1] * sun) * self.share;
        let dark = mix(-3., top, ((0.2 - sun) * 4.4).min(1.));
        let height = length - self.radius;
        [height - top, height - dark, 1. / (way * -ray.z).max(1.)]
    }

    fn tone(&self, x: i32, y: i32) -> u8 {
        // nothing of the air lies eight units and three pixels above the ground
        let ray = self.ray(x, y);
        let way = self.eye.dot(ray);
        if self.eye.dot(self.eye) * ray.dot(ray) - way * way > self.outside * ray.dot(ray) {
            return GLACIER;
        }
        let [air, shadow, near] = self.over(x, y);
        let scale = self.focal * near;
        if shadow < 0. {
            return SHADE;
        }
        if air <= 0. || air * scale > 2. || (shadow - air) * scale < 2. {
            return GLACIER;
        }
        let beside = [(x - 1, y), (x + 1, y), (x, y + 1), (x, y - 1)];
        if beside.iter().any(|(x, y)| self.over(*x, *y)[0] <= 0.) { SNOW } else { GLACIER }
    }
}

#[cfg(test)]
mod tests {
    use kit::PALETTE;

    use super::*;

    #[test]
    fn tones_of_the_races_reach_the_palette_and_are_darker_at_night() {
        let light = |tone: u8| PALETTE[usize::from(tone)].map(u32::from).iter().sum::<u32>();
        assert!(Tone::ALL.iter().all(|t| tone(*t as u8) == *t));
        let new = [
            (Colour::Dusk, Tone::Dusk),
            (Colour::Steel, Tone::Steel),
            (Colour::Pale, Tone::Pale),
            (Colour::Frost, Tone::Frost),
        ];
        for (painted, shown) in new {
            assert!((0..5).all(|owner| colour(painted as u8, owner) == shown as u8), "{shown:?}");
            assert!(light(dark(painted as u8)) < light(shown as u8), "{shown:?} at night");
        }
    }
}
