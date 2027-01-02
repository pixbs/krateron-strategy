//! How the planet lies in the hand: three axes, so no direction and no pole is another one than the rest.

use crate::View;
use crate::build::sphere::{Point3, acos, atan2, cross, dot, length, mul, unit};
use crate::maths::{Vec3, cos, sin};

/// Right, up and towards the viewer, each a direction on the planet.
pub(crate) type Axes = [Point3; 3];

pub(crate) fn exact(v: Vec3) -> Point3 {
    unit([v.x, v.y, v.z].map(f64::from))
}

pub(crate) fn rough([x, y, z]: Point3) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

/// From parts along these axes to a direction, and back.
pub(crate) fn sum(parts: Point3, axes: Axes) -> Point3 {
    std::array::from_fn(|k| (0..3).map(|i| parts[i] * axes[i][k]).sum())
}

pub(crate) fn parts(place: Point3, axes: Axes) -> Point3 {
    axes.map(|axis| dot(axis, place))
}

pub(crate) fn of(view: View) -> Axes {
    let [(sa, ca), (sb, cb), (sr, cr)] =
        [view.lon, view.lat, view.roll].map(|angle| (sin(angle.to_radians()), cos(angle.to_radians())));
    let toward = [cb * sa, sb, cb * ca];
    let right = [ca, 0., -sa];
    let level = [right, cross(toward, right), toward];
    [sum([cr, sr, 0.], level), sum([-sr, cr, 0.], level), toward]
}

pub(crate) fn view([right, _, toward]: Axes, zoom: f64) -> View {
    let level = toward[0].hypot(toward[2]);
    // over a pole every longitude is right, so it takes the one that needs no roll
    let lon = if level > 1e-7 { atan2(toward[0], toward[2]) } else { atan2(-right[2], right[0]) };
    let east = [cos(lon), 0., -sin(lon)];
    let roll = atan2(dot(right, cross(toward, east)), dot(right, east)).to_degrees();
    let roll = if roll.abs() < 1e-5 { 0. } else { roll };
    View { lon: lon.to_degrees(), lat: atan2(toward[1], level).to_degrees(), zoom, roll }
}

/// The planet turned in the picture: around this line, by its length.
pub(crate) fn turned(axes: Axes, way: Point3) -> Axes {
    let angle = length(way);
    if angle < 1e-12 {
        return axes;
    }
    let ([x, y, z], s, c) = (mul(way, 1. / angle), sin(angle), cos(angle));
    let k = 1. - c;
    let right = sum([x * x * k + c, x * y * k - z * s, x * z * k + y * s], axes);
    let toward = unit(sum([z * x * k - y * s, z * y * k + x * s, z * z * k + c], axes));
    // upright on each other again, so that no error grows
    let up = unit(cross(toward, right));
    [cross(up, toward), up, toward]
}

/// The shortest turn that brings one place of the picture to another.
pub(crate) fn between(from: Point3, to: Point3) -> Point3 {
    let axis = cross(from, to);
    let far = length(axis);
    if far < 1e-12 {
        return if dot(from, to) < 0. { [0., std::f64::consts::PI, 0.] } else { [0.; 3] };
    }
    mul(axis, atan2(far, dot(from, to)) / far)
}

/// The shortest turn from one to the other.
pub(crate) fn way(from: Axes, to: Axes) -> Point3 {
    let turn: Axes = to.map(|axis| parts(axis, from));
    let axis = [turn[2][1] - turn[1][2], turn[0][2] - turn[2][0], turn[1][0] - turn[0][1]];
    let (twice, trace) = (length(axis), turn[0][0] + turn[1][1] + turn[2][2]);
    if twice > 1e-6 {
        return mul(axis, atan2(twice, trace - 1.) / twice);
    }
    if trace > 0. {
        return mul(axis, 0.5);
    }
    // half around: the axis is what stays
    let most = (0..3).max_by(|a, b| turn[*a][*a].total_cmp(&turn[*b][*b])).unwrap_or(0);
    let stays = std::array::from_fn(|i| turn[most][i] + f64::from(i == most));
    mul(unit(stays), std::f64::consts::PI)
}

/// The shorter turn around `pivot` after which `north` stands straight above the middle, where `up` leads. None if it
/// never does.
pub(crate) fn righting(pivot: Point3, north: Point3, up: Point3) -> Option<f64> {
    // how far it stands to the right: a for the cosine of the turn, b for its sine, and c that stays
    let (d, side) = (dot(pivot, north), cross(pivot, north));
    let (a, b, c) = (north[0] - pivot[0] * d, side[0], pivot[0] * d);
    let far = a.hypot(b);
    if far < 1e-6 || far < c.abs() {
        return None;
    }
    let (from, off) = (atan2(b, a), acos(-c / far));
    let stands = |angle: &f64| {
        let turn = turned([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], mul(pivot, *angle));
        dot(parts(north, turn), up) > 0.
    };
    let angles = [from + off, from - off].map(|angle| atan2(sin(angle), cos(angle)));
    angles.into_iter().filter(stands).min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

/// Degrees that the planet has to turn from one view to another.
pub fn apart(from: View, to: View) -> f64 {
    length(way(of(from), of(to))).to_degrees()
}

/// A part of the shortest way from one view to another.
pub fn part(from: View, to: View, part: f64) -> View {
    if part <= 0. || part >= 1. {
        return if part <= 0. { from } else { to };
    }
    let (start, zoom) = (of(from), from.zoom + (to.zoom - from.zoom) * part);
    view(turned(start, mul(way(start, of(to)), part)), zoom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_is_the_same_after_its_axes() {
        for lon in (-170..180).step_by(25) {
            for lat in (-85..90).step_by(17) {
                for roll in (-170..180).step_by(25) {
                    let from = View { lon: lon.into(), lat: lat.into(), zoom: 0.5, roll: roll.into() };
                    let to = view(of(from), 0.5);
                    let off = [to.lon - from.lon, to.lat - from.lat, to.roll - from.roll];
                    assert!(off.iter().all(|off| off.abs() < 1e-6), "{from:?} became {to:?}");
                }
            }
        }
    }

    #[test]
    fn half_around_is_found_too() {
        for to in [View { lon: 180., ..View::default() }, View { roll: 180., ..View::default() }] {
            let way = way(of(View::default()), of(to));
            assert!((length(way) - std::f64::consts::PI).abs() < 1e-6, "{to:?}: {way:?}");
            let there = turned(of(View::default()), way);
            assert!(there.iter().zip(of(to)).all(|(a, b)| dot(*a, b) > 1. - 1e-9), "{to:?}");
        }
    }
}
