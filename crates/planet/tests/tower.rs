//! What a player reads from a tower: near whose it is, on the whole planet how many rings it has, too.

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
    for high in [false, true] {
        let rings = rings(&paint(Race::Basalt, high, 1, 0., ASIDE));
        assert_eq!(rings, 1 + usize::from(high), "high {high}");
    }
}

#[test]
fn the_light_is_that_of_the_side_and_nobody_has_one() {
    for (name, race) in Race::ALL {
        for (high, zoom, aside) in
            [false, true].into_iter().flat_map(|h| [(h, 0., ASIDE), (h, 1., ASIDE), (h, 1., 0.)])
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

#[test]
fn from_far_above_light_lies_around_the_snow_and_for_a_high_one_in_it_too() {
    for high in [false, true] {
        let picture = paint(Race::Basalt, high, 1, 0., 0.);
        let lit: Vec<usize> = (0..picture.tones.len()).filter(|i| is_side(picture.tones[*i])).collect();
        let columns = || lit.iter().map(|i| i % picture.width);
        let (left, right) = (columns().min().unwrap(), columns().max().unwrap());
        // The roof is the uppermost thing with light, and as high as it is wide.
        let start = (lit[0] / picture.width + (right - left) / 2) * picture.width;
        let row = &picture.tones[start + left..=start + right];
        assert_eq!(lights(row), 2 + usize::from(high), "high {high}");
    }
}
