//! What a player reads from a tower, near and on the whole planet: how many rings it has and whose they are.

use kit::{Picture, Tone};
use planet::build::Globe;
use planet::build::sphere::radius;
use planet::build::world::{Kind, Stand};
use planet::{Control, Frame, View};

const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };

/// So many degrees the tower stands above the middle of the picture, so that one sees its shaft.
const ASIDE: f64 = 45.;

/// One tower on a planet that belongs to one side as a whole, so that no border is lit.
fn paint(n: usize, high: bool, side: u8, zoom: f64, aside: f64) -> Picture {
    let mut stands = vec![Stand { kind: Kind::Empty, side, unit: None }; 10 * n * n + 2];
    let id = stands.len() / 2;
    stands[id].kind = Kind::Tower { high };
    let mut globe = Globe::new(n, stands);
    let whole = View { lon: 0., lat: 0., zoom: 0. };
    let view = Control::new(whole, radius(n) as f32, FRAME).facing(globe.up(id), zoom);
    globe.paint(View { lat: view.lat - aside, ..view }, FRAME, 0., false, true)
}

fn is_side(tone: Tone) -> bool {
    Tone::ALL[4..8].contains(&tone)
}

/// How many pieces of light lie in a row.
fn lights(row: &[Tone]) -> usize {
    row.chunk_by(|a, b| is_side(*a) == is_side(*b)).filter(|run| is_side(run[0])).count()
}

/// How many rings of two pixels or more the shaft has. A ring goes all across: the light of the roof has snow in it, only
/// a line at its edge goes across too. A dark joint of one pixel does not break it.
fn rings(picture: &Picture) -> usize {
    let across = |row: &[Tone]| {
        let lit = |i: usize| row.get(i).is_some_and(|tone| is_side(*tone));
        let joint = |i: usize| i > 0 && row[i] != Tone::Snow && lit(i - 1) && lit(i + 1);
        let whole: Vec<bool> = (0..row.len()).map(|i| lit(i) || joint(i)).collect();
        whole.split(|lit| !lit).map(<[bool]>::len).max().unwrap_or(0)
    };
    let rows: Vec<usize> = picture.tones.chunks(picture.width).map(across).collect();
    let widest = rows.iter().max().unwrap();
    rows.split(|lit| lit * 4 < widest * 3).filter(|ring| ring.len() >= 2).count()
}

#[test]
fn a_tower_has_one_ring_and_a_high_one_two_of_two_pixels_or_more() {
    for (n, zoom) in [2, 3, 4, 5, 6].into_iter().flat_map(|n| [(n, 0.), (n, 1.)]) {
        for high in [false, true] {
            let rings = rings(&paint(n, high, 1, zoom, ASIDE));
            assert_eq!(rings, 1 + usize::from(high), "size {n}, zoom {zoom}, high {high}");
        }
    }
}

#[test]
fn the_light_is_that_of_the_side_and_nobody_has_one() {
    for zoom in [0., 1.] {
        for side in 0..=4 {
            let picture = paint(4, true, side, zoom, ASIDE);
            let lit: Vec<Tone> = picture.tones.iter().copied().filter(|t| is_side(*t)).collect();
            assert_eq!(lit.is_empty(), side == 0, "side {side}, zoom {zoom}");
            assert!(lit.iter().all(|t| *t == Tone::ALL[3 + usize::from(side)]), "side {side}, zoom {zoom}");
        }
    }
}

#[test]
fn from_right_above_light_lies_around_the_snow_and_for_a_high_one_in_it_too() {
    for (n, zoom) in [2, 3, 4, 5, 6].into_iter().flat_map(|n| [(n, 0.), (n, 1.)]) {
        for high in [false, true] {
            let picture = paint(n, high, 1, zoom, 0.);
            let lit: Vec<usize> = (0..picture.tones.len()).filter(|i| is_side(picture.tones[*i])).collect();
            let columns = || lit.iter().map(|i| i % picture.width);
            let (left, right) = (columns().min().unwrap(), columns().max().unwrap());
            // The roof is the uppermost thing with light, and as high as it is wide.
            let start = (lit[0] / picture.width + (right - left) / 2) * picture.width;
            let row = &picture.tones[start + left..=start + right];
            assert_eq!(lights(row), 2 + usize::from(high), "size {n}, zoom {zoom}, high {high}");
        }
    }
}
