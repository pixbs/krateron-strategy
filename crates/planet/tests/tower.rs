//! What a player reads from a tower, near and on the whole planet: how many rings it has and whose they are.

use kit::{Picture, Tone};
use planet::build::Globe;
use planet::build::sphere::radius;
use planet::build::world::{Kind, Stand};
use planet::{Control, Frame, View};

const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };

/// So many degrees the tower stands above the middle of the picture: from right above one sees only its roof.
const ASIDE: f64 = 45.;

/// One tower on a planet that belongs to one side as a whole, so that no border is lit.
fn paint(n: usize, high: bool, side: u8, zoom: f64) -> Picture {
    let mut stands = vec![Stand { kind: Kind::Empty, side, unit: None }; 10 * n * n + 2];
    let id = stands.len() / 2;
    stands[id].kind = Kind::Tower { high };
    let mut globe = Globe::new(n, stands);
    let whole = View { lon: 0., lat: 0., zoom: 0. };
    let view = Control::new(whole, radius(n) as f32, FRAME).facing(globe.up(id), zoom);
    globe.paint(View { lat: view.lat - ASIDE, ..view }, FRAME, 0., false, true)
}

fn is_side(tone: Tone) -> bool {
    Tone::ALL[4..].contains(&tone)
}

/// The rings from above, in pixels, where the picture has most light. Only dark rock parts two rings, not snow.
fn rings(picture: &Picture) -> Vec<usize> {
    let column = |x: usize| picture.tones.iter().skip(x).step_by(picture.width).copied();
    let brightest = (0..picture.width).max_by_key(|x| column(*x).filter(|t| is_side(*t)).count()).unwrap();
    let tones: Vec<Tone> = column(brightest).collect();
    let parts = tones.split(|tone| matches!(tone, Tone::Night | Tone::Shade));
    parts.map(|part| part.iter().filter(|t| is_side(**t)).count()).filter(|lit| *lit > 0).collect()
}

#[test]
fn a_tower_has_one_ring_and_a_high_one_two_of_two_pixels_or_more() {
    for (n, zoom) in [2, 3, 4, 5, 6].into_iter().flat_map(|n| [(n, 0.), (n, 1.)]) {
        for high in [false, true] {
            let rings = rings(&paint(n, high, 1, zoom));
            let right = rings.len() == 1 + usize::from(high) && rings.iter().all(|lit| *lit >= 2);
            assert!(right, "size {n}, zoom {zoom}, high {high}: {rings:?}");
        }
    }
}

#[test]
fn the_light_is_that_of_the_side_and_nobody_has_one() {
    for zoom in [0., 1.] {
        for side in 0..=4 {
            let picture = paint(4, true, side, zoom);
            let lit: Vec<Tone> = picture.tones.iter().copied().filter(|t| is_side(*t)).collect();
            assert_eq!(lit.is_empty(), side == 0, "side {side}, zoom {zoom}");
            assert!(lit.iter().all(|t| *t == Tone::ALL[3 + usize::from(side)]), "side {side}, zoom {zoom}");
        }
    }
}
