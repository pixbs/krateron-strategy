//! Triangles on a grid of pixels, by the rules of a graphics driver: places in 1/256 pixel, a pixel belongs to the
//! triangle that holds its middle, and to the right or upper one of two that share it.

use crate::maths::round;

/// A corner: place in pixels, and a value that is straight over the triangle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Corner {
    pub x: f32,
    pub y: f32,
    pub value: f32,
}

/// The corner weights of a triangle as planes over the picture.
#[derive(Clone, Copy)]
pub struct Weights {
    at: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
}

impl Weights {
    pub fn new([a, b, c]: [Corner; 3]) -> Self {
        let (ux, uy, vx, vy) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
        let k = 1. / (ux * vy - uy * vx);
        Self { at: [a.x, a.y], b: [vy * k, -vx * k], c: [-uy * k, ux * k] }
    }

    /// The parts of the second and the third corner in the middle of a pixel.
    pub fn at(&self, x: i32, y: i32) -> [f32; 2] {
        let (dx, dy) = (x as f32 + 0.5 - self.at[0], y as f32 + 0.5 - self.at[1]);
        [self.b[0] * dx + self.b[1] * dy, self.c[0] * dx + self.c[1] * dy]
    }
}

/// Calls `row(y, first x, value there, step of the value, number of pixels)` for each row of the triangle in the picture.
pub fn triangle(
    width: i32,
    height: i32,
    corners: [Corner; 3],
    mut row: impl FnMut(i32, i32, f32, f32, usize),
) {
    const ONE: i32 = 256;
    let snap = |v: f32| round(v.clamp(-8000., 8000.) * ONE as f32);
    let mut p = corners.map(|c| [i64::from(snap(c.x)), i64::from(snap(c.y))]);
    let mut value = corners.map(|c| c.value);
    let area = |p: &[[i64; 2]; 3]| {
        (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0])
    };
    let mut size = area(&p);
    if size == 0 {
        return;
    }
    if size < 0 {
        p.swap(1, 2);
        value.swap(1, 2);
        size = -size;
    }
    let range = |axis: usize, end: i32| {
        let (a, b, c) = (p[0][axis], p[1][axis], p[2][axis]);
        let first = (a.min(b).min(c) + 127) >> 8;
        let last = (a.max(b).max(c) - 128) >> 8;
        (first.max(0) as i32, last.min(i64::from(end) - 1) as i32)
    };
    let ((x0, x1), (y0, y1)) = (range(0, width), range(1, height));
    if x0 > x1 || y0 > y1 {
        return;
    }

    // each edge: its value in the middle of the first pixel, and its steps to the right and up
    let middle = [i64::from(x0) * 256 + 128, i64::from(y0) * 256 + 128];
    let edge = |i: usize| {
        let (a, b) = (p[i], p[(i + 1) % 3]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let owns = dy < 0 || dy == 0 && dx > 0;
        let here = dx * (middle[1] - a[1]) - dy * (middle[0] - a[0]) - i64::from(!owns);
        // a hair more than one over the step: so a product cut to a whole number is the exact quotient
        let share = (1. + 1. / (1_u64 << 46) as f64) / (dy * 256).abs() as f64;
        (here, -dy * 256, dx * 256, share)
    };
    let edges = [edge(0), edge(1), edge(2)];
    let k = 1. / size as f32;
    let (vb, vc) = ((value[1] - value[0]) * k, (value[2] - value[0]) * k);
    let right = edges[2].1 as f32 * vb + edges[0].1 as f32 * vc;
    let up = edges[2].2 as f32 * vb + edges[0].2 as f32 * vc;
    let start = value[0] + edges[2].0 as f32 * vb + edges[0].0 as f32 * vc;

    for y in y0..=y1 {
        let n = i64::from(y - y0);
        let (mut from, mut to) = (0_i64, i64::from(x1 - x0));
        for (e, along, above, share) in edges {
            let here = e + above * n;
            if along > 0 {
                if here < 0 {
                    from = from.max(((along - 1 - here) as f64 * share) as i64);
                }
            } else if here < 0 {
                to = -1;
            } else if along < 0 {
                to = to.min((here as f64 * share) as i64);
            }
        }
        if from <= to {
            row(
                y,
                x0 + from as i32,
                start + up * n as f32 + right * from as f32,
                right,
                (to - from + 1) as usize,
            );
        }
    }
}
