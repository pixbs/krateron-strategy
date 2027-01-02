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
#[derive(Clone, Copy, Default)]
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
pub fn triangle(width: i32, height: i32, corners: [Corner; 3], row: impl FnMut(i32, i32, f32, f32, usize)) {
    convex::<3, 2>(width, height, corners, row);
}

/// The same for four corners, which must be flat and convex. One of them takes little longer than one triangle.
pub fn quad(width: i32, height: i32, corners: [Corner; 4], row: impl FnMut(i32, i32, f32, f32, usize)) {
    convex::<4, 3>(width, height, corners, row);
}

/// `M` is one less than `N`: so many edges at most lie on one side. The value comes from the first, second and last corner.
#[inline(always)]
fn convex<const N: usize, const M: usize>(
    width: i32,
    height: i32,
    corners: [Corner; N],
    mut row: impl FnMut(i32, i32, f32, f32, usize),
) {
    const ONE: i32 = 256;
    let snap = |v: f32| round(v.clamp(-8000., 8000.) * ONE as f32);
    let mut p = corners.map(|c| [i64::from(snap(c.x)), i64::from(snap(c.y))]);
    let mut value = corners.map(|c| c.value);
    let last = N - 1;
    let area = |p: &[[i64; 2]; N]| {
        (p[1][0] - p[0][0]) * (p[last][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[last][0] - p[0][0])
    };
    let mut size = area(&p);
    if size == 0 {
        return;
    }
    if size < 0 {
        p[1..].reverse();
        value[1..].reverse();
        size = -size;
    }
    let range = |axis: usize, end: i32| {
        let (low, high) = p[1..]
            .iter()
            .fold((p[0][axis], p[0][axis]), |(low, high), p| (low.min(p[axis]), high.max(p[axis])));
        let first = (low + 127) >> 8;
        let last = (high - 128) >> 8;
        (first.max(0) as i32, last.min(i64::from(end) - 1) as i32)
    };
    let ((x0, x1), (y0, y1)) = (range(0, width), range(1, height));
    if x0 > x1 || y0 > y1 {
        return;
    }

    // each edge: its value in the middle of the first pixel, and its steps to the right and up
    let middle = [i64::from(x0) * 256 + 128, i64::from(y0) * 256 + 128];
    let edges: [_; N] = std::array::from_fn(|i| {
        let (a, b) = (p[i], p[(i + 1) % N]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let owns = dy < 0 || dy == 0 && dx > 0;
        let here = dx * (middle[1] - a[1]) - dy * (middle[0] - a[0]) - i64::from(!owns);
        (here, -dy * 256, dx * 256)
    });
    let k = 1. / size as f32;
    let (vb, vc) = ((value[1] - value[0]) * k, (value[last] - value[0]) * k);
    let right = edges[last].1 as f32 * vb + edges[0].1 as f32 * vc;
    let up = edges[last].2 as f32 * vb + edges[0].2 as f32 * vc;
    let start = value[0] + edges[last].0 as f32 * vb + edges[0].0 as f32 * vc;

    // Most triangles are a few pixels wide. There it is quicker to ask each pixel than to find both ends of a row.
    if x1 - x0 < FEW {
        let most = (1 << (x1 - x0 + 1)) - 1;
        let mut here = edges.map(|edge| edge.0);
        for y in y0..=y1 {
            let (mut at, mut holds) = (here, 0_u32);
            for x in 0..FEW {
                holds |= u32::from(at.iter().fold(0, |any, at| any | at) >= 0) << x;
                at.iter_mut().zip(&edges).for_each(|(at, edge)| *at += edge.1);
            }
            holds &= most;
            if holds != 0 {
                let from = holds.trailing_zeros() as i32;
                let left = start + up * (y - y0) as f32 + right * from as f32;
                row(y, x0 + from, left, right, holds.count_ones() as usize);
            }
            here.iter_mut().zip(&edges).for_each(|(here, edge)| *here += edge.2);
        }
        return;
    }

    // A row starts at the edges that go down and ends at those that go up; one of the two sides may have all but one. There
    // are many short rows and no two are alike, so the way through them has no branches.
    let none = Side { here: 0., above: 0., share: 0. };
    let (mut starts, mut ends) = ([none; M], [Side { here: 1., share: FAR, ..none }; M]);
    let (mut first, mut second) = (0, 0);
    for (here, along, above) in edges {
        if along > 0 {
            starts[first] = Side { here: (along - 1 - here) as f64, above: -above as f64, share: share(along) };
            first += 1;
        } else {
            // a level edge ends a row before it starts or far behind the picture
            let share = if along == 0 { FAR } else { share(-along) };
            ends[second] = Side { here: (here + (-along).max(1)) as f64, above: above as f64, share };
            second += 1;
        }
    }
    for y in y0..=y1 {
        let n = f64::from(y - y0);
        let from = starts.iter().map(|side| side.at(n)).fold(0., |from, at| if at > from { at } else { from });
        let end = f64::from(x1 - x0 + 1);
        let to = ends.iter().map(|side| side.at(n)).fold(end, |to, at| if at < to { at } else { to });
        // only now cut to whole pixels, for that takes the longest
        let (from, to) = (from as i32, to as i32);
        if from < to {
            row(y, x0 + from, start + up * n as f32 + right * from as f32, right, (to - from) as usize);
        }
    }
}

/// So many pixels wide is a small triangle at most.
const FEW: i32 = 4;

/// One side of a triangle: divided by the step to the right it is a number of pixels. All but `share` are whole numbers.
#[derive(Clone, Copy)]
struct Side {
    here: f64,
    above: f64,
    share: f64,
}

/// Pixels, more than any picture has.
const FAR: f64 = 1e6;

impl Side {
    fn at(&self, row: f64) -> f64 {
        (self.here + self.above * row) * self.share
    }
}

/// A hair more than one over the step: so a product cut to a whole number is the exact quotient.
fn share(step: i64) -> f64 {
    (1. + 1. / (1_u64 << 46) as f64) / step as f64
}
