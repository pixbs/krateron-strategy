//! How the planet lies in the hand, as three axes: right, up and towards the viewer. SKETCH 2.0: both ways to turn it.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crate::build::sphere::{acos, atan2};
use crate::maths::{cos, sin};
use crate::{Vec3, View};

/// B, a free ball. Else A: north comes up again by itself.
pub static FREE: AtomicBool = AtomicBool::new(false);
/// The camera goes where a rival moves.
pub static FOLLOW: AtomicBool = AtomicBool::new(true);
/// No tips stand before the planet.
pub static QUIET: AtomicBool = AtomicBool::new(false);
/// A match opens near the own base.
pub static NEAR: AtomicBool = AtomicBool::new(false);

pub fn is_free() -> bool {
    FREE.load(Relaxed)
}

pub type Point = [f64; 3];
/// Each a direction on the planet. A turn of the picture is the same: its rows.
pub type Axes = [Point; 3];

pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn sum(parts: Point, axes: Axes) -> Point {
    std::array::from_fn(|k| (0..3).map(|i| parts[i] * axes[i][k]).sum())
}

pub fn long(a: Point) -> f64 {
    dot(a, a).sqrt()
}

pub fn exact(v: Vec3) -> Point {
    let p = [v.x, v.y, v.z].map(f64::from);
    let far = long(p).max(1e-12);
    p.map(|v| v / far)
}

pub fn rough([x, y, z]: Point) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

/// A place of the planet as the picture has it, and back.
pub fn seen(axes: Axes, ground: Point) -> Point {
    axes.map(|axis| dot(axis, ground))
}

pub fn of(view: View) -> Axes {
    let [(sa, ca), (sb, cb), (sr, cr)] =
        [view.lon, view.lat, view.roll].map(|angle| (sin(angle.to_radians()), cos(angle.to_radians())));
    let toward = [cb * sa, sb, cb * ca];
    let right = [ca, 0., -sa];
    let up = cross(toward, right);
    let mix = |a: f64, b: f64| std::array::from_fn(|i| right[i] * a + up[i] * b);
    [mix(cr, sr), mix(-sr, cr), toward]
}

pub fn view([right, _, toward]: Axes, zoom: f64) -> View {
    let level = toward[0].hypot(toward[2]);
    let lon = if level > 1e-7 { atan2(toward[0], toward[2]) } else { atan2(-right[2], right[0]) };
    let east = [cos(lon), 0., -sin(lon)];
    let roll = atan2(dot(right, cross(toward, east)), dot(right, east)).to_degrees();
    let roll = if roll.abs() < 1e-5 { 0. } else { roll };
    View { lon: lon.to_degrees(), lat: atan2(toward[1], level).to_degrees(), zoom, roll }
}

/// The turn around this line by its length.
pub fn by(way: Point) -> Axes {
    let angle = long(way);
    if angle < 1e-12 {
        return [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    }
    let [x, y, z] = way.map(|v| v / angle);
    let (s, c) = (sin(angle), cos(angle));
    let k = 1. - c;
    [
        [x * x * k + c, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, y * y * k + c, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, z * z * k + c],
    ]
}

/// The planet turned in the picture.
pub fn turned(axes: Axes, way: Point) -> Axes {
    let [right, up, toward] = by(way).map(|row| sum(row, axes));
    // so that no error grows
    let far = long(toward);
    let toward = toward.map(|v| v / far);
    let lean = dot(right, toward);
    let right: Point = std::array::from_fn(|i| right[i] - lean * toward[i]);
    let far = long(right);
    let right = right.map(|v| v / far);
    let _ = up;
    [right, cross(toward, right), toward]
}

/// The shortest turn that brings one place of the picture to another.
pub fn between(from: Point, to: Point) -> Point {
    let axis = cross(from, to);
    let far = long(axis);
    if far < 1e-12 {
        return if dot(from, to) < 0. { [0., std::f64::consts::PI, 0.] } else { [0.; 3] };
    }
    let angle = atan2(far, dot(from, to));
    axis.map(|v| v / far * angle)
}

/// The shortest turn from one to the other.
pub fn way(from: Axes, to: Axes) -> Point {
    let turn: Axes = to.map(|axis| from.map(|other| dot(axis, other)));
    let axis = [turn[2][1] - turn[1][2], turn[0][2] - turn[2][0], turn[1][0] - turn[0][1]];
    let (twice, trace) = (long(axis), turn[0][0] + turn[1][1] + turn[2][2]);
    let angle = atan2(twice, trace - 1.);
    if twice > 1e-6 {
        return axis.map(|v| v / twice * angle);
    }
    if trace > 0. {
        return axis.map(|v| v / 2.);
    }
    // half around: the axis is what stays
    let most = (0..3).max_by(|a, b| turn[*a][*a].total_cmp(&turn[*b][*b])).unwrap_or(0);
    let stays: Point = std::array::from_fn(|i| turn[most][i] + f64::from(i == most));
    let far = long(stays);
    stays.map(|v| v / far * std::f64::consts::PI)
}

/// A part of the way from one view to another.
pub fn part(from: View, to: View, part: f64) -> View {
    let axes = of(from);
    let way = way(axes, of(to)).map(|v| v * part);
    if part == 1. { to } else { view(turned(axes, way), from.zoom + (to.zoom - from.zoom) * part) }
}

/// The turn around `pivot` after which `north` lies straight above the middle; none if it never does.
pub fn upright(pivot: Point, north: Point, up: Point) -> Option<f64> {
    let (d, side) = (dot(pivot, north), cross(pivot, north));
    let (a, b, c) = (north[0] - pivot[0] * d, side[0], pivot[0] * d);
    let far = a.hypot(b);
    if far < 1e-6 || far < c.abs() {
        return None;
    }
    let (from, off) = (atan2(b, a), acos(-c / far));
    let short = |angle: f64| atan2(sin(angle), cos(angle));
    let stands = |angle: &f64| dot(seen(by(pivot.map(|v| v * angle)), north), up) > 0.;
    [from + off, from - off].map(short).into_iter().filter(stands).min_by(|a, b| a.abs().total_cmp(&b.abs()))
}
