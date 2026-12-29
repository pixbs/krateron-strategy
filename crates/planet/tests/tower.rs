//! What a player reads from a tower: whose it is, and on the whole planet that its light is in one piece.

use kit::{Picture, Tone};
use planet::build::Globe;
use planet::build::marks::Marks;
use planet::build::materials::materials;
use planet::build::mesh::Maker;
use planet::build::moving::Move;
use planet::build::sphere::radius;
use planet::build::tower::towers;
use planet::build::world::{Kind, Race, Stand, World};
use planet::{Colour, Control, Frame, Material, View};

const FRAME: Frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };

/// The planet that a match shows with its far drawing, and how wide it is on a phone as a whole.
const FAR: (usize, usize) = (6, 234);

/// So many degrees the tower stands above the middle of the picture, so that one sees its shaft.
const ASIDE: f64 = 45.;

/// One tower on a planet that belongs to one side as a whole, so that no border is lit.
fn paint(race: Race, high: bool, side: u8, zoom: f64, aside: f64) -> Picture {
    let (n, width) = if zoom > 0. { (4, FRAME.width) } else { FAR };
    let mut stands = vec![Stand { kind: Kind::Empty, side, unit: None }; 10 * n * n + 2];
    let id = stands.len() / 2;
    stands[id].kind = Kind::Tower { high };
    let mut globe = Globe::of(n, stands, [race; 4]);
    let whole = View { lon: 0., lat: 0., zoom: 0. };
    let frame = Frame { width, ..FRAME };
    let view = Control::new(whole, radius(n) as f32, frame).facing(globe.up(id), zoom);
    globe.paint(View { lat: view.lat - aside, ..view }, frame, 0., false, true)
}

fn is_side(tone: Tone) -> bool {
    Tone::ALL[4..8].contains(&tone)
}

/// How many pixels each piece of light has. Pieces touch at their corners, too.
fn pieces(picture: &Picture) -> Vec<usize> {
    let mut lit: Vec<bool> = picture.tones.iter().map(|tone| is_side(*tone)).collect();
    let mut all = Vec::new();
    while let Some(first) = lit.iter().position(|lit| *lit) {
        let (mut open, mut size) = (vec![first], 0);
        lit[first] = false;
        while let Some(at) = open.pop() {
            size += 1;
            for beside in (0..9).map(|k| at + k / 3 * picture.width + k % 3 - picture.width - 1) {
                if std::mem::take(&mut lit[beside]) {
                    open.push(beside);
                }
            }
        }
        all.push(size);
    }
    all
}

#[test]
fn from_far_above_a_tower_has_one_light_and_no_race_shows_loose_dots() {
    for (name, race) in Race::ALL {
        for high in [false, true] {
            let pieces = pieces(&paint(race, high, 1, 0., 0.));
            assert!((1..=1 + usize::from(high)).contains(&pieces.len()), "{name}, high {high}: {pieces:?}");
            assert!(pieces.iter().all(|size| *size >= 8), "{name}, high {high}: {pieces:?}");
        }
    }
}

#[test]
fn the_light_is_that_of_the_side_and_nobody_has_one() {
    for (name, race) in Race::ALL {
        for (high, zoom, aside) in
            [false, true].into_iter().flat_map(|h| [(h, 0., ASIDE), (h, 0., 0.), (h, 1., ASIDE), (h, 1., 0.)])
        {
            for side in 0..=4 {
                let what = format!("{name}, high {high}, side {side}, zoom {zoom}, aside {aside}");
                let picture = paint(race, high, side, zoom, aside);
                let lit: Vec<Tone> = picture.tones.iter().copied().filter(|t| is_side(*t)).collect();
                assert_eq!(lit.len() > 8, side > 0, "{what}: {} pixels", lit.len());
                assert!(lit.iter().all(|t| *t == Tone::ALL[3 + usize::from(side)]), "{what}");
            }
        }
    }
}

#[test]
fn basalt_keeps_to_its_four_tones() {
    let kinds = [false, true].map(|high| Stand { kind: Kind::Tower { high }, side: 1, unit: None });
    let stands: Vec<Stand> = kinds.into_iter().cycle().take(162).collect();
    let (table, mut maker) = (materials(), Maker::default());
    towers(&World::new(4, &stands), &mut maker);
    for face in &maker.mesh.faces {
        let Material { walls, top, .. } = table[usize::from(face.material)];
        for tone in walls.into_iter().chain(top) {
            assert!(!matches!(tone, Colour::Dusk | Colour::Steel | Colour::Pale | Colour::Frost), "{tone:?}");
        }
    }
}

#[test]
fn a_tower_comes_out_of_the_snow_as_a_whole() {
    for (name, race) in Race::ALL {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 1, unit: None }; 162];
        stands[81].kind = Kind::Tower { high: true };
        let mut globe = Globe::of(4, stands.clone(), [race; 4]);
        let whole = View { lon: 0., lat: 0., zoom: 0. };
        let view = Control::new(whole, radius(4) as f32, FRAME).facing(globe.up(81), 1.);
        let view = View { lat: view.lat - ASIDE, ..view };
        // How high it stands in the picture.
        let mut top = |share: f64| {
            globe.play(stands.clone(), Marks::default(), vec![Move::Rise { at: 81, share }]);
            globe.paint(view, FRAME, 0., false, true);
            let [_, foot] = globe.at(81, 0.).unwrap();
            foot - globe.top(81).unwrap()[1]
        };
        let steps: Vec<i32> = [0., 0.2, 0.4, 0.6, 0.8, 1.].map(&mut top).to_vec();
        assert!(steps.is_sorted() && steps[5] > steps[0] + 12, "{name}: {steps:?}");
    }
}
