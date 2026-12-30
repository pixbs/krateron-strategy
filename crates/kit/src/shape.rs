//! Shapes in whole pixels: the star, the hexagon and the triangle of the keys. Their middle lies between four pixels,
//! so that each side has as many.

use crate::column::Place;
use crate::{Picture, Tone};

/// Every second point of a star is so near to its middle.
const THIN: f64 = 0.22;
/// Those of Win are wide.
pub const DEEP: f64 = 0.8;
/// Half a hexagon is so much narrower than it is high.
const NARROW: f64 = 0.866;

/// Fills all of a place that lies inside, with a border of one pixel: a pixel is border if one of the four beside it
/// lies outside. `inside` gets how far right and below of the middle of the place a pixel is.
pub fn trace(
    picture: &mut Picture,
    [left, top, width, height]: Place,
    inside: impl Fn(f64, f64) -> bool,
    [face, border]: [Tone; 2],
) {
    let half = |long: i32| f64::from(long) / 2.0 - 0.5;
    let is = |x: i32, y: i32| inside(f64::from(x) - half(width), f64::from(y) - half(height));
    for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|(x, y)| is(*x, *y)) {
        let within = is(x - 1, y) && is(x + 1, y) && is(x, y - 1) && is(x, y + 1);
        picture.set(left + x, top + y, if within { face } else { border });
    }
}

/// On a point, as the tiles do. `radius`: from the middle to that point, with the border.
pub fn hexagon(picture: &mut Picture, [x, y]: [i32; 2], radius: i32, tones: [Tone; 2]) {
    let far = f64::from(radius);
    let inside = |x: f64, y: f64| x.abs() <= far * NARROW && y.abs() + x.abs() * 0.5774 <= far;
    trace(picture, [x - radius, y - radius, 2 * radius, 2 * radius], inside, tones);
}

/// A star with a rim of night a quarter wider. `aside`: its long points lie between those of one that is not.
pub fn star(picture: &mut Picture, [x, y]: [i32; 2], radius: f64, aside: bool, tone: Tone) {
    for (radius, tone) in [(radius * 1.25, Tone::Night), (radius, tone)] {
        let near = radius * THIN * std::f64::consts::FRAC_1_SQRT_2;
        let inside = |x: f64, y: f64| {
            let turned = std::f64::consts::FRAC_1_SQRT_2;
            let (x, y) = if aside { ((x + y) * turned, (x - y) * turned) } else { (x, y) };
            let (long, short) = (x.abs().max(y.abs()), x.abs().min(y.abs()));
            short * (radius - near) <= near * (radius - long)
        };
        let far = radius.ceil() as i32;
        trace(picture, [x - far, y - far, 2 * far, 2 * far], inside, [tone; 2]);
    }
}

/// The star of Win: eight wide points, with a border of one pixel.
pub fn burst(picture: &mut Picture, [x, y]: [i32; 2], radius: f64, tones: [Tone; 2]) {
    let turned = std::f64::consts::FRAC_1_SQRT_2;
    // Where two points meet, on the ray half way between them.
    let (sin, cos) = std::f64::consts::FRAC_PI_8.sin_cos();
    let near = [radius * DEEP * cos, radius * DEEP * sin];
    let inside = |x: f64, y: f64| {
        // All sixteen halves of a point are the same one, turned or mirrored.
        let (long, short) = (x.abs().max(y.abs()), x.abs().min(y.abs()));
        let beyond = short * cos > long * sin;
        let (long, short) =
            if beyond { ((long + short) * turned, (long - short) * turned) } else { (long, short) };
        short * (radius - near[0]) <= near[1] * (radius - long)
    };
    let far = radius.ceil() as i32;
    trace(picture, [x - far, y - far, 2 * far, 2 * far], inside, tones);
}

/// Points to the right, or to the left. Its three corners are equally far from `x`, `y`, not the edges of its box.
pub fn triangle(picture: &mut Picture, [x, y]: [i32; 2], radius: i32, right: bool, tone: Tone) {
    let far = f64::from(radius);
    let inside = |x: f64, y: f64| {
        let x = if right { x } else { -x };
        x >= -far / 2.0 && x + y.abs() / NARROW * 1.5 <= far
    };
    trace(picture, [x - radius, y - radius, 2 * radius, 2 * radius], inside, [tone; 2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIGHT: [Tone; 2] = [Tone::Shade, Tone::Night];

    /// Where a border is two pixels thick, one of them has no pixel outside beside it.
    fn doubled(picture: &Picture) -> usize {
        let at = |x: i32, y: i32| picture.at(x, y).unwrap_or(Tone::Glacier);
        let size = picture.width as i32;
        (0..size * size)
            .map(|i| (i % size, i / size))
            .filter(|&(x, y)| at(x, y) == Tone::Night)
            .filter(|&(x, y)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(u, v)| at(x + u, y + v) != Tone::Glacier)
            })
            .count()
    }

    #[test]
    fn no_pixel_of_a_border_is_there_twice() {
        for radius in 14..40 {
            let mut round = Picture::new(80, 80, Tone::Glacier);
            let (mut cornered, mut pointed) = (round.clone(), round.clone());
            let far = f64::from(radius);
            trace(&mut round, [0, 0, 80, 80], |x, y| x.hypot(y) <= far, NIGHT);
            hexagon(&mut cornered, [40, 40], radius, NIGHT);
            burst(&mut pointed, [40, 40], far, NIGHT);
            for picture in [round, cornered, pointed] {
                assert!(picture.tones.contains(&Tone::Shade) && picture.tones.contains(&Tone::Night));
                assert_eq!(doubled(&picture), 0, "radius {radius}");
            }
        }
    }

    #[test]
    fn the_weight_of_a_triangle_lies_in_the_middle_of_its_key() {
        for (radius, right) in (6..14).flat_map(|radius| [(radius, true), (radius, false)]) {
            let mut picture = Picture::new(40, 40, Tone::Glacier);
            triangle(&mut picture, [20, 20], radius, right, Tone::Snow);
            let all = (0..1600).filter(|i| picture.tones[*i as usize] == Tone::Snow);
            let (count, x, y) = all.fold((0, 0, 0), |(n, x, y), i| (n + 1, x + i % 40, y + i / 40));
            let far = |sum: i32| (f64::from(sum) / f64::from(count) + 0.5 - 20.0).abs();
            assert!(far(x) < 1.0 && far(y) < 1.0, "radius {radius}: {} {}", far(x), far(y));
        }
    }
}
