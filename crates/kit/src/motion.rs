//! How things move: whole pixels as plain functions of time. The numbers are those of
//! `docs/interface.md`, "Motion". Times are milliseconds, a picture is one of 12 a second.

/// The next column begins to rise so much later.
pub const RISE_NEXT: f64 = 30.0;
/// The light in the next column begins to climb so much later.
pub const CLIMB_NEXT: f64 = 80.0;

fn part(ms: f64, long: f64) -> f64 {
    (ms / long).clamp(0.0, 1.0)
}

/// Halves go up, as in the model.
fn whole(pixels: f64) -> i32 {
    (pixels + 0.5).floor() as i32
}

/// A column comes, or goes from `down` to `up`: how much of `way` it has behind it.
pub fn rise(ms: f64, way: i32) -> i32 {
    whole(f64::from(way) * (1.0 - (1.0 - part(ms, 160.0)).powi(3)))
}

/// A column goes: how much of `way` it still has before it.
pub fn sink(ms: f64, way: i32) -> i32 {
    whole(f64::from(way) * (1.0 - part(ms, 120.0).powi(2)))
}

/// The finger has left a pressed column: what is still added to its height.
pub fn release(ms: f64) -> i32 {
    whole(f64::from(crate::column::PRESSED) * (1.0 - part(ms, 60.0)))
}

/// Tapped but too dear: pixels to the side.
pub fn shake(ms: f64) -> i32 {
    const ASIDE: [i32; 6] = [2, -2, 2, -2, 1, -1];
    if ms < 0.0 { 0 } else { ASIDE.get((ms / 40.0) as usize).copied().unwrap_or(0) }
}

/// Light climbs from the lower edge to `height`.
pub fn climb(ms: f64, height: i32) -> i32 {
    whole(f64::from(height) * part(ms, 400.0))
}

/// Pixels a sign hops at most.
pub const HOP: i32 = 2;

/// Pixels upwards in a picture. `id` keeps signs from hopping all at once.
pub fn hop(picture: u32, id: u32) -> i32 {
    const UP: [i32; 5] = [0, 1, HOP, HOP, 1];
    UP.get(((picture % 12 + id % 12 * 5) % 12) as usize).copied().unwrap_or(0)
}

/// Whether a sign that flickers is there in a picture.
pub fn flicker(picture: u32) -> bool {
    !matches!(picture % 12, 3 | 5)
}

/// How high a column of the levels wants to stand above what the device covers. `size` makes it
/// higher, and so does the finger: it is `away` columns from here.
pub fn wave(upright: bool, size: i32, away: f64) -> f64 {
    let (least, each, bell) = if upright { (22.0, 13.0, 40.0) } else { (12.0, 7.0, 18.0) };
    least + each * f64::from(size) + bell * (-(away / 1.4).powi(2)).exp()
}

/// Where such a column stands in the next of 60 pictures a second.
pub fn follow(now: f64, wanted: f64) -> f64 {
    if (wanted - now).abs() < 1.0 { wanted } else { now + (wanted - now) * 0.33 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_ends_where_it_belongs() {
        assert_eq!([rise(-1.0, 80), rise(160.0, 80), rise(900.0, 80)], [0, 80, 80]);
        assert_eq!([sink(-1.0, 80), sink(120.0, 80)], [80, 0]);
        assert_eq!([release(0.0), release(60.0)], [-4, 0]);
        assert_eq!([shake(-1.0), shake(0.0), shake(239.0), shake(240.0)], [0, 2, -1, 0]);
        assert_eq!([climb(-1.0, 80), climb(400.0, 80)], [0, 80]);
        let there = (0..15).fold(40.0, |now, _| follow(now, 114.0));
        assert_eq!(there, 114.0);
    }
}
