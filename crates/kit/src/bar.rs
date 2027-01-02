//! The bar of land: a piece of a true circle around the planet and a part of the sky, and the stone of a side.

use crate::column::Place;
use crate::{Picture, Tone};

/// So far outside the edge of the air is its middle line.
pub const FAR: f64 = 21.0;
/// It is so thick, with a line around it, and so long.
const THICK: f64 = 6.0;
const SPAN: f64 = 2.2;
/// The line of the goal: half of how wide it is, and how far it reaches out of the middle of the bar to both sides.
const LINE: [f64; 2] = [2.5, 9.0];

/// A part that nobody knows: the sky is seen through it.
pub const OPEN: u8 = u8::MAX;

/// Land or income from the left to the right, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Bar<'a> {
    /// Right and below of the upper left corner, and the radius: of its middle line.
    pub circle: [f64; 3],
    /// How far each part reaches, and whose it is. After the last one, and where nobody is named, it is free.
    pub parts: &'a [(f64, Option<u8>)],
    /// Where it is won, and the side that has enough.
    pub goals: &'a [(f64, Option<u8>)],
    /// Sides are told apart by their cuts too.
    pub cut: bool,
    /// It counts in so many steps, with a line between two of them. 0: it does not.
    pub steps: u32,
    pub border: Tone,
}

impl Bar<'_> {
    /// `is_sky`: whether the pixel shows the sky. Everything else stands before the bar.
    pub fn draw(&self, picture: &mut Picture, is_sky: impl Fn(i32, i32) -> bool) {
        let [x, y, radius] = self.circle;
        let [inner, outer] = [radius - THICK / 2.0 - 1.0, radius + THICK / 2.0 + 1.0];
        let slope = (SPAN / 2.0).tan();
        let inside = |u: f64, v: f64| {
            let far = u * u + v * v;
            v > 0.0 && u.abs() <= v * slope && far > inner * inner && far <= outer * outer
        };
        let tone = |u: f64, v: f64| {
            let at = (u.atan2(v) + SPAN / 2.0) / SPAN;
            let side = self.parts.iter().find(|(end, _)| at < *end).and_then(|(_, side)| *side);
            if side == Some(OPEN) {
                return None;
            }
            let step = at * f64::from(self.steps);
            let (next, long) = (step.round(), SPAN * radius / f64::from(self.steps.max(1)));
            if next > 0.0 && next < f64::from(self.steps) && (step - next).abs() * long <= 0.5 {
                return Some(self.border);
            }
            let cuts = side.filter(|_| self.cut).map_or(0.0, f64::from);
            // As many lines along the bar as a side has cuts, evenly across it.
            let (step, across) = ((THICK + 1.0) / (cuts + 1.0), u.hypot(v) - inner - 0.5);
            let line = (across / step).round();
            let is_cut = (1.0..=cuts).contains(&line) && (across - line * step).abs() <= 0.5;
            Some(if is_cut { self.border } else { side.map_or(Tone::Snow, Tone::side) })
        };
        // Only the two pieces of each row between the circles are looked at.
        let low = (y - inner * (SPAN / 2.0).cos()).min(picture.height as f64 + 1.0);
        for row in (y - outer).max(0.0) as i32..=low.max(0.0) as i32 {
            let v = y - f64::from(row) - 0.5;
            let half = |far: f64| (far * far - v * v).max(0.0).sqrt();
            let ends = [half(inner) - 2.0, half(outer) + 2.0];
            let right = |u: f64| (x + u).clamp(0.0, picture.width as f64) as i32;
            let pieces = if ends[0] <= 0.0 {
                [right(-ends[1])..right(ends[1]), 0..0]
            } else {
                [right(-ends[1])..right(-ends[0]), right(ends[0])..right(ends[1])]
            };
            for column in pieces.into_iter().flatten() {
                let u = f64::from(column) + 0.5 - x;
                set(picture, [column, row], [u, v], inside, &is_sky, || tone(u, v), self.border);
            }
        }
        for (at, side) in self.goals {
            let (sin, cos) = ((at - 0.5) * SPAN).sin_cos();
            let [wide, long] = LINE;
            let inside = |u: f64, v: f64| {
                (u * cos - v * sin).abs() <= wide && (u * sin + v * cos - radius).abs() <= long
            };
            let spot = [x + sin * radius, y - cos * radius].map(|at| at.floor());
            if spot.iter().any(|at| at.abs() > 1e4) {
                continue;
            }
            let [left, top] = spot.map(|at| at as i32 - 11);
            for (column, row) in (0..23 * 23).map(|i| (left + i % 23, top + i / 23)) {
                let [u, v] = [f64::from(column) + 0.5 - x, y - f64::from(row) - 0.5];
                let tone = || Some(side.map_or(Tone::Snow, Tone::side));
                set(picture, [column, row], [u, v], inside, &is_sky, tone, Tone::Night);
            }
        }
    }

    /// Whether a finger there means the bar.
    pub fn hits([x, y, radius]: [f64; 3], at: [i32; 2]) -> bool {
        let [u, v] = [f64::from(at[0]) + 0.5 - x, y - f64::from(at[1]) - 0.5];
        (u.hypot(v) - radius).abs() <= 12.0 && u.atan2(v).abs() <= SPAN / 2.0
    }
}

/// A pixel of a shape, with a border of one pixel: `shape::trace`, but only in the sky.
fn set(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    [u, v]: [f64; 2],
    inside: impl Fn(f64, f64) -> bool,
    is_sky: impl Fn(i32, i32) -> bool,
    tone: impl Fn() -> Option<Tone>,
    border: Tone,
) {
    if inside(u, v) && is_sky(x, y) {
        let beside = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
        let within = beside.iter().all(|(a, b)| inside(u + a, v + b));
        if let Some(tone) = if within { tone() } else { Some(border) } {
            picture.set(x, y, tone);
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    const SKY: Tone = Tone::Glacier;

    fn drawn(circle: [f64; 3]) -> Picture {
        let mut picture = Picture::new(300, 300, SKY);
        let parts = [(0.4, Some(0)), (0.7, None), (1.0, Some(3))];
        let bar = Bar { circle, parts: &parts, goals: &[], cut: false, steps: 0, border: Tone::Night };
        bar.draw(&mut picture, |_, _| true);
        picture
    }

    #[test]
    fn wherever_the_planet_turns_the_bar_keeps_its_circle_and_a_border_of_one_pixel() {
        for i in 0..60 {
            let part = f64::from(i) / 7.0;
            let circle = [150.0 + part, 150.3 + part, 100.0 + 9.1 * part];
            let picture = drawn(circle);
            let at = |x: i32, y: i32| picture.at(x, y);
            let all = (0..300 * 300).map(|i| (i % 300, i / 300)).filter(|(x, y)| at(*x, *y) != Some(SKY));
            let mut count = 0;
            for (x, y) in all {
                count += 1;
                let far = (f64::from(x) + 0.5 - circle[0]).hypot(f64::from(y) + 0.5 - circle[1]);
                assert!((far - circle[2]).abs() <= THICK / 2.0 + 1.001, "{x} {y} of {circle:?}");
                if at(x, y) == Some(Tone::Night) {
                    let beside = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
                    let outside = beside.iter().any(|(x, y)| at(*x, *y).is_none_or(|tone| tone == SKY));
                    assert!(outside, "the border is twice at {x} {y} of {circle:?}");
                }
            }
            assert!(count > 800, "{count} at {circle:?}");
        }
    }

    #[test]
    fn own_land_is_at_the_left_and_the_planet_stands_before_the_bar() {
        let circle = [150.0, 150.0, 100.0];
        let picture = drawn(circle);
        let tones = [-0.6, 0.05, 0.9].map(|angle: f64| {
            picture.at((150.0 + angle.sin() * 100.0) as i32, (150.0 - angle.cos() * 100.0) as i32)
        });
        assert_eq!(tones, [0, 9, 3].map(|side| Some(if side == 9 { Tone::Snow } else { Tone::side(side) })));
        let mut hidden = Picture::new(300, 300, SKY);
        let bar =
            Bar { circle, parts: &[], goals: &[(0.5, None)], cut: false, steps: 0, border: Tone::Night };
        bar.draw(&mut hidden, |_, _| false);
        assert!(hidden.tones.iter().all(|tone| *tone == SKY));
    }
}
