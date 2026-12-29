//! What a player reads from a tower: whose it is, and on the whole planet that its light is in one piece.

use kit::{Picture, Tone};
use planet::build::Globe;
use planet::build::marks::Marks;
use planet::build::materials::materials;
use planet::build::mesh::Maker;
use planet::build::moving::Move;
use planet::build::sphere::{radius, sphere};
use planet::build::tower::{begins, towers};
use planet::build::world::{Kind, Pose, Race, Stand, Unit, World};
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

/// Pictures of a loop, 12 a second.
const LOOP: usize = 24 * 12;
const SMALL: Frame = Frame { width: 130, height: 170, ..FRAME };

/// A tower in the middle of a small picture, so many degrees above it.
struct Turning {
    globe: Globe,
    view: View,
    id: usize,
    beat: usize,
}

impl Turning {
    fn new(race: Race, high: bool, side: u8, [zoom, aside]: [f64; 2], unit: Option<Unit>) -> Self {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 1, unit: None }; 162];
        stands[81] = Stand { kind: Kind::Tower { high }, side, unit };
        let globe = Globe::of(4, stands, [race; 4]);
        let whole = View { lon: 0., lat: 0., zoom: 0. };
        let view = Control::new(whole, radius(4) as f32, SMALL).facing(globe.up(81), zoom);
        Self { globe, view: View { lat: view.lat - aside, ..view }, id: 81, beat: 0 }
    }

    /// The picture so many beats later. A tower goes on by three beats at most between two of them.
    fn after(&mut self, beats: usize) -> Picture {
        let to = self.beat + beats;
        while self.beat < to {
            self.beat += (to - self.beat).min(3);
            self.globe.paint(self.view, SMALL, self.beat as f32 / 12., false, false);
        }
        self.globe.paint(self.view, SMALL, self.beat as f32 / 12., false, false)
    }

    fn stands(&mut self) -> Picture {
        self.globe.paint(self.view, SMALL, 0., false, true)
    }
}

fn all() -> impl Iterator<Item = (&'static str, Race, bool)> {
    Race::ALL.into_iter().flat_map(|(name, race)| [false, true].map(|high| (name, race, high)))
}

fn differs(a: &Picture, b: &Picture) -> usize {
    a.tones.iter().zip(&b.tones).filter(|(a, b)| a != b).count()
}

#[test]
fn a_loop_ends_where_it_began_and_nothing_jumps() {
    for (name, race, high) in all() {
        let mut tower = Turning::new(race, high, 1, [1., 10.], None);
        let mut last = tower.after(0);
        let (first, mut moved) = (last.clone(), 0);
        for _ in 0..LOOP / 3 {
            let next = tower.after(3);
            let news = differs(&last, &next);
            assert!(news < 450, "{name}, high {high}: {news} pixels at once, beat {}", tower.beat);
            moved += usize::from(news > 0);
            last = next;
        }
        assert!(moved > LOOP / 5, "{name}, high {high} moves {moved} times");
        // A sum of small steps is never exactly whole.
        assert!(differs(&first, &last) < 12, "{name}, high {high}: {} pixels", differs(&first, &last));
    }
}

#[test]
fn what_turns_is_drawn_over_ground_that_is_not_drawn_again() {
    for (name, race, high) in all() {
        let mut tower = Turning::new(race, high, 1, [1., 10.], None);
        for beat in 0..4 {
            let picture = tower.after(2);
            let stands = |id| if id == 81 { Kind::Tower { high } } else { Kind::Empty };
            let stands = (0..162).map(|id| Stand { kind: stands(id), side: 1, unit: None }).collect();
            tower.globe.show(stands, Marks::default());
            assert!(tower.after(0) == picture, "{name}, high {high}, picture {beat}");
        }
    }
}

#[test]
fn a_tower_stands_from_far_away_without_light_and_where_nothing_moves() {
    for (side, zoom) in [(0, 1.), (1, 0.)] {
        let mut tower = Turning::new(Race::Shell, true, side, [zoom, 10.], None);
        let first = tower.after(1);
        assert!(tower.after(36) == first, "side {side}, zoom {zoom}");
    }
    let mut tower = Turning::new(Race::Shell, true, 1, [1., 10.], None);
    let first = tower.stands();
    assert!(tower.stands() == first);
    let begun = tower.after(36);
    assert!(begun != first);
    assert!(tower.stands() == begun, "it stops where it is");
    tower.beat += 1000;
    assert!(tower.after(0) == begun, "and goes on from there");
}

#[test]
fn two_towers_side_by_side_are_not_at_the_same_moment() {
    for n in 2..=6 {
        let tiles = sphere(n);
        let begins = begins(&tiles);
        for (tile, beside) in tiles.iter().flat_map(|tile| tile.beside.iter().map(|k| (tile.id, *k))) {
            assert!(
                (begins[tile] - begins[beside]).abs() > 0.1,
                "{tile} and {beside} on a planet of size {n}"
            );
        }
    }
}

#[test]
fn the_head_of_no_squad_is_hidden_at_any_moment() {
    for (name, race, high) in all() {
        for aside in [-15., 0., 25.] {
            let unit = Unit { rank: 3, pose: Pose::Ready };
            let mut tower = Turning::new(race, high, 1, [1., aside], Some(unit));
            for _ in 0..16 {
                tower.after(LOOP / 16);
                tower.stands();
                let figures = tower.globe.figures(tower.id);
                assert_eq!(figures.len(), 3);
                for [left, top, right, _] in figures {
                    let ([x, half], y) = ([(left + right) / 2, (right - left) / 2], top + (right - left) / 2);
                    let spots =
                        [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1]].map(|[a, b]| [a * half / 2, b * half / 2]);
                    let seen = |[a, b]: [i32; 2]| tower.globe.body(x + a, y + b) == Some(tower.id);
                    assert!(spots.into_iter().all(seen), "{name}, high {high}, beat {}, {x} {y}", tower.beat);
                }
            }
        }
    }
}

#[test]
fn a_tower_that_has_risen_goes_on_from_where_it_stood() {
    for (name, race, high) in all() {
        let mut tower = Turning::new(race, high, 1, [1., 10.], None);
        tower.after(40);
        let mut stands = vec![Stand { kind: Kind::Empty, side: 1, unit: None }; 162];
        stands[81].kind = Kind::Tower { high };
        let up = |share| vec![Move::Rise { at: 81, share }];
        tower.globe.play(stands.clone(), Marks::default(), up(0.6));
        tower.after(12);
        tower.globe.play(stands.clone(), Marks::default(), up(1.));
        let up = tower.after(1);
        tower.globe.show(stands, Marks::default());
        let news = differs(&up, &tower.after(0));
        // The light on the tops of its frame.
        assert!(news < 40, "{name}, high {high}: {news} pixels");
    }
}
