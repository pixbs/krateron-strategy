//! Every screen in every state has a name, so it can be looked at without playing up to it:
//! `cargo x look <name>`, and `?scene=<name>` on every preview. Each module lists its own; the
//! names are those of the pictures in `docs/interface`.

use kit::bar::Bar;
use kit::character::{self, Character, Mood, Now, Speech, Who};
use kit::column::{self, State, Top};
use kit::key::{self, Form, Key, Touch};
use kit::plate::Told;
use kit::sprite::{Look, Paint, Sheet, Sprite};
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion, plate, text};
use planet::build::acts::pictures;
use planet::build::marks::Marks;
use planet::build::moving::Move;
use planet::build::run::{Goes, Times};
use planet::build::sphere::{Point3, sphere, tile_at};
use planet::build::world::{Kind, Pose, Race, Races, Stand, Unit};
use planet::{Globe, View};

use crate::place::{Frame, Laid, Main, Place, Row, Shared, Still, places};
use crate::play::hud::Zones;
use crate::{Control, Input, ball, controls, free, guide, map, play, score, shown, title};

/// A name, and what stands there.
pub(crate) type Scene = (&'static str, fn() -> Box<dyn Place>);

const PARTS: &[Scene] = &[
    ("palette", || Box::new(Still(palette))),
    ("letters", || Box::new(Still(letters))),
    ("parts", || Box::new(Still(parts))),
    ("signs", || Box::new(Still(flat_signs))),
    ("keys", || Box::new(Still(keys))),
    ("places", || Box::new(Laid(units))),
    ("places-buy", || Box::new(Laid(buys))),
    ("places-space", || Box::new(Laid(space))),
    ("store", || Box::new(Still(stores))),
    ("motion", || Box::new(Still(moments))),
    ("squads", || Box::new(Squads::new(1., OPEN, open_land))),
    ("squads-far", || Box::new(Squads::new(0., OPEN, open_land))),
    ("squads-races", || Box::new(Still(|picture| races(picture, 1., [(1, false), (2, true)])))),
    ("squads-races-far", || Box::new(Still(|picture| races(picture, 0., [(3, false), (4, false)])))),
    ("squads-rim", || Box::new(Squads { east: EAST - 57., ..Squads::new(0., OPEN, rim) })),
    ("squads-run", || Box::new(Still(|picture| ways(picture, &RUNS)))),
    ("squads-strike", || Box::new(Still(|picture| ways(picture, &STRIKES)))),
    ("squads-tiles", || Box::new(Squads::new(1., BUILT, built))),
    ("squads-bought", || Box::new(Still(|picture| strips(picture, &[(1, Pose::Rising)])))),
    ("squads-rank", || Box::new(Still(|picture| strips(picture, &[(2, Pose::Growing), (3, Pose::Growing)])))),
    ("squads-lost", || Box::new(Still(|picture| strips(picture, &[(3, struck), (3, dark)])))),
    ("character-ring", || Moods::of(Who::Ring)),
    ("character-pilot", || Moods::of(Who::Pilot)),
    ("character-hood", || Moods::of(Who::Hood)),
    ("character-siren", || Moods::of(Who::Siren)),
    ("character-knight", || Moods::of(Who::Knight)),
    ("character-lid", || Moods::of(Who::Lid)),
    ("character-hat", || Moods::of(Who::Hat)),
    ("character-cap", || Moods::of(Who::Cap)),
    ("character-ticket", || Moods::of(Who::Ticket)),
    ("character-harp", || Moods::of(Who::Harp)),
];

fn all() -> impl Iterator<Item = &'static Scene> {
    let modules = [
        PARTS,
        title::SCENES,
        map::SCENES,
        free::SCENES,
        guide::SCENES,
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
        play::lost::SCENES,
        play::pause::SCENES,
        play::ending::SCENES,
        play::teach::SCENES,
        play::lesson::SCENES,
        play::line::SCENES,
        play::talk::SCENES,
        controls::SCENES,
    ];
    modules.into_iter().flatten()
}

/// The names of all scenes.
pub fn scenes() -> Vec<&'static str> {
    all().map(|(name, _)| *name).collect()
}

pub(crate) fn open(name: &str) -> Option<Box<dyn Place>> {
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
        let globe = Globe::of(N, stands.clone(), Races::default());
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
            let view = View { lon: self.east, lat: SOUTH[self.zoom as usize], zoom: self.zoom };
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
    let view = View { lon: EAST, lat: SOUTH[0], zoom: 1. };
    let tiles = sphere(N);
    let [east, north] = [EAST, 14_f64].map(f64::to_radians);
    let at = tile_at(&tiles, [north.cos() * east.sin(), north.sin(), north.cos() * east.cos()], None).id;
    let row = (picture.width as i32 / CELL[0]).max(1);
    let mut top = 0;
    for &(rank, pose) in all {
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        stands[at].side = 1;
        let mut globe = Globe::of(N, stands.clone(), Races::default());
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
    const CELL: [i32; 2] = [52, 60];
    const WHOLE: usize = 236;
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom };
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
        cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - CELL[1] * 3 / 5]);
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

fn letters(picture: &mut Picture) {
    let middle = picture.width as i32 / 2;
    text::centred(picture, "Huasca", middle, 8, true, Tone::Night);
    let mut y = 34;
    let (first, second) = text::broken("Hold 60% of the land. Three turns.", 150, false);
    for line in [Some(first), second].into_iter().flatten() {
        text::centred(picture, line, middle, y, false, Tone::Night);
        y += text::line_height(false);
    }
    for (sheet, gap) in [(Sheet::Letters, 1), (Sheet::LettersBig, 2), (Sheet::Signs, 4), (Sheet::SignsBig, 6)]
    {
        y = rows(picture, sheet, gap, y) + 8;
    }
    looks(picture, y);
}

/// All sprites of a sheet but those of [`parts`] side by side, in as many rows as the picture asks for. Gives the next free row.
fn rows(picture: &mut Picture, sheet: Sheet, gap: i32, mut y: i32) -> i32 {
    let tallest = sheet.sprites().iter().map(|sprite| sprite.height).max().unwrap_or(0);
    let mut x = 4;
    for sprite in
        sheet.sprites().iter().filter(|sprite| !NEW.contains(&sprite.name) && !FLAT.contains(&sprite.name))
    {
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
    for (look, ground) in [
        (Look::Plain, Tone::Snow),
        (Look::Dark, Tone::Night),
        (Look::Out, Tone::Snow),
        (Look::Off, Tone::Glacier),
    ] {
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
        picture.tones.fill(Tone::Glacier);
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
        let bar = Bar { circle: [110.0, 125.0, 108.0], parts, goals, cut: parts.len() > 4, border };
        cells.put(220, 90, |cell| bar.draw(cell, |_, _| true));
    }
}

/// Plates, words, the tops of the skills and the new signs, where they can as in the pictures `win` and `skills`.
fn parts(picture: &mut Picture) {
    let upright = picture.height > picture.width;
    let figure = |name| Top::new(sprite(Sheet::Figures, name));
    let unit = Top::new(sprite(Sheet::Units, "unit-2"));
    let sign = Some(sprite(Sheet::SignsBig, "guide"));
    let missing = Top { state: State::Dark, sign, ..Top::new(sprite(Sheet::Tiles, "plain")) };
    let skills = [
        ("Rank 2", unit, Tone::Night, Tone::Snow, Tone::Night),
        ("Crossing", Top { ring: true, ..figure("skill-crossing") }, Tone::Snow, Tone::Night, Tone::Night),
        (
            "Harvest",
            Top { state: State::Dark, ..figure("skill-harvest") },
            Tone::Glacier,
            Tone::Shade,
            Tone::Shade,
        ),
        ("Rank 3", missing, Tone::Glacier, Tone::Shade, Tone::Shade),
    ];
    for (i, (name, top, ground, ink, line)) in skills.into_iter().enumerate() {
        let (middle, front) = (33 + 62 * i as i32, 52);
        top.draw(picture, middle - 26, front);
        let wide = text::width(name, false) + 8;
        plate::framed(picture, [middle - wide / 2, front + 6, wide, 15], ground, line);
        text::centred(picture, name, middle, front + 9, false, ink);
    }

    let tops = ["tower", "high-tower", "skill-again", "skill-deep"];
    for (i, name) in tops.into_iter().enumerate() {
        figure(name).draw(picture, 52 * i as i32, 140);
    }

    let [x, y] = if upright { [4, 150] } else { [252, 4] };
    plate::plate(picture, [x, y, 224, 62]);
    let tower = sprite(Sheet::Figures, "tower");
    tower.draw(picture, x + 5, y + 58 - tower.height, Paint::default());
    text::line(picture, "Tower", x + 66, y + 7, true, Tone::Night);
    text::words(picture, "Stops rank 1 and 2, on|its tile and beside it.", x + 66, y + 32, 158, Tone::Night);

    let [left, mut y] = if upright { [4, 316] } else { [322, 126] };
    for (sheet, names, gap) in
        [(Sheet::Signs, &NEW[..], 5), (Sheet::SignsBig, &NEW[..4], 5), (Sheet::SignsBig, &NEW[4..], 5)]
    {
        let (mut x, tallest) = (left, if sheet == Sheet::Signs { 12 } else { 24 });
        for name in names {
            let sign = sprite(sheet, name);
            sign.draw(picture, x, y + tallest - sign.height, Paint::default());
            x += sign.width + gap;
        }
        y += tallest + 4;
    }
}

/// The signs that came with the end and the skills, shown in [`parts`].
const NEW: [&str; 8] = ["coin", "coin-none", "tower", "high-tower", "hard", "back", "guide", "link"];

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
    "hard",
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
        let base = Key { dark, ..Key::default() };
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

const END: Key = Key {
    sign: "",
    word: "End turn",
    form: Form::Star,
    state: key::State::Ready,
    touch: Touch::None,
    side: None,
    dark: false,
    done: 0.0,
    ms: 0.0,
    freed: None,
};

/// Nothing is chosen in a match: four that call, and the skills.
fn units(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Glacier);
    let words = "Win now, or play on until the whole planet is yours.";
    let told = Told { name: "You can win", words, ..Told::default() };
    let all = places(zones, Main::Match(1), Row::Things(5), &told);
    END.draw(picture, all.main[0]);
    let thing = |sign| Key { sign, form: Form::Thing, ..Key::default() };
    let things =
        [thing("key-rank-3"), thing("key-rank-2"), thing("key-rank-1"), thing("base"), thing("skills")];
    for (key, place) in things.iter().zip(all.row) {
        key.draw(picture, place);
    }
    told.draw(picture, all.plate);
}

/// What an own tile can buy. One is too dear and has just been tapped.
fn buys(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Glacier);
    let words = "Turns 3 energy into 2 ore a turn.";
    let told = Told { name: "Drill", words, changes: &[(2, "ore"), (-3, "energy")] };
    let all = places(zones, Main::Match(2), Row::Buys(3), &told);
    Key { sign: "undo", word: "Undo", ..Key::default() }.draw(picture, all.main[0]);
    END.draw(picture, all.main[1]);
    let buy = |sign, word, price| Key { sign, word, form: Form::Price(price), ..Key::default() };
    let things = [
        Key { state: key::State::Dear, ..buy("tower", "Tower", 14) },
        buy("panels", "Panels", 2),
        Key { touch: Touch::Over, ..buy("drill", "Drill", 3) },
    ];
    for (i, (key, [x, y, width, height])) in things.iter().zip(all.row).enumerate() {
        let aside = if i == 0 { motion::shake(0.0) } else { 0 };
        key.draw(picture, [x + aside, y, width, height]);
    }
    told.draw(picture, all.plate);
}

/// Three main keys outside a match.
fn space(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Night);
    let all = places(zones, Main::Outside(3), Row::None, &Told::default());
    let next = key::State::Next;
    let main = [
        Key { sign: "again", word: "Again", dark: true, ..Key::default() },
        Key { sign: "hard", word: "Hard", dark: true, ..Key::default() },
        Key { word: "Map", form: Form::Star, state: next, dark: true, ..Key::default() },
    ];
    for (key, place) in main.iter().zip(all.main) {
        key.draw(picture, place);
    }
}

/// Rows of moments: a key shakes, a sign hops and flickers.
fn moments(picture: &mut Picture) {
    let mut cells = Cells { picture, x: 0, y: 0, tallest: 0 };
    cells.put(240, 50, |cell| {
        for (i, ms) in [0.0, 40.0, 160.0, 240.0].into_iter().enumerate() {
            let place = [4 + 58 * i as i32 + motion::shake(ms), 2, 52, 46];
            Key { sign: "hard", word: "Hard", state: key::State::Dear, ..Key::default() }.draw(cell, place);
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

/// A way beside a tile or over it: its rank, its tiles as numbers of the neighbours of the one in the middle, 6 for that
/// one itself, what is built there, and the rank of the rival's unit there.
type Way = (u8, &'static [usize], Kind, Option<u8>);
const RUNS: [Way; 3] =
    [(2, &[1, 6], Kind::Empty, None), (3, &[4, 6, 2], Kind::Empty, None), (1, &[1, 4], Kind::Sea, None)];
const STRIKES: [Way; 3] =
    [(2, &[1, 6], Kind::Empty, Some(1)), (3, &[4, 6], Kind::Base, None), (1, &[1, 6], Kind::Empty, Some(1))];

/// The last eight pictures of each way, one after the other. The very last one is later, when the squad has come to rest.
fn ways(picture: &mut Picture, all: &[Way]) {
    const N: usize = 4;
    const SHOWN: u32 = 8;
    /// Pixels of a moment, and of the planet it is cut from.
    const CELL: [i32; 2] = [60, 80];
    const WHOLE: usize = 440;
    let frame = planet::Frame { width: WHOLE, height: WHOLE, above: 0., below: 0., point: 1.5 };
    let view = View { lon: EAST, lat: SOUTH[0], zoom: 1. };
    let tiles = sphere(N);
    let [east, north] = [EAST, 10_f64].map(f64::to_radians);
    let middle = tile_at(&tiles, [north.cos() * east.sin(), north.sin(), north.cos() * east.cos()], None).id;
    let row = (picture.width as i32 / CELL[0]).max(1);
    let mut top = 0;
    for (rank, way, kind, rival) in all {
        let way: Vec<usize> =
            way.iter().map(|i| tiles[middle].beside.get(*i).copied().unwrap_or(middle)).collect();
        let strikes = rival.is_some() || *kind == Kind::Base;
        let times = Times::of(way.len(), strikes);
        let mut stands = vec![Stand { kind: Kind::Empty, side: 0, unit: None }; tiles.len()];
        way.iter().for_each(|at| stands[*at].side = 1);
        stands[middle] = Stand { kind: *kind, side: if strikes { 2 } else { 1 }, unit: None };
        let mut globe = Globe::of(N, stands.clone(), Races::default());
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
            let Some(i) = (i + SHOWN).checked_sub(long) else { continue };
            let gone =
                goes.share(way.len(), (i + long - SHOWN).min(times.all() - 1) as u8) * (way.len() - 1) as f64;
            let from = (gone as usize).min(way.len() - 2);
            // room for the one who is struck
            let gone = gone - from as f64 + if strikes { 0.2 } else { 0. };
            let ends = [way[from], way[from + 1]].map(|at| globe.at(at, 6.).expect("it is seen"));
            let [x, y] = [0, 1].map(|k| ends[0][k] + (f64::from(ends[1][k] - ends[0][k]) * gone) as i32);
            let i = i as i32;
            let to = [i % row * CELL[0], top + i / row * CELL[1]];
            cut(picture, to, CELL, &whole, [x - CELL[0] / 2, y - CELL[1] / 2]);
        }
        top += ((SHOWN - 1) as i32 / row + 1) * CELL[1] + 6;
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
