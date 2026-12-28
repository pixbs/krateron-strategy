//! Every screen in every state has a name, so it can be looked at without playing up to it:
//! `cargo x look <name>`, and `?scene=<name>` on every preview. Each module lists its own; the
//! names are those of the pictures in `docs/interface`.

use kit::bar::{Land, income};
use kit::character::{self, Character, Mood, Now, Speech, Who};
use kit::column::{self, Column, Piece, Slim, State, Tag, signed};
use kit::key::{self, Form, Key, Touch};
use kit::sprite::{Look, Paint, Sheet, Sprite};
use kit::store::{Stock, store};
use kit::{Picture, Tone, motion, plate, text};
use planet::build::acts::pictures;
use planet::build::marks::Marks;
use planet::build::moving::Move;
use planet::build::run::{Goes, Times};
use planet::build::sphere::{Point3, sphere, tile_at};
use planet::build::world::{Kind, Pose, Races, Stand, Unit};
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
    ("columns", || Box::new(Still(columns))),
    ("motion", || Box::new(Still(moments))),
    ("squads", || Box::new(Squads::new(1., OPEN, open_land))),
    ("squads-far", || Box::new(Squads::new(0., OPEN, open_land))),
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

/// Squads on four tiles in a row and three rows, the first one behind, in the colours of all sides from the left. A match
/// still has striders. A tap lets those kneel who stand, and the others get up.
struct Squads {
    globe: Globe,
    stands: Vec<Stand>,
    zoom: f64,
    time: f64,
}

/// Degrees to the north of the middle row, and from one row to the next.
type Rows = [f64; 2];
const OPEN: Rows = [2.9, 11.5];
const BUILT: Rows = [-3., 14.];

/// The three ranks, every other one done.
fn open_land(side: u8, row: u8) -> (Kind, Unit) {
    let pose = if (side + row).is_multiple_of(2) { Pose::Done } else { Pose::Ready(0) };
    (Kind::Empty, Unit { rank: row, pose })
}

/// Ranks 1 and 3 side by side on each kind of tile.
fn built(side: u8, row: u8) -> (Kind, Unit) {
    let rows = [
        [Kind::Drill, Kind::Base],
        [Kind::Spires, Kind::Panels],
        [Kind::Tower { high: false }, Kind::Tower { high: true }],
    ];
    let rank = if side % 2 == 1 { 1 } else { 3 };
    (rows[usize::from(row - 1)][usize::from((side - 1) / 2)], Unit { rank, pose: Pose::Ready(0) })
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
        let globe = Globe::of(N, stands.clone(), Races::default()).with_squads();
        Self { globe, stands, zoom, time: 0. }
    }
}

impl Place for Squads {
    fn input(&mut self, _shared: &mut Shared, input: Input) {
        if let Input::Release { .. } = input {
            for unit in self.stands.iter_mut().filter_map(|stand| stand.unit.as_mut()) {
                unit.pose = if unit.pose == Pose::Done { Pose::Ready(0) } else { Pose::Done };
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
            let view = View { lon: EAST, lat: SOUTH[self.zoom as usize], zoom: self.zoom };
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
        let mut globe = Globe::of(N, stands.clone(), Races::default()).with_squads();
        let long = pictures(pose(0)) as u8;
        for i in 0..=long {
            let unit = Unit { rank, pose: pose(i) };
            if i < long {
                globe.play(stands.clone(), Marks::default(), vec![Move::Stand { at, unit }]);
            } else {
                let after = match unit.pose {
                    Pose::Rising(_) => Some(Pose::Ready(0)),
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
        (Look::OffOnNight, Tone::Night),
    ] {
        for name in ["ore", "rank-2"] {
            put(name, ground, Paint { look, ..Paint::default() });
        }
    }
    for side in 0..4 {
        put("lamp", Tone::Snow, Paint { side, ..Paint::default() });
    }
}

/// A character in its eight moods, in the order of [`Mood::ALL`]. It speaks, pauses and begins again.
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
        let columns = if width < 4 * character::WIDTH { 2 } else { 4 };
        let (wide, high) = (width / columns, height / (8 / columns));
        for (i, (figure, mood)) in (0..).zip(self.figures.iter_mut().zip(Mood::ALL)) {
            let speech = Speech::of(TEXT, mood, self.seconds % LASTS);
            let (x, y) = (i % columns * wide, i / columns * high);
            let left = x + (wide - character::WIDTH) / 2;
            let now = Now { seconds: self.seconds, mood, speech, still: shared.still };
            figure.draw(picture, left, y + high - character::HEIGHT, &now);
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

/// Columns, store and goals in every state. The size of the letters is that of a phone where the picture is upright.
fn columns(picture: &mut Picture) {
    let big = picture.height > picture.width;
    let (down, up) = (column::down(big, 0), column::up(big, 0));
    let small = |name| Piece::sign(sprite(Sheet::Signs, name));
    let sized = |name| Piece::sign(sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, name));
    let price = |number: &str, change: Vec<Piece>| {
        Some(Tag { price: vec![small("ore"), Piece::text(number)], change })
    };
    let energy = |number| vec![Piece::text(signed(number)), small("energy").after(2)];
    let mine = || {
        vec![
            Piece::text("+1"),
            small("ore-small").after(1),
            Piece::text("-1").after(4),
            small("energy").after(1),
        ]
    };
    let only = |price| Some(Tag { price, change: Vec::new() });
    let tile = |name| Column::new(sprite(Sheet::Tiles, name), big);
    let unit = |name| Column::new(sprite(Sheet::Units, name), big);
    let sign = |name| Column { sign: Some(sprite(Sheet::SignsBig, name)), ..tile("plain") };
    let burning = |side, tag| Column { ring: true, light: up + 10, side, tag, ..sign("end") };
    let turn = |number: &str| only(vec![small("ore"), Piece::text(number), small("spent")]);
    let columns = [
        (up, Column { tag: price("1", energy(-1)), ..unit("unit-1") }),
        (up, Column { tag: price("2", energy(3)), ..tile("panels") }),
        (down, Column { state: State::Dark, tag: price("-2", mine()), ..tile("drill") }),
        (up, Column { chosen: true, tag: price("3", mine()), ..tile("drill") }),
        (up, Column { tag: turn("2"), ..unit("unit-2") }),
        (up, sign("undo")),
        (down, Column { state: State::Dark, ..sign("undo") }),
        (up + column::PRESSED, sign("undo")),
        (up + column::OVER, sign("undo")),
        (up, Column { state: State::Lost, tag: only(vec![Piece::text("2")]), ..unit("unit-3") }),
        (down + 5, Column { tag: only(vec![Piece::text("2"), small("ready")]), ..sign("end") }),
        (down + 5, Column { tag: only(vec![sized("energy-out")]), ..sign("end") }),
        (up, burning(0, None)),
        (up + 10, burning(2, only(vec![Piece::text("Win")]))),
        (up, Column { tag: only(vec![Piece::small("Sound")]), ..sign("sound") }),
    ];
    let mut cells = Cells { picture, x: 0, y: 0, tallest: 0 };
    for (height, column) in columns {
        cells.put(column::WIDTH, up + 50, |cell| column.draw(cell, 0, height));
    }
    cells.put(108, 60, |cell| {
        let slim = Slim { width: 24, ..Slim::default() };
        for (i, slim) in [Slim { light: 60, ..slim }, slim, Slim { closed: true, ..slim }].iter().enumerate()
        {
            slim.draw(cell, 6 + 26 * i as i32, 40 + 6 * i as i32);
        }
    });
    let sign = |name| sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, name);
    let ore = Stock { sign: sign("ore"), broken: None, now: 3, next: 4 };
    let energy = Stock { sign: sign("energy"), broken: Some(sign("energy-out")), now: 7, next: 2 };
    cells.put(152, 60, |cell| {
        store(cell, 4, 6, big, &[ore, energy]);
        store(cell, 4, 34, big, &[ore, Stock { now: 1, next: -2, ..energy }]);
    });
    let land = Land {
        tiles: 54,
        sides: &[(0, 12), (1, 9), (2, 7), (3, 14)],
        goal: None,
        hunts: false,
        turns: 0,
        held: 0,
        rival: None,
    };
    cells.put(220, 24, |cell| {
        land.draw(cell, [2, 4, 216]);
    });
    cells.put(220, 30, |cell| {
        let sides = &[(0, 40), (3, 21)];
        Land { tiles: 90, sides, goal: Some(54), hunts: false, turns: 3, held: 1, rival: None }
            .draw(cell, [2, 4, 216]);
    });
    cells.put(220, 28, |cell| {
        income(cell, 110, 2, sprite(Sheet::Signs, "ore"), 6, 4);
    });
}

/// Plates, words, the tops of the skills and the new signs, where they can as in the pictures `win` and `skills`.
fn parts(picture: &mut Picture) {
    let upright = picture.height > picture.width;
    let figure = |name| Column::new(sprite(Sheet::Figures, name), upright);
    let tile = |name| Column::new(sprite(Sheet::Tiles, name), upright);
    let sign = |name| Some(sprite(Sheet::SignsBig, name));

    let width = picture.width as i32;
    let up = column::up(upright, if upright { 23 } else { 0 });
    let high = up + 83;
    let top = if upright { 400 } else { picture.height as i32 - high };
    cell(picture, [0, top, width, high], |cell| {
        let tag = |word, change| Some(Tag { price: vec![Piece::small(word)], change });
        let coin = vec![Piece::text("+1"), Piece::sign(sprite(Sheet::Signs, "coin")).after(2)];
        let foot = |name, tag| Column { sign: sign(name), tag, ..tile("plain") };
        foot("again", tag("Again", Vec::new())).draw(cell, width - 156, up - 5);
        foot("hard", tag("Hard", coin)).draw(cell, width - 104, up - 5);
        Column { ring: true, light: up, ..foot("planets", tag("Map", Vec::new())) }.draw(
            cell,
            width - 52,
            up,
        );
    });

    let unit = Column::new(sprite(Sheet::Units, "unit-2"), upright);
    let missing = Column { state: State::Dark, sign: sign("guide"), ..tile("plain") };
    let skills = [
        ("Rank 2", unit, Tone::Night, Tone::Snow, Tone::Night),
        ("Crossing", Column { ring: true, ..figure("skill-crossing") }, Tone::Snow, Tone::Night, Tone::Night),
        (
            "Harvest",
            Column { state: State::Dark, ..figure("skill-harvest") },
            Tone::Glacier,
            Tone::Shade,
            Tone::Shade,
        ),
        ("Rank 3", missing, Tone::Glacier, Tone::Shade, Tone::Shade),
    ];
    for (i, (name, top, ground, ink, line)) in skills.into_iter().enumerate() {
        let (middle, front) = (33 + 62 * i as i32, 52);
        top.top(picture, middle - 26, front);
        let wide = text::width(name, false) + 8;
        plate::framed(picture, [middle - wide / 2, front + 6, wide, 15], ground, line);
        text::centred(picture, name, middle, front + 9, false, ink);
    }

    let tops = ["tower", "high-tower", "skill-again", "skill-deep"];
    for (i, name) in tops.into_iter().enumerate() {
        figure(name).top(picture, 52 * i as i32, 140);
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
const FLAT: [&str; 27] = [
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
    "back",
    "next",
    "sound",
    "sound-off",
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
    for [left, top] in [[0, 0], [dark[0], dark[1]]] {
        let left = left + (half[0] - 228) / 2;
        let top = top + (half[1] - 242) / 2;
        let states = [key::State::Next, key::State::Ready, key::State::Dear];
        for (y, (state, (sign, word))) in
            (0..).zip(states.into_iter().zip([("play", "Play"), ("undo", "Undo"), ("hard", "Hard")]))
        {
            for (x, touch) in (0..).zip([Touch::None, Touch::Over, Touch::Focus, Touch::Pressed]) {
                let key = Key { sign, word, state, touch, ..Key::default() };
                key.draw(picture, [left + x * 58, top + y * 40, 54, 34]);
            }
            let x = left + y * 78;
            let above = [("key-rank-3", "Rank 3"), ("base", "Base"), ("key-rank-1", "Rank 1")][y as usize];
            let key = Key { sign: above.0, word: above.1, form: Form::Above, state, ..Key::default() };
            key.draw(picture, [x, top + 122, 44, 50]);
            let bought = [("high-tower", "Tower", 5), ("panels", "Panels", 2), ("drill", "Drill", 3)];
            let (sign, word, price) = bought[y as usize];
            let key = Key { sign, word, form: Form::Price(price), state, ..Key::default() };
            key.draw(picture, [x, top + 180, 73, 50]);
            // A third, a half and most of the way over.
            let place = [x + 48, top + 122, 24, 50];
            motion::flap(picture, place, [50.0, 80.0, 110.0][y as usize], |picture| {
                Key { sign: above.0, form: Form::Above, state, ..Key::default() }.draw(picture, place);
            });
        }
    }
}

const END: Key =
    Key { sign: "end", word: "End turn", form: Form::Beside, state: key::State::Ready, touch: Touch::None };

/// Nothing is chosen in a match: five keys, as many as still carry their words on a phone.
fn units(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Glacier);
    let words = "Win now, or play on until the whole planet is yours.";
    let all = places(zones, Main::Match(1), Row::Things(5), words);
    END.draw(picture, all.main[0]);
    let rank = |sign, word| Key { sign, word, form: Form::Above, ..Key::default() };
    let things = [
        rank("key-rank-3", "Rank 3"),
        rank("key-rank-2", "Rank 2"),
        rank("key-rank-1", "Rank 1"),
        rank("key-rank-1", "Rank 1"),
        rank("base", "Base"),
    ];
    for (key, place) in things.iter().zip(all.row) {
        key.draw(picture, place);
    }
    plate::tell(picture, all.plate, "You can win", words, &[]);
}

/// What an own tile can buy. One is too dear and has just been tapped.
fn buys(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Glacier);
    let words = "Turns 3 energy into 2 ore a turn.";
    let all = places(zones, Main::Match(2), Row::Buys(3), words);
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
    plate::tell(picture, all.plate, "Drill", words, &[(2, "ore"), (-3, "energy")]);
}

/// Three main keys outside a match.
fn space(picture: &mut Picture, zones: &Zones) {
    picture.tones.fill(Tone::Night);
    let all = places(zones, Main::Outside(3), Row::None, "");
    let next = key::State::Next;
    let main = [
        Key { sign: "again", word: "Again", ..Key::default() },
        Key { sign: "hard", word: "Hard", ..Key::default() },
        Key { sign: "map", word: "Map", state: next, ..Key::default() },
    ];
    for (key, place) in main.iter().zip(all.main) {
        key.draw(picture, place);
    }
}

/// Rows of moments: a column comes, goes, shakes, light climbs in it, a sign hops.
fn moments(picture: &mut Picture) {
    let up = column::up(false, 0);
    let plain = Column::new(sprite(Sheet::Tiles, "plain"), false);
    let mut cells = Cells { picture, x: 0, y: 0, tallest: 0 };
    type Moment = fn(f64, i32) -> (i32, i32, i32);
    let rows: [([f64; 4], Moment); 5] = [
        ([20.0, 50.0, 90.0, 160.0], |ms, up| (0, motion::rise(ms, up + 36) - 36, 0)),
        ([0.0, 60.0, 90.0, 110.0], |ms, up| (0, motion::sink(ms, up + 36) - 36, 0)),
        ([0.0, 40.0, 160.0, 240.0], |ms, up| (motion::shake(ms), up - 14, 0)),
        ([0.0, 20.0, 40.0, 60.0], |ms, up| (0, up + motion::release(ms), 0)),
        ([100.0, 200.0, 300.0, 400.0], |ms, up| (0, up, motion::climb(ms, up))),
    ];
    for (times, moment) in rows {
        cells.put(240, 84, |cell| {
            for (i, ms) in times.into_iter().enumerate() {
                let (aside, height, light) = moment(ms, up);
                Column { light, ring: light == up, ..plain.clone() }.draw(
                    cell,
                    4 + 58 * i as i32 + aside,
                    height,
                );
            }
        });
    }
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
        let mut globe = Globe::of(N, stands.clone(), Races::default()).with_squads();
        let goes = if strikes { Goes::Strikes } else { Goes::Through };
        let fallen = |i: u32| i.checked_sub(times.lands());
        let long = times.all() + if strikes { 1 } else { 2 };
        for i in 0..long {
            let mut moves = Vec::new();
            if i < times.all() {
                moves.push(Move::Walk { way: way.clone(), rank: *rank, picture: i as u8, goes });
                stands[middle].unit =
                    rival.filter(|_| fallen(i).is_none()).map(|rank| Unit { rank, pose: Pose::Ready(0) });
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
