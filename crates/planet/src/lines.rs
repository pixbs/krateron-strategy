//! Lines, windows and drawings: made of whole pixels, over everything that does not hide them.

use std::ops::Range;

use crate::look::{Look, RIM, WAY};
use crate::maths::{floor, fract};
use crate::scene::Part;
use crate::sight::Sight;
use crate::solid::Figure;
use crate::steps::{Field, GLACIER, NIGHT, SHADE, SNOW, TONE, colour};
use crate::veil::Veil;
use crate::{Colour, Head, Line, State, Style, Vec3};

/// What the lines are drawn over.
pub struct Canvas<'a> {
    pub near: &'a Field<f32>,
    pub looks: &'a Field<Look>,
    pub inked: &'a Field<u8>,
    pub out: &'a mut Field<u8>,
    pub stood: &'a mut Vec<(usize, u16)>,
    pub veil: &'a Veil,
}

/// An end of a line, in the middle of a pixel.
#[derive(Clone, Copy)]
struct End {
    x: i32,
    y: i32,
    /// One over its distance, along the line, how high the sun stands on the ground behind it.
    values: [f32; 3],
}

/// Every pixel from one end to the other but the last, as a graphics driver finds them: the lower left one of two that
/// lie equally near.
fn steps(a: End, b: End) -> impl Iterator<Item = End> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let long = dx.abs().max(dy.abs());
    let place = move |d: i32, i: i32| {
        (2 * d * i - long).div_euclid(2 * long) + i32::from((2 * d * i - long).rem_euclid(2 * long) != 0)
    };
    (0..long).map(move |i| {
        let t = i as f32 / long as f32;
        let values = std::array::from_fn(|k| a.values[k] + (b.values[k] - a.values[k]) * t);
        End { x: a.x + place(dx, i), y: a.y + place(dy, i), values }
    })
}

impl Canvas<'_> {
    /// The net of tiles from far away: pale on snow, blue on black water, black between two plates of ice. When the eye
    /// comes near it gets thinner: every other pixel goes, then every other one of the rest, from the corners inwards.
    pub fn net(&mut self, sight: &Sight) {
        let camera = sight.camera;
        let style = sight.scene.planet.home.style();
        for border in &sight.scene.planet.borders {
            if border.tiles.iter().any(|t| self.veil.hides(usize::from(*t))) {
                continue;
            }
            let [one, two] = border.tiles.map(|t| &sight.tiles[usize::from(t)]);
            // at the rim the lines would lie on each other
            if one.near || two.near || one.up.dot(one.look).min(two.up.dot(two.look)) < 0.14 {
                continue;
            }
            if border.ends.iter().any(|p| p.unit().dot(camera.sun) < sight.dusk + 0.02) {
                continue;
            }
            let [a, b] = border.ends.map(|p| {
                let spot = sight.spot(sight.leaning(p, one));
                [floor(spot.x), floor(spot.y)]
            });
            // counted from the middle of the border, so that the dots move with it
            let mid = [(a[0] + b[0] + 1).div_euclid(2), (a[1] + b[1] + 1).div_euclid(2)];
            let steep = (b[1] - a[1]).abs() > (b[0] - a[0]).abs();
            let end = |p: [i32; 2], along| End { x: p[0], y: p[1], values: [0., along, 0.] };
            let (a, b) = (end(a, -1.), end(b, 1.));
            for p in steps(a, b).chain([a, b]) {
                let k = if steep { p.y - mid[1] } else { p.x - mid[0] };
                let turn = if k & 1 != 0 { 2. } else { f32::from(u8::from(k & 3 != 0)) };
                if camera.net >= 1. || 1. - p.values[1].abs() < 3. * camera.net - turn {
                    self.net_pixel(p.x, p.y, border.sea, &style);
                }
            }
        }
    }

    /// Only on open ground: snow, water, flat ice; not on pans and roofs.
    fn net_pixel(&mut self, x: i32, y: i32, sea: bool, style: &Style) {
        if !self.looks.holds(x, y) {
            return;
        }
        let i = self.looks.at(x, y);
        let l = self.looks.cells[i];
        if self.veil.covers(i)
            || l.is == 0
            || l.is & (RIM | WAY) != 0
            || l.high() > 0.1
            || (l.high() < -1.) != sea
        {
            return;
        }
        let tone = self.inked.cells[i] & TONE;
        if !style.ice {
            let [land, water] = style.net.map(|tone| tone as u8);
            if sea || tone == style.land as u8 {
                self.out.cells[i] = if sea { water } else { land };
            }
            return;
        }
        self.out.cells[i] = match tone {
            SHADE if !sea => return, // a black line would tie a tower to its shadow
            SHADE => NIGHT,
            SNOW => GLACIER,
            NIGHT => SHADE,
            _ => SNOW,
        };
    }

    pub fn lines(&mut self, sight: &Sight, lines: &[Line]) {
        for line in lines.iter().filter(|l| !l.net) {
            if let Some(below) = line.below {
                self.line(sight, &Line { colour: below, side: 0, ..*line }, 1);
                self.line(sight, line, 0);
            } else if line.glows {
                self.climbing(sight, line);
            } else {
                self.line(sight, line, 0);
            }
        }
        for line in lines.iter().filter(|l| l.net) {
            self.line(sight, line, 0);
        }
        for line in lines.iter().filter(|l| l.net) {
            if let Some((ends, tone)) = place(sight, line, 0).filter(|_| !self.veil.hides(line.tile.into())) {
                for end in ends {
                    self.dot(sight, line, end, tone);
                }
            }
        }
    }

    /// The glow climbs a long light on a wall, but not at its ends, where white would look like a gap before the snow.
    fn climbing(&mut self, sight: &Sight, line: &Line) {
        let way = line.ends[1] - line.ends[0];
        let long = way.length();
        let up = sight.tiles[usize::from(line.tile)].up;
        if long <= 5. || way.dot(up).abs() <= 0.9 * long {
            self.line(sight, &Line { glows: false, ..*line }, 0);
            return;
        }
        for (from, to, glows) in [(0., 2.6, false), (2.6, long - 1.2, true), (long - 1.2, long, false)] {
            let ends = [from, to].map(|s| line.ends[0] + way * (s / long));
            let along = [line.along[0] + from, line.along[0] + to];
            self.line(sight, &Line { ends, along, glows, ..*line }, 0);
        }
    }

    fn line(&mut self, sight: &Sight, line: &Line, down: i32) {
        if self.veil.hides(line.tile.into()) {
            return;
        }
        if let Some(([a, b], tone)) = place(sight, line, down) {
            for p in steps(a, b) {
                self.dot(sight, line, p, tone);
            }
        }
    }

    fn dot(&mut self, sight: &Sight, line: &Line, p: End, tone: u8) {
        if !self.near.holds(p.x, p.y) {
            return;
        }
        let [near, along, sun] = p.values;
        let i = self.near.at(p.x, p.y);
        // what lies on the ground is under the clouds, what stands is not
        let low = || line.ends.iter().all(|end| end.length() < sight.radius + 1.5);
        if near < self.near.cells[i] || sun < sight.dusk + 0.04 || self.veil.covers(i) && low() {
            return;
        }
        let scene = sight.scene;
        let glow = line.glows && scene.glow && fract(along / 34. - scene.time * 0.22) < 0.07;
        self.out.cells[i] = if glow {
            SNOW
        } else if line.mast && self.lost(sight, i) {
            SHADE
        } else {
            tone
        };
    }

    /// A mast before something black; not where the mast is there already as a solid.
    fn lost(&self, sight: &Sight, i: usize) -> bool {
        let look = self.looks.cells[i];
        let solid = look.is != 0 && sight.scene.planet.materials[look.material()].part == Part::Mast;
        !solid && (i - 1..i + 2).filter(|k| self.inked.cells[*k] & TONE == NIGHT).count() > 1
    }

    pub fn panes(&mut self, sight: &Sight, panes: &[crate::Pane]) {
        for pane in panes {
            let tile = &sight.tiles[usize::from(pane.tile)];
            let t = sight.towards(pane.at);
            // less than two pixels apart they would be crumbs
            if !tile.near || tile.scale < 2.2 || pane.normal.dot(t) < 0.05 {
                continue;
            }
            let seen = sight.leaning(pane.at, tile);
            let (spot, near) = (sight.spot(seen), sight.spot(seen + t * 0.2).near);
            let (x, y) = (floor(spot.x), floor(spot.y));
            if self.near.holds(x, y) {
                let i = self.near.at(x, y);
                if near >= self.near.cells[i] {
                    self.out.cells[i] = if pane.normal.dot(sight.camera.right) > 0.1 { NIGHT } else { SNOW };
                }
            }
        }
    }

    /// The heads of figures, the nearest last.
    pub fn heads(&mut self, sight: &Sight, heads: &[Head]) {
        // all of one size, so that each is as round as the next
        let unit = sight.camera.scale * sight.big;
        let radius = sight.camera.head();
        let mut seen: Vec<_> = heads
            .iter()
            .filter(|head| sight.tiles[usize::from(head.tile)].seen)
            .map(|head| {
                let up = sight.tiles[usize::from(head.tile)].up;
                let figure = Figure::new(sight, head.feet, &sight.tiles[usize::from(head.tile)]);
                let [low, high] = [0., 1.].map(|z| figure.corner(sight, head.neck + up * z, up));
                // from above it is as short as the neck below it
                let rise = (radius * head.wide - 0.8 + head.floats) / unit;
                let mid = [low.x + (high.x - low.x) * rise, low.y + (high.y - low.y) * rise].map(floor);
                (1. / (1. / low.value - BEFORE * sight.big), mid, head)
            })
            .collect();
        seen.sort_by(|a, b| a.2.leads.cmp(&b.2.leads).then(a.0.total_cmp(&b.0)));
        // where the heads before are, how far they reach, and their pixels among all
        let mut before: Vec<([i32; 2], i32, Range<usize>)> = Vec::new();
        for (near, [x, y], head) in seen {
            let first = self.stood.len();
            let side = colour(Colour::Owner as u8, sight.tiles[usize::from(head.tile)].owner);
            let done = sight.scene.planet.home.style().done as u8;
            let [plain, line] = match head.state {
                State::Ready => [side, NIGHT],
                State::Done => [done, side],
                State::Fallen => [SHADE, SHADE],
                State::New => [SNOW, SNOW],
            };
            let (wide, thick) = size(radius * head.wide);
            let snow = y - wide / 2;
            let y = y - floor(wide as f32 * head.sunk + 0.5);
            // on the colour of its side, as on land that is just taken or on the head behind it, it would be gone without
            // an edge
            let done = head.state == State::Done;
            for ([right, up], _) in
                disc((wide + 2, thick), head.rank, done).filter(|_| head.state == State::Ready)
            {
                let (x, y) = (x + right, y + up);
                if self.near.holds(x, y) && near >= self.near.cells[self.near.at(x, y)] {
                    let i = self.near.at(x, y);
                    let head = || {
                        before.iter().any(|(at, reach, pixels)| {
                            (x - at[0]).abs() <= *reach
                                && (y - at[1]).abs() <= *reach
                                && self.stood[pixels.clone()].iter().any(|(stood, _)| *stood == i)
                        })
                    };
                    if self.out.cells[i] == side && (!self.looks.cells[i].is_figure() || head()) {
                        self.out.cells[i] = NIGHT;
                    }
                }
            }
            for ([right, up], on) in
                disc((wide, thick), head.rank, done).filter(|([_, up], _)| y + up >= snow)
            {
                let (x, y) = (x + right, y + up);
                if !self.near.holds(x, y) {
                    continue;
                }
                let i = self.near.at(x, y);
                // he looks out between the needles of his own tile
                let look = self.looks.cells[i];
                let planet = sight.scene.planet;
                let needle = look.is != 0
                    && look.tile() == usize::from(head.tile)
                    && (planet.tiles[look.tile()].wood || planet.materials[look.material()].needle);
                if needle || near >= self.near.cells[i] {
                    self.out.cells[i] = if on { line } else { plain };
                    self.stood.push((i, head.tile));
                }
            }
            before.push(([x, y], wide / 2, first..self.stood.len()));
        }
    }
}

/// So much nearer than its neck a head lies: his own mantle and spear do not cut it.
const BEFORE: f32 = 6.;

/// Pixels across a head and across a line on it: between a sixth and an eighth of the head at every size, so that it
/// always looks the same. Both are odd or both even, or no line would lie in the middle.
fn size(radius: f32) -> (i32, i32) {
    let raw = 2. * radius + 0.3;
    let line = floor(raw / 7. + 0.5).max(1);
    let wide = floor(raw + 0.5).clamp(6 * line, 8 * line);
    (if (wide - line) % 2 == 0 { wide } else { (wide + 1).min(8 * line - line % 2) }, line)
}

/// The pixels of a disc, right of and above its middle, and whether one belongs to a line of its rank. The lines are as
/// far from each other as they are wide, follow the round and end within it. `done`: a little shorter, or three lines
/// on a dark head look like those on a bright one.
fn disc((wide, line): (i32, i32), rank: u8, done: bool) -> impl Iterator<Item = ([i32; 2], bool)> {
    let (low, high) = (-(wide / 2), (wide - 1) / 2);
    // of an even disc the middle lies between two pixels
    let mid = (low + high) as f32 / 2.;
    let radius = wide as f32 / 2.;
    let all = (low..=high).flat_map(move |y| (low..=high).map(move |x| [x, y]));
    let away = move |v: i32| v as f32 - mid;
    let last = i32::from(rank) - 1;
    all.filter(move |[x, y]| away(*x).hypot(away(*y)) <= radius).map(move |[x, y]| {
        let on = (0..=last).any(|k| {
            let at = ((2 * k - last) * line) as f32;
            let half = line as f32 / 2.;
            let far = at.abs() + half - 0.5;
            let long =
                (radius * radius - far * far).max(0.).sqrt() - 0.6 * line as f32 - if done { 1. } else { 0. };
            (away(x) - at).abs() < half && away(y).abs() <= long.max(1.)
        });
        ([x, y], on)
    })
}

/// Both ends of a line in the picture and its colour, or nothing if it is left out as a whole.
fn place(sight: &Sight, line: &Line, down: i32) -> Option<([End; 2], u8)> {
    let tile = &sight.tiles[usize::from(line.tile)];
    if !tile.seen || line.only.hides(tile.near) || line.least > 0. && tile.scale < line.least {
        return None;
    }
    // measured at the tile, so that both ends of a line decide alike. The net goes on to the horizon; in a field it stops
    // earlier, for there only bits of it would show between the terraces
    let owned = line.side > 0;
    let low = match (tile.near, owned) {
        (false, true) => 0.1,
        (false, false) => 0.3,
        (true, true) if line.field => 0.16,
        (true, true) => -0.05,
        (true, false) => 0.12,
    };
    if line.wall.is_some_and(|w| w.dot(tile.look) < low) {
        return None;
    }
    let flat = line.wall.is_some_and(|w| w.dot(tile.up) > 0.9);
    let end = |p: Vec3, along: f32| {
        // beyond the horizon the water line at the foot of a cliff would be single pixels
        if p.dot(tile.up) < sight.radius - 2. && tile.up.dot(tile.look) < 0. {
            return None;
        }
        let seen = sight.leaning(p, tile);
        let t = sight.towards(seen);
        let mut hide = line.hide;
        if flat {
            // on ground seen aslant one pixel aside is a good way further back
            let f = tile.up.dot(t).clamp(0.05, 1.);
            hide +=
                ((sight.camera.eye - seen).length() / sight.camera.focal * (1. - f * f).sqrt() / f).min(9.);
        }
        let spot = sight.spot(seen);
        let [x, y] = if line.whole {
            sight.whole(spot.x - 0.5, spot.y - 0.5, tile)
        } else {
            [floor(spot.x), floor(spot.y)]
        };
        let sun = sight.behind(seen).dot(sight.camera.sun);
        Some(End { x, y: y - down, values: [sight.spot(seen + t * hide).near, along, sun] })
    };
    let ends = [end(line.ends[0], line.along[0])?, end(line.ends[1], line.along[1])?];
    let right = || line.wall.is_some_and(|wall| wall.dot(sight.camera.right) > 0.1);
    let tone = match line.side {
        0 if line.turns => {
            if right() {
                NIGHT
            } else {
                SHADE
            }
        }
        0 => colour(line.colour as u8, tile.owner),
        side => 3 + side,
    };
    Some((ends, tone))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rank_looks_the_same_on_a_head_of_any_size() {
        for step in 0..150 {
            let (wide, thick) = size(Head::LEAST + step as f32 * 0.1);
            assert!((6 * thick..=8 * thick).contains(&wide) && thick >= 2, "{wide} wide, lines of {thick}");
            for rank in 1..=3 {
                let row: Vec<bool> = disc((wide, thick), rank, false)
                    .filter(|([_, up], _)| *up == 0)
                    .map(|(_, on)| on)
                    .collect();
                let runs: Vec<usize> = row.chunk_by(|a, b| a == b).map(<[bool]>::len).collect();
                assert_eq!(runs.len(), 2 * usize::from(rank) + 1, "{wide} wide, rank {rank}: {runs:?}");
                assert_eq!(runs[0], runs[runs.len() - 1], "{wide} wide, rank {rank}: not in the middle");
                assert!(runs[1..runs.len() - 1].iter().all(|run| *run == thick as usize), "{runs:?}");
            }
        }
    }
}
