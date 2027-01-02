//! What lies on top of the planet: borders beside those of the original, and a drawing for every unit.

#[allow(dead_code)]
mod load;

use kit::Tone;
use planet::build::marks::{Marks, lines, marks};
use planet::build::mesh::Maker;
use planet::build::world::{Kind, Pose, Race, Site, Stand, Unit, World};
use planet::{Colour, Frame, Globe, Home, Line, View};

fn open(n: usize) -> (World, load::World) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenes");
    let state = std::fs::read_to_string(folder.join(format!("{n}.state"))).unwrap();
    (load::state(&state), load::world(&std::fs::read(folder.join(format!("{n}.mesh"))).unwrap()))
}

#[test]
fn borders_equal_the_original_but_for_the_cuts() {
    for n in [2, 3, 4, 6] {
        let (world, theirs) = open(n);
        let mut maker = Maker::default();
        marks(&world, &mut maker, &Marks::default(), 2., &[]);
        for side in 1..=4 {
            let of = |lines: &[Line]| -> Vec<Line> {
                lines.iter().filter(|l| world.sites[usize::from(l.tile)].side == side).copied().collect()
            };
            let (ours, theirs) = (of(&maker.mesh.lines), of(&theirs.layers[2].lines));
            assert_eq!(ours.len(), theirs.len() * usize::from(side), "n = {n}, side {side}");
            for (a, b) in ours.iter().zip(&theirs).filter(|_| side == 1) {
                let apart = [0, 1].map(|end| (a.ends[end] - b.ends[end]).length());
                assert!(a.tile == b.tile && apart.iter().all(|d| *d < 1e-3), "n = {n}: {a:?}, {b:?}");
            }
        }
    }
}

const FRAME: Frame = Frame { width: 260, height: 563, above: 60., below: 90., point: 2. };

fn globe(n: usize) -> (World, Vec<Stand>, Globe) {
    let (world, _) = open(n);
    let stand = |site: &Site| Stand { kind: site.kind, side: site.side, unit: site.unit };
    let stands: Vec<Stand> = world.sites.iter().map(stand).collect();
    (world, stands.clone(), Globe::new(n, stands))
}

fn above(globe: &Globe, id: usize) -> View {
    let up = globe.up(id);
    let [lon, lat] = [up.x.atan2(up.z), up.y.asin()].map(|angle| f64::from(angle).to_degrees());
    View { lon, lat, zoom: 1., roll: 0. }
}

/// The picture with these marks, and which tile each of its pixels shows.
fn seen(globe: &mut Globe, stands: &[Stand], view: View, marks: Marks) -> (Vec<Tone>, Vec<Option<usize>>) {
    globe.show(stands.to_vec(), marks);
    let picture = globe.paint(view, FRAME, 0., false, true);
    let pixels = (0..FRAME.height as i32).flat_map(|y| (0..FRAME.width as i32).map(move |x| [x, y]));
    (picture.tones, pixels.map(|[x, y]| globe.pick(x, y)).collect())
}

/// A tile of the land and what lies beside it.
fn around(world: &World, stands: &[Stand]) -> (usize, Vec<usize>) {
    let land = |id: &usize| stands[*id].kind != Kind::Sea;
    let beside = |id: usize| world.tiles[id].beside.iter().copied().filter(land).collect::<Vec<_>>();
    let id = (0..stands.len()).filter(land).max_by_key(|id| beside(*id).len()).unwrap();
    (id, beside(id))
}

#[test]
fn what_can_be_reached_stays_bright_and_flat_and_all_else_is_dark() {
    let (world, stands, mut globe) = globe(3);
    let (id, reach) = around(&world, &stands);
    for zoom in [0., 1.] {
        let view = View { zoom, ..above(&globe, id) };
        let (before, tiles) = seen(&mut globe, &stands, view, Marks::default());
        let marks = Marks { chosen: Some(id), reach: reach.clone(), side: 1, ..Marks::default() };
        let (after, now) = seen(&mut globe, &stands, view, marks);
        assert!(tiles == now, "no tile moves");
        let mut counts = [0; 2];
        for ((was, is), tile) in before.iter().zip(&after).zip(&tiles) {
            let Some(tile) = tile else {
                // at the rim a border goes a pixel beyond its tile
                assert!(was == is || Tone::ALL[4..8].contains(is), "the sky: {was:?} became {is:?}");
                continue;
            };
            let lit = *tile == id || reach.contains(tile);
            counts[usize::from(lit)] += 1;
            // the thin line between two of them is glacier, and a head before the chosen tile has an edge of night
            let border = stands[*tile].side > 0 && *is == Tone::side(stands[*tile].side - 1);
            let line = [Tone::Red, Tone::Glacier, Tone::Night].contains(is) || Tone::ALL[4..8].contains(was);
            assert!(!lit || was == is || line || border, "{tile}: {was:?} became {is:?}");
            assert!(lit || ![Tone::Snow, Tone::Frost, Tone::Glacier].contains(is), "{tile} is dark");
        }
        assert!(counts.iter().all(|count| *count > 1000), "{counts:?}");
    }
}

#[test]
fn every_border_is_bolder_while_something_can_be_reached() {
    for n in [2, 3, 4, 6] {
        let (world, _) = open(n);
        let lines = |marks_: Marks| {
            let mut maker = Maker::default();
            marks(&world, &mut maker, &marks_, 2., &[]);
            maker.mesh.lines
        };
        let own = |id: &usize| world.sites[*id].side == 1;
        let chosen = (0..world.tiles.len()).find(own);
        let reach = (0..world.tiles.len()).filter(|id| world.sites[*id].side < 2).collect();
        let mut calm = lines(Marks::default());
        assert_eq!(lines(Marks { chosen, side: 1, ..Marks::default() }).len(), calm.len(), "n = {n}: no way");
        let (thin, bold): (Vec<_>, Vec<_>) = lines(Marks { chosen, reach, side: 1, ..Marks::default() })
            .into_iter()
            .partition(|line| line.colour == Colour::Glacier);
        assert!(!thin.is_empty() && bold.len() == 9 * calm.len(), "n = {n}: the borders");
        calm.retain(|line| !bold.iter().any(|other| other.tile == line.tile && other.ends == line.ends));
        assert!(calm.is_empty(), "n = {n}: none is elsewhere");
    }
}

#[test]
fn nothing_goes_dark_where_nothing_can_be_reached() {
    let (world, stands, mut globe) = globe(3);
    let (id, _) = around(&world, &stands);
    let view = above(&globe, id);
    let (before, tiles) = seen(&mut globe, &stands, view, Marks::default());
    let (after, _) = seen(&mut globe, &stands, view, Marks { chosen: Some(id), side: 1, ..Marks::default() });
    let changed = before.iter().zip(&after).zip(&tiles).filter(|((was, is), _)| was != is);
    let changed: Vec<_> = changed.map(|((_, is), tile)| (*is, *tile)).collect();
    assert!(changed.len() > 50 && changed.iter().all(|change| *change == (Tone::Red, Some(id))));
}

#[test]
fn the_lines_of_a_chosen_tile_get_thinner_and_end_long_before_its_middle() {
    for room in [12., 20., 31., 60., 95.] {
        for beat in 0..24 {
            let lines = lines(room, Some(beat as f32 / 12.));
            let ends = (0.27 * room).max(6.);
            assert!(lines.iter().all(|line| line.end <= ends), "{room}, {beat}: {lines:?}");
            // those that have left the border, from there inwards or the other way round
            let mut free: Vec<_> = lines.into_iter().filter(|line| line.start > 0.).collect();
            free.sort_by(|a, b| a.start.total_cmp(&b.start));
            let thick = |line: &std::ops::Range<f32>| line.end - line.start;
            assert!(free.iter().all(|line| thick(line) > 0.99), "{room}, {beat}: {free:?}");
            for two in free.windows(2) {
                assert!(
                    thick(&two[0]) >= thick(&two[1]) && two[1].start - two[0].end > 0.9,
                    "{room}: {two:?}"
                );
            }
        }
        let moves = (0..12).map(|beat| lines(room, Some(beat as f32 / 12.))).collect::<Vec<_>>();
        assert!(moves.windows(2).all(|two| two[0] != two[1]) && lines(room, None) == lines(room, None));
    }
}

/// The bright tiles of the black planet have the tone that dark heads and thin lines have on its black ground.
#[test]
fn on_lava_a_head_that_is_done_is_seen_on_a_bright_tile() {
    let (world, mut stands, _) = globe(3);
    let (id, reach) = around(&world, &stands);
    let view = above(&Globe::new(3, stands.clone()), id);
    let marks = Marks { chosen: Some(id), reach: reach.clone(), side: 1, ..Marks::default() };
    let mut night = |unit: Option<Unit>| {
        stands[reach[0]] = Stand { kind: Kind::Empty, side: 1, unit };
        let mut globe = Globe::at_home(Home::LAVA, 3, stands.clone(), [Race::Basalt; 4]);
        let (tones, tiles) = seen(&mut globe, &stands, view, marks.clone());
        tones
            .iter()
            .zip(&tiles)
            .filter(|(tone, tile)| **tone == Tone::Night && **tile == Some(reach[0]))
            .count()
    };
    let bare = night(None);
    let done = night(Some(Unit { rank: 1, pose: Pose::Done }));
    assert!(done > bare + 100, "{done} pixels of night with three heads, {bare} without");
}
