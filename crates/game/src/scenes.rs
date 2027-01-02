//! Every screen in every state has a name, so it can be looked at without playing up to it:
//! `cargo x look <name>`, and `?scene=<name>` on every preview. Each module lists its own; the
//! names are those of the pictures in `docs/interface`.

use kit::bar::Bar;
use kit::character::{self, Character, Mood, Now, Speech, Who};
use kit::column;
use kit::key::{self, Form, Key, Touch};
use kit::sprite::{Look, Paint, Sheet, Sprite};
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion, text};
use planet::build::acts::pictures;
use planet::build::chance::noise3;
use planet::build::marks::Marks;
use planet::build::moving::Move;
use planet::build::run::{Goes, Times};
use planet::build::sphere::{Point3, sphere, tile_at};
use planet::build::world::{Kind, Looks, Pose, Race, Stand, Unit};
use planet::{Colours, Globe, Ground, Home, View};
use rules::planets;

use crate::place::{Frame, Place, Shared, Still};
use crate::play::hud::Zones;
use crate::play::stage::stand;
use crate::{
    Control, Input, anew, ball, controls, free, guide, languages, logbook, map, play, score, settings, shown,
    speed, test, title,
};

/// A name, and what stands there.
pub(crate) type Scene = (&'static str, fn() -> Box<dyn Place>);

const PARTS: &[Scene] = &[
    ("palette", || Box::new(Still(palette))),
    ("letters", || Box::new(Still(letters))),
    ("letters-big", || Box::new(Still(letters_big))),
    ("letters-lines", || Box::new(Still(|picture| lines(picture, &LINES)))),
    ("letters-lines-cyrillic", || Box::new(Still(|picture| lines(picture, &CYRILLIC_LINES)))),
    ("letters-cyrillic", || Box::new(Still(|picture| lines(picture, &CYRILLIC)))),
    ("letters-cyrillic-more", || Box::new(Still(|picture| lines(picture, &MORE_CYRILLIC)))),
    ("signs", || Box::new(Still(flat_signs))),
    ("signs-tones", || Box::new(Still(signs_tones))),
    ("keys", || Box::new(Still(keys))),
    ("stock", || Box::new(Still(stores))),
    ("motion", || Box::new(Still(moments))),
    ("squads", || Box::new(Squads::new(1., OPEN, open_land))),
    ("squads-far", || Box::new(Squads::new(0., OPEN, open_land))),
    ("squads-races", || Box::new(Still(|picture| races(picture, 1., [(1, false), (2, true)])))),
    ("squads-races-far", || Box::new(Still(|picture| races(picture, 0., [(3, false), (4, false)])))),
    ("towers-turn", || Box::new(Still(towers_turn))),
    ("home-tether-wind", || Box::new(Still(gusts))),
    ("colours", || Box::new(Grounds::of(Colours::Ice))),
    ("squads-rim", || Box::new(Squads { east: EAST - 57., ..Squads::new(0., OPEN, rim) })),
    ("squads-run", || Box::new(Still(|picture| ways(picture, &RUNS.map(|way| (Race::Basalt, way)), None)))),
    ("squads-strike", || {
        Box::new(Still(|picture| ways(picture, &STRIKES.map(|way| (Race::Basalt, way)), None)))
    }),
    ("squads-races-run", || Box::new(Still(|picture| ways(picture, &five(RUNS[1]), Some(1))))),
    ("squads-races-strike", || {
        Box::new(Still(|picture| ways(picture, &five((3, &[3, 6], Kind::Empty, Some(1))), Some(3))))
    }),
    ("squads-races-wind", || Box::new(Still(wind))),
    ("squads-tiles", || Box::new(Squads::new(1., BUILT, built))),
    ("squads-bought", || Box::new(Still(|picture| strips(picture, &[(1, Pose::Rising)])))),
    ("squads-rank", || Box::new(Still(|picture| strips(picture, &[(2, Pose::Growing), (3, Pose::Growing)])))),
    ("squads-lost", || Box::new(Still(|picture| strips(picture, &[(3, struck), (3, dark)])))),
    ("character-ring", || Moods::of(Who::Ring)),
    ("character-other", || Moods::of(Who::Other)),
    ("character-pilot", || Moods::of(Who::Pilot)),
    ("character-hood", || Moods::of(Who::Hood)),
    ("character-siren", || Moods::of(Who::Siren)),
    ("character-knight", || Moods::of(Who::Knight)),
    ("character-lid", || Moods::of(Who::Lid)),
    ("character-hat", || Moods::of(Who::Hat)),
    ("character-cap", || Moods::of(Who::Cap)),
    ("character-ticket", || Moods::of(Who::Ticket)),
    ("character-harp", || Moods::of(Who::Harp)),
    ("character-kettle", || Moods::of(Who::Kettle)),
    ("character-lamp", || Moods::of(Who::Lamp)),
    ("character-bellows", || Moods::of(Who::Bellows)),
    ("character-level", || Moods::of(Who::Level)),
    ("character-needle", || Moods::of(Who::Needle)),
    ("character-cage", || Moods::of(Who::Cage)),
    ("character-plug", || Moods::of(Who::Plug)),
];

fn all() -> impl Iterator<Item = &'static Scene> {
    let modules = [
        PARTS,
        title::SCENES,
        map::SCENES,
        crate::store::SCENES,
        crate::tabs::SCENES,
        guide::SCENES,
        logbook::SCENES,
        languages::SCENES,
        settings::SCENES,
        anew::SCENES,
        ball::SCENES,
        score::SCENES,
        shown::SCENES,
        play::stage::SCENES,
        play::hud::SCENES,
        play::hand::SCENES,
        play::things::SCENES,
        play::skills::SCENES,
        play::motion::SCENES,
        play::rival::SCENES,
        play::fog::SCENES,
        play::lost::SCENES,
        play::pause::SCENES,
        play::people::SCENES,
        play::ending::SCENES,
        play::teach::SCENES,
        play::lesson::SCENES,
        play::line::SCENES,
        play::talk::SCENES,
        controls::SCENES,
        speed::SCENES,
        // A shell has no scene of the test menu.
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
        test::SCENES,
    ];
    modules.into_iter().flatten()
}

/// The names of all scenes.
pub fn scenes() -> Vec<&'static str> {
    all().map(|(name, _)| *name).collect()
}

/// `colours-moss` is `colours` at the second page or a later one.
pub(crate) fn open(name: &str) -> Option<Box<dyn Place>> {
    if let Some(colours) = name.strip_prefix("colours-").and_then(Colours::named) {
        return Some(Box::new(Grounds::of(colours)));
    }
    let id = |head: &str| name.strip_prefix(head).and_then(|id| id.parse::<u32>().ok());
    if let Some(id) = id("near-") {
        return crate::map::beside(id, false);
    }
    if let Some(id) = id("won-") {
        return crate::map::beside(id, true);
    }
    if let Some(id) = id("play-") {
        return Some(Box::new(crate::play::Play::start(id, false)));
    }
    all().find(|(known, _)| *known == name).map(|(_, open)| open())
}

/// Where one looks at, in degrees: to the east there is room for four tiles side by side, and from the south they are seen
/// from the front. The second number is for Near, where the picture shows the ground above the middle.
const EAST: f64 = 4.85;
const SOUTH: [f64; 2] = [-14., -32.];

/// Squads on four tiles in a row and three rows, the first one behind, in the colours of all sides from the left. A tap
/// lets those kneel who stand, and the others get up.
struct Squads {
    globe: Globe,
    stands: Vec<Stand>,
    zoom: f64,
    /// Where one looks at, in degrees.
    east: f64,
    time: f64,
}

/// Degrees to the north of the middle row, and from one row to the next.
type Rows = [f64; 2];
const OPEN: Rows = [2.9, 11.5];
const BUILT: Rows = [-3., 14.];

/// The three ranks, every other one done.
fn open_land(side: u8, row: u8) -> (Kind, Unit) {
    let pose = if (side + row).is_multiple_of(2) { Pose::Done } else { Pose::Ready };
    (Kind::Empty, Unit { rank: row, pose })
}

/// The three ranks, every other one on a base.
fn rim(side: u8, row: u8) -> (Kind, Unit) {
    let kind = if (side + row).is_multiple_of(2) { Kind::Base } else { Kind::Empty };
    (kind, Unit { rank: row, pose: Pose::Ready })
}

/// Ranks 1 and 3 side by side on each kind of tile.
fn built(side: u8, row: u8) -> (Kind, Unit) {
    let rows = [
        [Kind::Drill, Kind::Base],
        [Kind::Spires, Kind::Panels],
        [Kind::Tower { high: false }, Kind::Tower { high: true }],
    ];
    let rank = if side % 2 == 1 { 1 } else { 3 };
    (rows[usize::from(row - 1)][usize::from((side - 1) / 2)], Unit { rank, pose: Pose::Ready })
}

impl Squads {
    /// `on`: what a side has in a row, and its squad there.
    fn new(zoom: f64, [middle, apart]: Rows, on: fn(u8, u8) -> (Kind, Unit)) -> Self {
        const N: usize = 6;
        /// Degrees from one tile to the next, to the east, and how far south every other one lies.
        const APART: [f64; 2] = [9.7, 5.75];
        let tiles = sphere(N);
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        for (side, row) in (1..=4).flat_map(|side| (1..=3).map(move |row| (side, row))) {
            let east = (f64::from(side) - 2.5) * APART[0];
            let north = middle + (2. - f64::from(row)) * apart - f64::from(side % 2) * APART[1];
            let [east, north] = [EAST + east, north].map(f64::to_radians);
            let place: Point3 = [north.cos() * east.sin(), north.sin(), north.cos() * east.cos()];
            let (kind, unit) = on(side, row);
            stands[tile_at(&tiles, place, None).id] = Stand { kind, side, unit: Some(unit) };
        }
        let globe = Globe::of(N, stands.clone(), Looks::default());
        Self { globe, stands, zoom, east: EAST, time: 0. }
    }
}

impl Place for Squads {
    fn input(&mut self, _shared: &mut Shared, input: Input) {
        if let Input::Release { .. } = input {
            for unit in self.stands.iter_mut().filter_map(|stand| stand.unit.as_mut()) {
                unit.pose = if unit.pose == Pose::Done { Pose::Ready } else { Pose::Done };
            }
            self.globe.show(self.stands.clone(), Marks::default());
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        /// Pictures a second.
        const BEAT: f64 = 12.;
        let beat = |time: f64| (time * BEAT + 1e-6).floor();
        let before = beat(self.time);
        self.time += seconds;
        let fresh = shared.stale || !shared.still && beat(self.time) != before;
        if fresh {
            let point = Zones::new(&shared.screen).points.into();
            let (width, height) = (picture.width, picture.height);
            let frame = planet::Frame { width, height, above: 0., below: 0., point };
            let view = View { lon: self.east, lat: SOUTH[self.zoom as usize], zoom: self.zoom, roll: 0. };
            let time = (beat(self.time) / BEAT) as f32;
            *picture = self.globe.paint(view, frame, time, !shared.still, shared.still);
        }
        let next = (!shared.still).then(|| (beat(self.time) + 1.) / BEAT - self.time);
        Frame { fresh, next, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

/// A page for each set of colours: all grounds in it, whole and from near, with the four sides on them. A tap turns it.
struct Grounds {
    page: usize,
    globes: Vec<(Ground, Globe)>,
}

impl Grounds {
    const N: usize = 4;

    fn of(colours: Colours) -> Self {
        let tiles = sphere(Self::N);
        let wild = |up: Point3| match (noise3(up.map(|v| v * 2.1), 7), noise3(up.map(|v| v * 3.3), 12)) {
            (land, _) if land < 0.47 => Kind::Sea,
            (_, wood) if wood > 0.58 => Kind::Spires,
            _ => Kind::Empty,
        };
        let mut stands: Vec<Stand> =
            tiles.iter().map(|t| Stand { kind: wild(t.ground.up), side: 0, unit: None }).collect();
        // from the west: a side with what it has built, and a squad before it
        for (side, kind) in (1..).zip([Kind::Base, Kind::Drill, Kind::Panels, Kind::Tower { high: false }]) {
            for (row, kind) in [kind, Kind::Empty].into_iter().enumerate() {
                let east = EAST + (f64::from(side) - 2.5) * 16.;
                let north = -6. - 17. * row as f64 - f64::from(side % 2) * 8.;
                let [x, y] = [east, north].map(f64::to_radians);
                let at = tile_at(&tiles, [y.cos() * x.sin(), y.sin(), y.cos() * x.cos()], None).id;
                let unit = (row == 1).then_some(Unit { rank: 1 + side % 3, pose: Pose::Ready });
                stands[at] = Stand { kind, side, unit };
            }
        }
        let globe = |(_, ground)| {
            let own = |race: &Race| Home::of(&[(*race).into()]).ground == ground;
            let race = Race::ALL.iter().map(|(_, race)| *race).find(own).expect("each race has a home");
            (ground, Globe::at_home(Home { ground, colours }, Self::N, stands.clone(), [race; 4]))
        };
        Self { page: colours as usize, globes: Ground::ALL.into_iter().map(globe).collect() }
    }
}

impl Place for Grounds {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if let Input::Release { .. } = input {
            self.page = (self.page + 1) % Colours::ALL.len();
            shared.stale = true;
        }
    }

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, picture: &mut Picture) -> Frame {
        if shared.stale {
            let (_, colours) = Colours::ALL[self.page];
            let least = |columns: &usize| {
                (picture.width / columns).min(picture.height / (2 * self.globes.len()).div_ceil(*columns))
            };
            let columns = [2, 4, 6].into_iter().max_by_key(least).expect("three ways");
            let cell = [picture.width / columns, picture.height / (2 * self.globes.len()).div_ceil(columns)];
            let frame = planet::Frame { width: cell[0], height: cell[1], above: 0., below: 0., point: 1.5 };
            picture.clear(Tone::Night);
            picture.palette = colours.palette();
            for (row, (ground, globe)) in self.globes.iter_mut().enumerate() {
                let home = Home { ground: *ground, colours };
                for (near, zoom) in [0., 0.55].into_iter().enumerate() {
                    let view = View { lon: EAST, lat: SOUTH[near], zoom, roll: 0. };
                    let mut whole = globe.paint(view, frame, 0., false, true);
                    whole.palette = picture.palette;
                    if near == 0 {
                        let [ink, _] = whole.ink();
                        let name =
                            if home.is_refused() { format!("{}: no", home.name()) } else { home.name() };
                        text::line(&mut whole, &name, 3, 2, false, ink);
                    }
                    let at = 2 * row + near;
                    let to = [at % columns * cell[0], at / columns * cell[1]].map(|v| v as i32);
                    cut(picture, to, cell.map(|v| v as i32), &whole, [0, 0]);
                }
            }
        }
        Frame { fresh: shared.stale, ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

fn struck(picture: u8) -> Pose {
    Pose::Breaking { done: false, picture }
}

fn dark(picture: u8) -> Pose {
    Pose::Out { done: false, picture }
}

/// A rank and what happens to it, picture by picture.
type Strip = (u8, fn(u8) -> Pose);

/// Of each strip all pictures one after the other, the last one is what it leads to.
fn strips(picture: &mut Picture, all: &[Strip]) {
    const N: usize = 3;
    /// Pixels of a moment, and of the planet it is cut from.
    const CELL: [i32; 2] = [64, 68];
    const WHOLE: i32 = 236;
    let size = WHOLE as usize;
    let frame = planet::Frame { width: size, height: size, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom: 1., roll: 0. };
    let tiles = sphere(N);
    let [east, north] = [EAST, 14_f64].map(f64::to_radians);
    let at = tile_at(&tiles, [north.cos() * east.sin(), north.sin(), north.cos() * east.cos()], None).id;
    let row = (picture.width as i32 / CELL[0]).max(1);
    let mut top = 0;
    for &(rank, pose) in all {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        stands[at].side = 1;
        let mut globe = Globe::of(N, stands.clone(), Looks::default());
        let long = pictures(pose(0)) as u8;
        for i in 0..=long {
            let unit = Unit { rank, pose: pose(i) };
            if i < long {
                globe.play(stands.clone(), Marks::default(), vec![Move::Stand { at, unit }]);
            } else {
                let after = match unit.pose {
                    Pose::Rising(_) => Some(Pose::Ready),
                    Pose::Growing(_) => Some(Pose::Done),
                    _ => None,
                };
                stands[at].unit = after.map(|pose| Unit { rank, pose });
                globe.show(stands.clone(), Marks::default());
            }
            let whole = globe.paint(view, frame, f32::from(i) / 12., false, false);
            let [x, y] = globe.at(at, 0.).expect("it lies in the middle");
            let i = i32::from(i);
            let to = [i % row * CELL[0], top + i / row * CELL[1]];
            cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - CELL[1] * 2 / 3]);
        }
        top += (i32::from(long) / row + 1) * CELL[1] + 8;
    }
}

/// The five races beside each other, a row for each rank: all in the colour of one side, then in that of another. Seen
/// from the front, or from behind.
fn races(picture: &mut Picture, zoom: f64, looks: [(u8, bool); 2]) {
    const N: usize = 3;
    const CELL: [i32; 2] = [48, 60];
    const WHOLE: usize = 236;
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom, roll: 0. };
    let tiles = sphere(N);
    let [x, y] = [EAST, 14_f64].map(f64::to_radians);
    let at = tile_at(&tiles, [y.cos() * x.sin(), y.sin(), y.cos() * x.cos()], None).id;
    let up = |id: &usize| tiles[*id].ground.up[1];
    let north = tiles[at].beside.iter().copied().max_by(|a, b| up(a).total_cmp(&up(b))).unwrap_or(at);
    let beside = picture.width as i32 >= 10 * CELL[0];
    let each =
        (0..2).flat_map(|block| (0..5).flat_map(move |race| (0..3).map(move |row| (block, race, row))));
    for (block, race, row) in each {
        let (side, behind) = looks[block];
        let rank = row as u8 + 1;
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        stands[at] = Stand { side, unit: Some(Unit { rank, pose: Pose::Ready }), ..stands[at] };
        let mut globe = Globe::of(N, stands.clone(), [Race::ALL[race + 1].1; 4]);
        if behind {
            // one who has turned to the north and does not go
            stands[at].unit = None;
            let walk = Move::Walk { way: vec![at, north], rank, picture: 30, goes: Goes::Back(0.) };
            globe.play(stands, Marks::default(), vec![walk]);
        }
        let whole = globe.paint(view, frame, 0., false, true);
        let [x, y] = globe.at(at, 0.).expect("it lies in the middle");
        let column = if beside { [block * 5, 0] } else { [0, block * 3] };
        let to = [(column[0] + race) as i32 * CELL[0], (column[1] + row) as i32 * CELL[1]];
        cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - 36]);
    }
}

/// The towers of the six races, under them the high ones, and both again at the next of four moments of their loop.
fn towers_turn(picture: &mut Picture) {
    const N: usize = 4;
    const CELL: [i32; 2] = [40, 62];
    const WHOLE: usize = 110;
    /// Pictures from one moment to the next, five seconds: after a quarter of the loop some look the same.
    const APART: usize = 60;
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let tiles = sphere(N);
    let at = tiles.len() / 2;
    let turned = tiles[at].ground.up;
    let beside = if picture.width as i32 >= 12 * CELL[0] { 2 } else { 1 };
    for (race, high) in (0..6).flat_map(|race| [(race, false), (race, true)]) {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        stands[at] = Stand { kind: Kind::Tower { high }, side: 1, unit: None };
        let mut globe = Globe::of(N, stands, [Race::ALL[race].1; 4]);
        let [x, y, z] = turned;
        let view =
            View { lon: x.atan2(z).to_degrees(), lat: y.asin().to_degrees() - 20., zoom: 0.8, roll: 0. };
        // three pictures are the most a tower goes on by at once
        for beat in (0..4 * APART).step_by(3) {
            let whole = globe.paint(view, frame, beat as f32 / 12., false, false);
            if beat % APART == 0 {
                let [x, y] = globe.at(at, 0.).expect("it lies in the middle");
                let block = (beat / APART * 2 + usize::from(high)) as i32;
                let to = [(block % beside * 6 + race as i32) * CELL[0], block / beside * CELL[1]];
                cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - CELL[1] * 3 / 4]);
            }
        }
    }
}

/// The planet of the tether at four moments, a quarter of the way from wave to wave apart.
fn gusts(picture: &mut Picture) {
    let level = planets().iter().find(|planet| planet.id == 35).expect("a planet of the game");
    let stands: Vec<Stand> = (0..level.first.tiles.len()).map(|id| stand(&level.first, id)).collect();
    let cell = [picture.width as i32 / 2, picture.height as i32 / 2];
    let frame =
        planet::Frame { width: cell[0] as usize, height: cell[1] as usize, above: 0., below: 0., point: 1.5 };
    for k in 0..4 {
        let mut globe = Globe::at_home(Home::MOOR, level.first.n, stands.clone(), free::scenery(level).looks);
        let view = View { lon: 0., lat: 20., zoom: 0.7, roll: 0. };
        let whole = globe.paint(view, frame, k as f32 * 0.9, true, false);
        (picture.palette, picture.sky) = (whole.palette, whole.sky);
        cut(picture, [k % 2 * cell[0], k / 2 * cell[1]], cell, &whole, [0, 0]);
    }
}

/// A row for basalt, one for the sides, one for the five races.
fn palette(picture: &mut Picture) {
    let (width, height) = (picture.width as i32 / 4, picture.height as i32 / 4);
    for (i, tone) in (0..).zip(Tone::ALL) {
        let (x, y) = (i % 4 * width, height / 2 + i / 4 * height);
        picture.fill(x + 4, y, width - 8, height - 24, Tone::Night);
        picture.fill(x + 5, y + 1, width - 10, height - 26, tone);
        text::centred(picture, &format!("{tone:?}"), x + width / 2, y + height - 20, false, Tone::Night);
    }
}

/// One for each language, with the letters only it has.
const SENTENCES: [&str; 11] = [
    "Hold 60% of the land. Three turns.",
    "„Überall Eis“, sagt Änne, „und Öl für größere Häuser.“",
    "« Ça gêne Noël, le maître naïf : où est l’île brûlée ? » À l’œuvre…",
    "¿Quién guardó aquí el carbón? ¡Mañana habrá más!",
    "Às três, você verá: a nação não põe só um avô à prova.",
    "Perché la città è più giù? Così può andare lì.",
    "„Pchnąć w tę łódź jeża lub ośm skrzyń fig” – to żart.",
    "“Işık İzmir’de söndü,” dedi üşüyen çoban, ağır ağır.",
    "Kota ini jatuh dalam tiga giliran. Jaga wilayahmu!",
    CYRILLIC[2],
    CYRILLIC[3],
];

/// All letters of the small size, then a sentence in each language.
fn letters(picture: &mut Picture) {
    let mut y = rows(picture, Sheet::Letters, 1, 2) + 6;
    for text in SENTENCES {
        let room = picture.width as i32 - 8;
        y += text::words(picture, text, 4, y, room, Tone::Night) * text::line_height(false) + 3;
    }
}

/// All letters of the big size, then a word or two from each language.
fn letters_big(picture: &mut Picture) {
    const WORDS: &str = "Größe naïf maître ¿año? nação città łódź Żółć İzmir ağır kota";
    let y = rows(picture, Sheet::LettersBig, 2, 2) + 10;
    let words = text::split(WORDS, picture.width as i32 - 8, true);
    text::first(picture, &words, usize::MAX, [4, y, 30], true, Tone::Night);
}

/// The signs of several tones in both sizes, then in every look.
fn signs_tones(picture: &mut Picture) {
    let mut y = 8;
    for (sheet, gap) in [(Sheet::Signs, 4), (Sheet::SignsBig, 6)] {
        y = rows(picture, sheet, gap, y) + 8;
    }
    looks(picture, y);
}

/// Straight and round letters, each letter between two of them, and pairs that leave a hole.
const LINES: [&str; 4] = [
    "HHOHOO nnonoo",
    "naobncodneofn ngohniojnkoln nmopnqorn nsotnuovn nwoxnyozn",
    "HAOBHCODHEOFH HGOIHJOKHLOMH HNOPHQORH HSOTHUOVH HWOXHYOZH",
    "r. ra Ta f. LT AV P. L’ moja naïf mía",
];

const CYRILLIC_LINES: [&str; 4] = [
    "ННОНОО нноноо",
    "наобнвогнґодн неоєнёожнзоин ніоїнйокнломн нпорнсотнуофн нхоцнчошнщоън ныоьнэоюняо",
    "НАОБНВОГНҐОДН НЕОЄНЁОЖНЗОИН НІОЇНЙОКНЛОМН НПОРНСОТНУОФН НХОЦНЧОШНЩОЪН НЫОЬНЭОЮНЯО",
    "г. т. Гора Ґанок Тот Рада глаз будьте мої Мој Ғалам",
];

/// The alphabets of Ukrainian and Russian, and a paragraph in each.
const CYRILLIC: [&str; 4] = [
    "АБВГҐДЕЄЁЖЗИІЇЙКЛ МНОПРСТУФХЦЧШЩ ЪЫЬЭЮЯ",
    "абвгґдеєёжзиіїйкл мнопрстуфхцчшщ ъыьэюя",
    "Її база горить. Ґанок замело, щит піднято. Об’єднай загони — і «Юхим» забере цю фортецю.",
    "Эй, офицер! Подъём: щит снят, база чужая. Жди ещё три хода, и юг твой.",
];

/// What eight more languages need, and the names of these languages in themselves.
const MORE_CYRILLIC: [&str; 4] = [
    "ЂЈЉЊЋЎЏҒҖҚҢҮҰ ҲҶҺӘӢӨӮ",
    "ђјљњћўџғҗқңүұ ҳҷһәӣөӯ",
    "Беларуская мова. Български. Српски, Босански.",
    "Қазақша. Тоҷикӣ. Түркменче. Ўзбекча.",
];

/// These texts, small and then big.
fn lines(picture: &mut Picture, texts: &[&str]) {
    let mut y = 8;
    for big in [false, true] {
        for text in texts {
            let (step, rows) = (text::line_height(big), text::split(text, picture.width as i32 - 8, big));
            text::first(picture, &rows, usize::MAX, [4, y, step], big, Tone::Night);
            y += rows.len() as i32 * step;
        }
        y += 8;
    }
}

/// All sprites of a sheet but the flat ones side by side, in as many rows as the picture asks for. Gives the next free row.
fn rows(picture: &mut Picture, sheet: Sheet, gap: i32, mut y: i32) -> i32 {
    let tallest = sheet.sprites().iter().map(|sprite| sprite.height).max().unwrap_or(0);
    let mut x = 4;
    for sprite in sheet.sprites().iter().filter(|sprite| !FLAT.contains(&sprite.name)) {
        if x + sprite.width > picture.width as i32 - 4 {
            (x, y) = (4, y + tallest + 2);
        }
        sprite.draw(picture, x, y, Paint::default());
        x += sprite.width + gap;
    }
    y + tallest
}

/// Two signs in every look, each on the ground it is made for, then in the colours of the four sides.
fn looks(picture: &mut Picture, y: i32) {
    let mut x = 4;
    let mut put = |name, ground, paint| {
        let Some(sign) = Sheet::Signs.sprite(name) else { return };
        picture.fill(x, y, sign.width + 4, 16, ground);
        sign.draw(picture, x + 2, y + (16 - sign.height) / 2, paint);
        x += sign.width + if name == "ore" { 5 } else { 10 };
    };
    for (look, ground) in [(Look::Plain, Tone::Snow), (Look::Out, Tone::Snow), (Look::Off, Tone::Glacier)] {
        for name in ["ore", "rank-2"] {
            put(name, ground, Paint { look, ..Paint::default() });
        }
    }
    for side in 0..4 {
        put("lamp", Tone::Snow, Paint { side, ..Paint::default() });
    }
}

/// A character in its eight moods, in the order of [`Mood::ALL`], as many at once as fit. It speaks, pauses and begins again.
struct Moods {
    who: Who,
    figures: [Character; 8],
    seconds: f64,
}

impl Moods {
    fn of(who: Who) -> Box<dyn Place> {
        Box::new(Moods { who, figures: Mood::ALL.map(|_| Character::new(who)), seconds: 0.0 })
    }
}

impl Place for Moods {
    fn input(&mut self, _shared: &mut Shared, _input: Input) {}

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        const TEXT: &str = "Take land from him, now. Then guard it.";
        // All eight moods before a quiet game stands still.
        const LASTS: f64 = 3.7;
        if self.seconds == 0.0 {
            shared.output.will_speak(self.who);
        }
        let before = self.seconds;
        self.seconds += seconds;
        if shared.still && !shared.stale {
            return Frame::default();
        }
        // All move, one is heard: the moods in their order.
        let heard = Mood::ALL[(self.seconds / LASTS) as usize % 8];
        let said = |seconds: f64| Speech::of(TEXT, heard, seconds % LASTS);
        let now = said(self.seconds);
        if !shared.still {
            shared.output.speak(self.who, heard, TEXT, said(before).letters, now.letters);
        }
        let next = now.next.map_or(1.0 / 12.0, |letter| letter.min(1.0 / 12.0));
        picture.clear(Tone::Glacier);
        let (width, height) = (picture.width as i32, picture.height as i32);
        // As many side by side as there is room for, among them the one that is heard.
        let columns = (width / character::WIDTH).clamp(1, 4);
        let rows = (height / character::HEIGHT).clamp(1, 8 / columns);
        let (wide, high, most) = (width / columns, height / rows, (columns * rows) as usize);
        let from = heard as usize / most * most;
        let shown = self.figures.iter_mut().zip(Mood::ALL).skip(from).take(most);
        for (i, (figure, mood)) in (0..).zip(shown) {
            let speech = Speech::of(TEXT, mood, self.seconds % LASTS);
            let (x, y) = (i % columns * wide, i / columns * high);
            let left = x + (wide - character::WIDTH) / 2;
            let now = Now { seconds: self.seconds, mood, speech, still: shared.still };
            figure.draw(picture, [left, y + high - character::HEIGHT], false, Tone::Glacier, &now);
        }
        Frame { fresh: true, next: (!shared.still).then_some(next), ..Frame::default() }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Control> {
        Vec::new()
    }
}

/// A small picture in the picture.
fn cell(picture: &mut Picture, [left, top, width, height]: column::Place, draw: impl FnOnce(&mut Picture)) {
    let mut cell = Picture::new(width as usize, height as usize, Tone::Glacier);
    draw(&mut cell);
    for y in 0..height {
        for x in 0..width {
            if let Some(tone) = cell.at(x, y) {
                picture.set(left + x, top + y, tone);
            }
        }
    }
}

/// Small pictures side by side, in as many rows as the picture asks for.
struct Cells<'a> {
    picture: &'a mut Picture,
    x: i32,
    y: i32,
    tallest: i32,
}

impl Cells<'_> {
    fn put(&mut self, width: i32, height: i32, draw: impl FnOnce(&mut Picture)) {
        if self.x + width > self.picture.width as i32 {
            (self.x, self.y, self.tallest) = (0, self.y + self.tallest, 0);
        }
        cell(self.picture, [self.x, self.y, width, height], draw);
        self.x += width;
        self.tallest = self.tallest.max(height);
    }
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("a scene names what is there")
}

/// Store and goals in every state. The size of the letters is that of a phone where the picture is upright.
fn stores(picture: &mut Picture) {
    let big = picture.height > picture.width;
    let mut cells = Cells { picture, x: 0, y: 0, tallest: 0 };
    let sign = |name| sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, name);
    let ore = Stock { sign: sign("ore"), broken: None, now: 3, next: 4 };
    let energy = Stock { sign: sign("energy"), broken: Some(sign("energy-out")), now: 7, next: 2 };
    cells.put(152, 60, |cell| {
        store(cell, 4, 6, big, &[ore, energy]);
        store(cell, 4, 34, big, &[ore, Stock { now: 1, next: -2, ..energy }]);
    });
    // The land of four sides, of two of whom one has enough, and an income.
    let four = [(0.22, Some(0)), (0.44, None), (0.61, Some(1)), (0.74, Some(2)), (1.0, Some(3))];
    let two = [(0.3, Some(0)), (0.34, None), (1.0, Some(3))];
    let bars: [(&[_], &[_], _); 3] = [
        (&four, &[(0.6, None)], Tone::Night),
        (&two, &[(0.6, None), (0.4, Some(3))], Tone::Shade),
        (&[(0.6, Some(0))], &[(1.0, None)], Tone::Night),
    ];
    for (parts, goals, border) in bars {
        let bar = Bar { circle: [110.0, 125.0, 108.0], parts, goals, cut: parts.len() > 4, steps: 0, border };
        cells.put(220, 90, |cell| bar.draw(cell, |_, _| true));
    }
}

/// The signs in one tone, in both sizes and in the tone of the word beside them: on snow and on shade.
fn flat_signs(picture: &mut Picture) {
    let (width, half) = (picture.width as i32, picture.height as i32 / 2);
    for (top, ground, ink) in [(0, Tone::Snow, Tone::Night), (half, Tone::Shade, Tone::Snow)] {
        picture.fill(0, top, width, half + 1, ground);
        let mut y = top + 8;
        for (sheet, side) in [(Sheet::Signs, 10), (Sheet::SignsBig, 20)] {
            let mut x = 8;
            for name in FLAT {
                if x + side > width - 8 {
                    (x, y) = (8, y + side + 6);
                }
                let sign = sprite(sheet, name);
                let paint = Paint { ink: Some(ink), ..Paint::default() };
                sign.draw(picture, x + (side - sign.width) / 2, y + (side - sign.height) / 2, paint);
                x += side + 7;
            }
            y += side + 10;
        }
    }
}

/// The signs of keys and words, shown in [`flat_signs`].
const FLAT: [&str; 30] = [
    "key-rank-1",
    "key-rank-2",
    "key-rank-3",
    "base",
    "tower",
    "high-tower",
    "panels",
    "drill",
    "crossing",
    "twice",
    "harvest",
    "deep",
    "free",
    "end",
    "undo",
    "win",
    "play",
    "again",
    "visit",
    "map",
    "galaxies",
    "galaxy",
    "back",
    "next",
    "sound",
    "sound-off",
    "music",
    "music-off",
    "pause",
    "coin-flat",
];

/// Keys in every state and arrangement, on the sky of a planet and on space.
fn keys(picture: &mut Picture) {
    let (width, height) = (picture.width as i32, picture.height as i32);
    let upright = height > width;
    let half = if upright { [width, height / 2] } else { [width / 2, height] };
    let dark = [width - half[0], height - half[1], half[0], half[1]];
    picture.fill(dark[0], dark[1], dark[2] + 1, dark[3] + 1, Tone::Night);
    for ([left, top], dark) in [([0, 0], false), ([dark[0], dark[1]], true)] {
        let left = left + (half[0] - 228) / 2;
        let top = top + (half[1] - 242) / 2;
        picture.sky = if dark { Tone::Night } else { Tone::Glacier };
        let base = Key::default();
        let [next, ready, dear] = [key::State::Next, key::State::Ready, key::State::Dear];
        let mut row = |y: i32, high: i32, keys: &[Key]| {
            let step = 228 / keys.len() as i32;
            for (i, key) in (0..).zip(keys) {
                // A third, a half and most of the way over.
                let ms = if key.sign == "base" { [50.0, 80.0, 110.0][i as usize % 3] } else { f64::INFINITY };
                key.appear(picture, [left + i * step, top + y, step - 2, high], ms);
            }
        };
        let star = Key { form: Form::Star, ..base };
        row(
            0,
            62,
            &[
                Key { word: "Turn", ..star },
                Key { word: "Back", done: 1.0, ..star },
                Key { word: "Play", state: next, ..star },
            ],
        );
        row(
            64,
            60,
            &[
                Key { sign: "before", word: "Before", ..base },
                Key { sign: "undo", word: "Undo", touch: Touch::Over, ..base },
                Key { sign: "play", word: "Next", touch: Touch::Pressed, ..base },
                Key { sign: "sound-off", word: "Sound", state: dear, ..base },
            ],
        );
        let thing = |sign, state| Key { sign, form: Form::Thing, state, ..base };
        row(
            126,
            50,
            &[
                thing("key-rank-3", ready),
                Key { form: Form::Holds(12), ..thing("skills", ready) },
                thing("panels", next),
                thing("base", ready),
                thing("base", ready),
            ],
        );
        let buy = |sign, word, price, state| Key { sign, word, form: Form::Price(price), state, ..base };
        row(
            178,
            64,
            &[
                buy("high-tower", "High tower", 5, ready),
                Key { form: Form::Energy(3), ..buy("twice", "Move again", 3, ready) },
                buy("panels", "Panels", 2, next),
                buy("drill", "Drill", 14, dear),
            ],
        );
    }
}

/// Rows of moments: a key shakes, a sign hops and flickers.
fn moments(picture: &mut Picture) {
    let mut cells = Cells { picture, x: 0, y: 0, tallest: 0 };
    cells.put(240, 50, |cell| {
        for (i, ms) in [0.0, 40.0, 160.0, 240.0].into_iter().enumerate() {
            let place = [4 + 58 * i as i32 + motion::shake(ms), 2, 52, 46];
            Key { sign: "visit", word: "Second visit", state: key::State::Dear, ..Key::default() }
                .draw(cell, place);
        }
    });
    cells.put(240, 20, |cell| {
        for k in 0..12 {
            let x = 4 + 19 * k as i32;
            let lift = motion::hop(k, 0);
            sprite(Sheet::Signs, "lamp").draw(cell, x, 6 - lift, Paint::default());
            if motion::flicker(k) {
                sprite(Sheet::Signs, "turn").draw(cell, x + 1, 15, Paint::default());
            }
        }
    });
}

/// Puts a part of a picture into another one, with a free line after it.
fn cut(picture: &mut Picture, to: [i32; 2], [wide, high]: [i32; 2], whole: &Picture, from: [i32; 2]) {
    for (dx, dy) in (0..high - 1).flat_map(|dy| (0..wide - 1).map(move |dx| (dx, dy))) {
        if let Some(tone) = whole.at(from[0] + dx, from[1] + dy) {
            picture.set(to[0] + dx, to[1] + dy, tone);
        }
    }
}

/// The three ranks of the fortress, a row each, a third of a second from one picture to the next.
fn wind(picture: &mut Picture) {
    const N: usize = 3;
    const CELL: [i32; 2] = [64, 68];
    const WHOLE: usize = 236;
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom: 1., roll: 0. };
    let tiles = sphere(N);
    let [x, y] = [EAST, 14_f64].map(f64::to_radians);
    let at = tile_at(&tiles, [y.cos() * x.sin(), y.sin(), y.cos() * x.cos()], None).id;
    for rank in 1..=3 {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        stands[at] = Stand { side: 1, unit: Some(Unit { rank, pose: Pose::Ready }), ..stands[at] };
        let mut globe = Globe::of(N, stands, [Race::Fortress; 4]);
        for i in 0..picture.width as i32 / CELL[0] {
            let whole = globe.paint(view, frame, i as f32 / 3., false, false);
            let [x, y] = globe.at(at, 0.).expect("it lies in the middle");
            let to = [i * CELL[0], (i32::from(rank) - 1) * CELL[1]];
            cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - CELL[1] * 2 / 3]);
        }
    }
}

/// The same way for each of the five races.
fn five(way: Way) -> [(Race, Way); 5] {
    std::array::from_fn(|k| (Race::ALL[k + 1].1, way))
}

/// A way beside a tile or over it: its rank, its tiles as numbers of the neighbours of the one in the middle, 6 for that
/// one itself, what is built there, and the rank of the rival's unit there.
type Way = (u8, &'static [usize], Kind, Option<u8>);
const RUNS: [Way; 3] =
    [(2, &[1, 6], Kind::Empty, None), (3, &[4, 6, 2], Kind::Empty, None), (1, &[1, 4], Kind::Sea, None)];
const STRIKES: [Way; 3] =
    [(2, &[1, 6], Kind::Empty, Some(1)), (3, &[4, 6], Kind::Base, None), (1, &[1, 6], Kind::Empty, Some(1))];

/// The last eight pictures of each way, one after the other. The very last one is later, when the squad has come to rest.
/// `first`: the first of the pictures if one row has to do; without it as many rows as it takes.
fn ways(picture: &mut Picture, all: &[(Race, Way)], first: Option<u32>) {
    const N: usize = 4;
    const SHOWN: u32 = 8;
    /// Pixels of a moment, and of the planet it is cut from.
    const CELL: [i32; 2] = [60, 80];
    const WHOLE: usize = 440;
    // all five have room
    let high = if first.is_some() { CELL[1].min(picture.height as i32 / all.len() as i32) } else { CELL[1] };
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom: 1., roll: 0. };
    let tiles = sphere(N);
    let [east, north] = [EAST, 10_f64].map(f64::to_radians);
    let middle = tile_at(&tiles, [north.cos() * east.sin(), north.sin(), north.cos() * east.cos()], None).id;
    let row = (picture.width as i32 / CELL[0]).max(1);
    let mut top = 0;
    for (race, (rank, way, kind, rival)) in all {
        let way: Vec<usize> =
            way.iter().map(|i| tiles[middle].beside.get(*i).copied().unwrap_or(middle)).collect();
        let strikes = rival.is_some() || *kind == Kind::Base;
        let times = Times::of(way.len(), strikes);
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        way.iter().for_each(|at| stands[*at].side = 1);
        stands[middle] = Stand { kind: *kind, side: if strikes { 2 } else { 1 }, unit: None };
        let mut globe = Globe::of(N, stands.clone(), [*race; 4]);
        let goes = if strikes { Goes::Strikes } else { Goes::Through };
        let fallen = |i: u32| i.checked_sub(times.lands());
        let long = times.all() + if strikes { 1 } else { 2 };
        for i in 0..long {
            let mut moves = Vec::new();
            if i < times.all() {
                moves.push(Move::Walk { way: way.clone(), rank: *rank, picture: i as u8, goes });
                stands[middle].unit =
                    rival.filter(|_| fallen(i).is_none()).map(|rank| Unit { rank, pose: Pose::Ready });
                match fallen(i) {
                    Some(i) if let Some(rank) = *rival => {
                        moves.push(Move::Stand { at: middle, unit: Unit { rank, pose: struck(i as u8) } });
                    }
                    Some(i) if *kind == Kind::Base && i < 4 => {
                        moves.push(Move::Fall { at: middle, share: f64::from(i + 1) / 5. });
                    }
                    Some(_) if *kind == Kind::Base => stands[middle].kind = Kind::Empty,
                    _ => {}
                }
                globe.play(stands.clone(), Marks::default(), moves);
            } else if i == times.all() {
                let to = &mut stands[way[way.len() - 1]];
                (to.side, to.unit) = (1, Some(Unit { rank: *rank, pose: Pose::Done }));
                globe.show(stands.clone(), Marks::default());
                globe.paint(view, frame, i as f32 / 12., false, false);
            }
            // it takes a while to kneel
            let rests = if i + 1 == long { 12 } else { 0 };
            let whole = globe.paint(view, frame, (i + rests) as f32 / 12., false, false);
            let from = match first {
                Some(_) if row as u32 >= long => 0,
                Some(first) => first,
                None => long - SHOWN,
            };
            let Some(i) = i.checked_sub(from).filter(|i| first.is_none() || *i < row as u32) else {
                continue;
            };
            let gone = goes.share(way.len(), (i + from).min(times.all() - 1) as u8) * (way.len() - 1) as f64;
            let step = (gone as usize).min(way.len() - 2);
            // room for the one who is struck
            let gone = gone - step as f64 + if strikes { 0.2 } else { 0. };
            let ends = [way[step], way[step + 1]].map(|at| globe.at(at, 6.).expect("it is seen"));
            let [x, y] = [0, 1].map(|k| ends[0][k] + (f64::from(ends[1][k] - ends[0][k]) * gone) as i32);
            let i = i as i32;
            let to = [i % row * CELL[0], top + i / row * high];
            cut(picture, to, [CELL[0], high], &whole, [x - CELL[0] / 2, y - high / 2]);
        }
        top += if first.is_some() { high } else { ((SHOWN - 1) as i32 / row + 1) * CELL[1] + 6 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_draws_on_every_screen() {
        for name in scenes() {
            for (width, height, density) in
                [(1170, 2532, 3.0), (1640, 2360, 2.0), (1440, 900, 1.0), (640, 360, 1.0)]
            {
                let mut game = crate::Game::scene(name).unwrap();
                game.input(crate::Input::Screen(crate::Screen { width, height, density, covered: [0.0; 4] }));
                assert!(game.frame(0.0).fresh, "{name} at {width} x {height}");
            }
        }
    }
}
