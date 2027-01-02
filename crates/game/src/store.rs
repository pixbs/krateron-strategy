//! The store: coins buy looks. First a comb of races, then the things of one of them under a window that shows the own
//! side with what is chosen. How it looks: `docs/interface.md`, "The store".

use std::ops::Range;
use std::sync::OnceLock;

use kit::column::Place as Area;
use kit::key::{ALONE, Form, Key as Cap, SECOND, State as Beat, Touch};
use kit::plate::{self, Told};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, motion, shape, text};
use planet::build::sphere::sphere;
use planet::build::world::{Dress, Kind, Look, Pose, Race, Stand, Unit};
use planet::{Colours, Frame as Space, Globe, Ground, Home, View};
use rules::{galaxies, planets};

use crate::map::{corners, draw_head};
use crate::match_::find;
use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::hud::Zones;
use crate::play::pause::{Pause, Paused};
use crate::play::stage::stand;
use crate::save::Save;
use crate::scenes::Scene;
use crate::score::{Offer, Skin, WARES, Ware};
use crate::settings::with;
use crate::space::{Camera, draw_stars};
use crate::story;
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound};

/// Pictures a second.
const BEAT: f64 = 12.;
/// Milliseconds that a thing shakes.
const SHAKEN: f64 = 240.;
/// The hexagon of a race, and how much larger the one that is chosen is.
const RACE: i32 = 21;
/// That of a thing, and from the middle of one to the next, to the side and down.
const THING: i32 = 34;
const NEXT: [i32; 2] = [63, 56];
/// How much larger the one that is chosen is.
const MORE: i32 = 4;
/// The hexagon of a set of colours, from the middle of one to the next, and the small planet in it.
const SET: i32 = 19;
const APART: [i32; 2] = [41, 37];
const BALL: usize = 32;
/// The planet in the window is never smaller than in a picture so high: a lower window cuts it.
const LEAST: i32 = 130;
/// So wide a word in a hexagon may be.
const ROOM: i32 = 53;
/// Around the picture in the window, and below it with the row of words.
const EDGE: i32 = 12;
const FOOT: i32 = 45;
/// The picture of a race is cut out so large.
const HOUSE: [i32; 2] = [52, 60];
/// The planet of the window, by its number: its base has room on all sides. And that of the colours.
const GROUND: u32 = 38;
const SMALLEST: u32 = 31;

/// Something of a race, or a set of colours. Without a ware it is there for nothing: basalt, and the colours of ice.
struct Thing {
    skin: Skin,
    ware: Option<&'static Ware>,
}

/// A race and all it has: units, then buildings, then planets. The last shelf has the colours of all planets.
pub(crate) struct Shelf {
    /// The race is called by its galaxy: `Galaxy::id`. Nothing: the colours.
    pub galaxy: &'static str,
    things: Vec<Thing>,
}

/// How a thing stands for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Used,
    Own,
    Open,
    /// So many coins are missing.
    Short(u32),
    Closed,
    /// Colours that do not go with the ground that is chosen: `Home::is_refused`.
    Unfit,
}

impl Skin {
    /// Units, buildings, planet, colours.
    fn kind(self) -> usize {
        match self {
            Skin::Units(_) => 0,
            Skin::Buildings(_) => 1,
            Skin::Planet(_) => 2,
            Skin::Colours(_) => 3,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Skin::Units(_) => word!("store.units"),
            Skin::Buildings(_) => word!("store.buildings"),
            Skin::Planet(_) => word!("store.planet"),
            Skin::Colours(colours) => name(colours),
        }
    }
}

impl Thing {
    fn state(&self, save: &Save) -> State {
        let offer = self.ware.map_or(Offer::Bought, |ware| save.offer(ware));
        let fits = |colours| !Home { colours, ..save.home }.is_refused();
        match offer {
            Offer::Bought | Offer::Short(_) | Offer::Open if matches!(self.skin, Skin::Colours(colours) if !fits(colours)) => {
                State::Unfit
            }
            Offer::Bought if save.uses(self.skin) => State::Used,
            Offer::Bought => State::Own,
            Offer::Open => State::Open,
            Offer::Short(coins) => State::Short(coins),
            Offer::Closed => State::Closed,
        }
    }

    fn price(&self) -> u32 {
        self.ware.map_or(0, |ware| ware.price)
    }
}

impl Shelf {
    pub fn name(&self) -> &'static str {
        match () {
            () if self.is_colours() => word!("store.colours"),
            () if self.race() == Race::Every => word!("gift.end"),
            () => galaxy(self.galaxy),
        }
    }

    fn is_colours(&self) -> bool {
        self.galaxy.is_empty()
    }

    /// The places of what is shown: of the colours those that can be had, and the next one that cannot.
    fn shown(&self, save: &Save) -> Vec<usize> {
        let is_closed = |i: &usize| self.is_colours() && self.things[*i].state(save) == State::Closed;
        let all = 0..self.things.len();
        let next = all.clone().find(is_closed);
        all.filter(|i| !is_closed(i)).chain(next).collect()
    }

    /// The colours are open once there are more than those of ice.
    fn is_open(&self, save: &Save) -> bool {
        let free = usize::from(self.is_colours());
        self.things.iter().skip(free).any(|thing| thing.state(save) != State::Closed)
    }

    fn is_used(&self, save: &Save) -> bool {
        self.things.iter().any(|thing| thing.state(save) == State::Used)
    }

    /// How its units and buildings look.
    pub fn look(&self) -> Look {
        let dress = |thing: &Thing| if let Skin::Units(units) = thing.skin { Some(units) } else { None };
        Look { units: self.things.iter().find_map(dress).unwrap_or_default(), ..self.race().into() }
    }

    /// The planet it comes from.
    pub fn home(&self) -> Home {
        let home = |thing: &Thing| if let Skin::Planet(home) = thing.skin { Some(home) } else { None };
        self.things.iter().find_map(home).unwrap_or_default()
    }

    /// Whose base stands for the race.
    pub fn race(&self) -> Race {
        let race = |thing: &Thing| if let Skin::Buildings(race) = thing.skin { Some(race) } else { None };
        self.things.iter().find_map(race).unwrap_or_default()
    }

    /// The sign of a thing, another one for each of its kind.
    fn sign(&self, thing: usize) -> &'static str {
        const SIGNS: [&[&str]; 4] = [
            &["key-rank-1", "key-rank-2", "key-rank-3"],
            &["base", "tower", "high-tower"],
            &["free"],
            &["free"],
        ];
        let signs = SIGNS[self.things[thing].skin.kind()];
        signs[(self.number(thing) - 1) % signs.len()]
    }

    /// Which one of its kind it is, from 1 on.
    fn number(&self, thing: usize) -> usize {
        let kind = self.things[thing].skin.kind();
        self.things[..=thing].iter().filter(|one| one.skin.kind() == kind).count()
    }
}

/// What a set of colours is called.
fn name(colours: Colours) -> &'static str {
    words::seen(&format!("colours.{}", colours.name())).expect("each set has a name")
}

/// Basalt, then all races in the order of the list, then the colours: of ice, of the planets of the races, of the other
/// solar systems. What belongs to a system that is not on the map is not there.
pub(crate) fn shelves(wares: &'static [Ware]) -> Vec<Shelf> {
    let basalt = [Skin::Units(Dress::Basalt), Skin::Buildings(Race::Basalt), Skin::Planet(Home::ICE)];
    let things = basalt.map(|skin| Thing { skin, ware: None }).into();
    let mut all = vec![Shelf { galaxy: &galaxies()[0].id, things }];
    let mut races: Vec<&str> = Vec::new();
    let is_there = |ware: &&Ware| galaxies().iter().any(|galaxy| galaxy.id == ware.after);
    for ware in wares.iter().filter(|ware| ware.price > 0 || is_there(ware)) {
        if !matches!(ware.skin, Skin::Colours(_)) && !races.contains(&ware.race) {
            races.push(ware.race);
            let own = wares.iter().filter(|other| other.race == ware.race);
            let mut things: Vec<_> = own.map(|ware| Thing { skin: ware.skin, ware: Some(ware) }).collect();
            things.sort_by_key(|thing| thing.skin.kind());
            all.push(Shelf { galaxy: ware.after, things });
        }
    }
    let mut sets = vec![Thing { skin: Skin::Colours(Colours::Ice), ware: None }];
    for ware in wares.iter().filter(is_there) {
        let skin = match ware.skin {
            Skin::Planet(home) => Skin::Colours(home.colours),
            Skin::Colours(_) => ware.skin,
            _ => continue,
        };
        if sets.iter().all(|thing| thing.skin != skin) {
            sets.push(Thing { skin, ware: Some(ware) });
        }
    }
    all.push(Shelf { galaxy: "", things: sets });
    all
}

/// Its name. What is none is one: `INVENTED`.
fn galaxy(id: &'static str) -> &'static str {
    galaxies().iter().find(|galaxy| galaxy.id == id).map_or(id, story::galaxy)
}

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Race(usize),
    Thing(usize),
    Back,
    Star,
    Pause,
}

/// Rows of so many and one less in turn.
fn rows(count: usize, across: usize, odd: usize) -> Vec<Range<usize>> {
    let (mut rows, mut from) = (Vec::new(), 0);
    while from < count {
        let to = count.min(from + if rows.len() % 2 == 0 { across } else { odd });
        rows.push(from..to);
        from = to;
    }
    rows
}

/// Where all stands. A comb with more rows than there is room for shows those around the one that is chosen.
struct Plan {
    /// The middle and the top of the title.
    title: [i32; 2],
    /// The picture in the window.
    window: Option<Area>,
    /// The middle of each hexagon that is seen.
    comb: Vec<(usize, [i32; 2])>,
    /// Some word of a thing has two rows.
    tall: bool,
    /// So much room a finger has for a hexagon.
    cell: [i32; 2],
    back: Area,
    star: Area,
}

/// The first of the rows that are seen, and how many.
fn seen(rows: &[Range<usize>], chosen: usize, room: i32, step: i32) -> Range<usize> {
    let most = (room / step).max(1) as usize;
    let at = rows.iter().position(|row| row.contains(&chosen)).unwrap_or(0);
    let from = at.saturating_sub(most / 2).min(rows.len().saturating_sub(most));
    from..rows.len().min(from + most)
}

impl Plan {
    /// `name`: how wide the widest one is.
    fn races(zones: &Zones, count: usize, chosen: usize, name: i32) -> Self {
        let main = places(zones, Main::Outside(2), Row::None, &Told::default()).main;
        let (low, middle) = (zones.low(), zones.width / 2);
        let (across, wide, step) = match () {
            () if low => (4, 58, 60),
            () if zones.upright => (4, 58, 68),
            () => (5, 54, 64),
        };
        // Upright a name may be wider than a fourth of the picture.
        let across = if zones.upright && name > (zones.width - 6) / across { across - 1 } else { across };
        let wide = wide.max(name + 6).min((zones.width - 6) / across);
        let few = count <= 6;
        let rows = if few { rows(count, 3, 3) } else { rows(count, across as usize, across as usize - 1) };
        // From the middle of the first row to the lowest name.
        let (top, room) = if zones.upright {
            let top = zones.top + if low { 62 } else { 96 };
            (top, main[1][1] - top - 40)
        } else {
            (64, zones.height - zones.bottom - 64 - 40)
        };
        let shown = seen(&rows, chosen, room + step, step);
        let title = [middle, if zones.upright { zones.top + if low { 12 } else { 40 } } else { 10 }];
        // A third row would reach under the keys at the right edge.
        let keys = main[0][0].min(main[1][0]);
        let middle =
            if zones.upright || shown.len() < 3 { middle } else { middle.min(keys - 4 - across * wide / 2) };
        let top = match () {
            () if zones.upright && !low && rows.len() < 3 => top + 34,
            () if zones.upright => top,
            () => ((zones.height - 36 - (shown.len() as i32 - 1) * step) / 2 + 6).max(64),
        };
        let mut comb = Vec::new();
        for (line, row) in (0..).zip(&rows[shown.clone()]) {
            // Two rows of three stand half a one apart.
            let aside = if few { [-wide / 4, wide / 4][(line % 2) as usize] } else { 0 };
            let count = row.len() as i32;
            comb.extend((0..).zip(row.clone()).map(|(i, race): (i32, usize)| {
                (race, [middle + (2 * i - count + 1) * wide / 2 + aside, top + line * step])
            }));
        }
        Self { title, window: None, comb, tall: false, cell: [54, 60], back: main[0], star: main[1] }
    }

    fn things(zones: &Zones, count: usize, chosen: usize) -> Self {
        let main = places(zones, Main::Outside(2), Row::None, &Told::default()).main;
        let width = zones.width;
        let kinds = [word!("store.units"), word!("store.buildings"), word!("store.planet")];
        let tall = kinds.iter().any(|word| text::whole(word, ROOM).1.is_some());
        let step = NEXT[1] + if tall { SECOND } else { 0 };
        let across = match () {
            () if zones.upright => ((width - 8) / NEXT[0]).clamp(2, 4),
            () if width < 520 => 3,
            () => 4,
        };
        let cell = [NEXT[0], if tall { 2 * THING - 4 } else { NEXT[1] }];
        Self {
            tall,
            ..Self::under_window(zones, main, (count, chosen), (THING, [NEXT[0], step], across), cell)
        }
    }

    /// The small planets with their colours: as few rows as there is width for, and these as even as they can be.
    fn colours(zones: &Zones, count: usize, chosen: usize) -> Self {
        let main = places(zones, Main::Outside(2), Row::None, &Told::default()).main;
        let most = match () {
            () if zones.upright => (zones.width - 4) / APART[0],
            () if zones.width < 520 => 4,
            () => 5,
        };
        let long = |across: &i32| rows(count, *across as usize, *across as usize - 1).len();
        let across = (4..=most.max(4)).min_by_key(long).unwrap_or(4);
        Self::under_window(zones, main, (count, chosen), (SET, APART, across), APART)
    }

    /// The window, and below it or beside it a comb. `radius`: of one hexagon, `next`: to the one beside it and below it.
    fn under_window(
        zones: &Zones,
        main: Vec<Area>,
        (count, chosen): (usize, usize),
        (radius, next, across): (i32, [i32; 2], i32),
        cell: [i32; 2],
    ) -> Self {
        let (star, width, step) = (main[1], zones.width, next[1]);
        let rows = rows(count, across as usize, across as usize - 1);
        // How high a comb of so many rows is.
        let high = |rows: i32| 2 * radius + (rows - 1) * step;
        let (window, shown, top) = if zones.upright {
            let y = zones.top + if zones.low() { 34 } else { 40 };
            let room = star[1] + 2 - y - FOOT - EDGE;
            let shown = seen(&rows, chosen, room - 60 - 2 * radius + step, step);
            let tall = (room - high(shown.len() as i32)).clamp(60, 220);
            ([14 + EDGE, y + EDGE, width - 28 - 2 * EDGE, tall], shown, y + tall + FOOT + EDGE)
        } else {
            let shown = seen(&rows, chosen, star[1] - 16 - 2 * radius + step, step);
            let comb = 14 + across * next[0] - 4;
            let low = zones.height - zones.bottom.max(12);
            ([14 + EDGE, 28 + EDGE, width - comb - 38 - EDGE, low - 28 - FOOT], shown, 16)
        };
        let mut comb = Vec::new();
        for (line, row) in (0..).zip(&rows[shown.clone()]) {
            let count = row.len() as i32;
            let first = if zones.upright {
                width / 2 - (count - 1) * next[0] / 2
            } else {
                let odd = (shown.start as i32 + line) % 2;
                width - 14 - across * next[0] + 4 + next[0] / 2 + odd * next[0] / 2
            };
            comb.extend(
                (0..)
                    .zip(row.clone())
                    .map(|(i, thing)| (thing, [first + i * next[0], top + radius + line * step])),
            );
        }
        // Lying, the comb has the height above the star.
        let [x, y, wide, high] = main[0];
        let (back, star) = if zones.upright {
            ([x, y, wide, high], star)
        } else {
            ([x - 56, y + 56, wide, high], [star[0] + 18, star[1], star[2] - 36, star[3]])
        };
        Self { title: [0; 2], window: Some(window), comb, tall: false, cell, back, star }
    }

    /// Where a finger hits a hexagon of the comb: these places never meet.
    fn cell(&self, [x, y]: [i32; 2]) -> Area {
        let [wide, high] = self.cell;
        [x - wide / 2, y - if self.window.is_some() { high / 2 } else { RACE + MORE }, wide, high]
    }
}

/// The own side on a planet, as the window shows it.
pub(crate) struct Scenery {
    look: Look,
    home: Home,
    globe: Globe,
    base: usize,
    units: [usize; 3],
    /// Where the base lies, in degrees.
    at: [f64; 2],
    /// What was seen last: of which kind, and how large.
    seen: Option<(usize, [i32; 2])>,
}

impl Scenery {
    /// Red with one of each thing.
    pub fn new(look: Look, home: Home) -> Self {
        let built = [Kind::Drill, Kind::Tower { high: false }, Kind::Panels].map(|kind| (kind, None));
        let units = [1, 3, 2].map(|rank| (Kind::Empty, Some(Unit { rank, pose: Pose::Ready })));
        Self::with(look, home, 1, Kind::Base, &[built, units].concat())
    }

    /// The land of a side, 1 to 4: what stands in its middle, and around it these things from the north to the south.
    fn with(look: Look, home: Home, side: u8, middle: Kind, things: &[(Kind, Option<Unit>)]) -> Self {
        let level = find(&[], GROUND).expect("a planet of the map");
        let tiles = sphere(level.first.n);
        let mut stands: Vec<Stand> = (0..tiles.len()).map(|id| stand(&level.first, id)).collect();
        let base = stands.iter().position(|one| one.kind == Kind::Base && one.side == 1);
        let base = base.expect("the player has a base");
        for one in &mut stands {
            (one.unit, one.side) = (None, if one.side == 1 { side } else { 0 });
            if !matches!(one.kind, Kind::Sea | Kind::Spires) {
                one.kind = Kind::Empty;
            }
        }
        stands[base] = Stand { kind: middle, side, unit: None };
        let mut ring = tiles[base].beside.clone();
        ring.sort_by(|a, b| tiles[*b].ground.up[1].total_cmp(&tiles[*a].ground.up[1]));
        for id in &ring {
            stands[*id] = Stand { kind: Kind::Empty, side, unit: None };
        }
        for (id, (kind, unit)) in ring.iter().zip(things) {
            stands[*id] = Stand { kind: *kind, side, unit: *unit };
        }
        let up = tiles[base].ground.up;
        let at = [up[0].atan2(up[2]).to_degrees(), up[1].asin().to_degrees()];
        let units = std::array::from_fn(|i| ring[(i + 3).min(ring.len() - 1)]);
        Self {
            look,
            home,
            globe: Globe::at_home(home, level.first.n, stands, [look; 4]),
            base,
            units,
            at,
            seen: None,
        }
    }

    fn paint(
        &mut self,
        [east, north, zoom]: [f64; 3],
        [width, height]: [i32; 2],
        time: Option<f64>,
    ) -> Picture {
        let view = View { lon: self.at[0] + east, lat: self.at[1] + north, zoom, roll: 0. };
        let frame =
            Space { width: width as usize, height: height as usize, above: 0., below: 0., point: 1.5 };
        self.globe.paint(view, frame, time.unwrap_or(0.) as f32, time.is_some(), time.is_none())
    }

    /// Units from near, buildings, or the whole planet, in the middle of a window of this size.
    pub fn draw(&mut self, picture: &mut Picture, window: Area, kind: usize, time: Option<f64>) {
        let ([x, y, width, height], kind) = (window, kind.min(2));
        // Nothing grows little by little from the view before.
        let time = time.filter(|_| self.seen == Some((kind, [width, height])));
        self.seen = Some((kind, [width, height]));
        let size = if kind == 2 { [width, height.max(LEAST)] } else { [width.max(320), height.max(224)] };
        let view = [[5., -30., 2.2], [0., -22., 1.5], [0., -14., 0.]][kind];
        let whole = self.paint(view, size, time);
        let spot = |id| self.globe.at(id, 0.).unwrap_or(size.map(|long| long / 2));
        let [mut left, mut top] = match kind {
            0 => {
                let all = self.units.map(spot);
                [0, 1].map(|k| all.iter().map(|spot| spot[k]).sum::<i32>() / 3)
            }
            1 => spot(self.base),
            _ => size.map(|long| long / 2),
        };
        // What stands on the ground rises above it.
        top -= [14, 12, 0][kind];
        left = (left - width / 2).clamp(0, size[0] - width);
        top = (top - height / 2).clamp(0, size[1] - height);
        for (across, down) in (0..height).flat_map(|down| (0..width).map(move |across| (across, down))) {
            if let Some(tone) = whole.at(left + across, top + down) {
                picture.set(x + across, y + down, tone);
            }
        }
        picture.open(window, self.home.colours.palette(), |_, _| true);
    }
}

/// The planet that stands for a set of colours: a small one on this ground, in the middle of as much sky as the picture of
/// a house has room, and a little higher.
fn ball(ground: Ground) -> Picture {
    let level = find(&[], SMALLEST).expect("a planet of the map");
    let stands = (0..level.first.tiles.len()).map(|id| stand(&level.first, id));
    let stands = stands.map(|one| Stand {
        side: 0,
        unit: None,
        kind: if one.kind == Kind::Base { Kind::Empty } else { one.kind },
    });
    let mut globe = Globe::at_home(ground.home(), level.first.n, stands.collect(), [Look::default(); 4]);
    let space = Space { width: BALL, height: BALL, above: 0., below: 0., point: 1.5 };
    let whole = globe.paint(View { lat: -14., ..View::default() }, space, 0., false, true);
    let [width, height] = HOUSE;
    let mut ball = Picture::new(width as usize, height as usize, whole.sky);
    let (ball_, far) = (BALL as i32, 2);
    for (x, y) in (0..ball_).flat_map(|y| (0..ball_).map(move |x| (x, y))) {
        ball.set(
            (width - ball_) / 2 + x,
            (height - ball_) / 2 - far + y,
            whole.at(x, y).unwrap_or(whole.sky),
        );
    }
    Picture { sky: whole.sky, ..ball }
}

/// The base of a race as it looks out of its hexagon.
fn house(race: Race) -> Picture {
    let mut scenery = Scenery::with(race.into(), Home::ICE, 1, Kind::Base, &[]);
    let whole = scenery.paint([0., -16., 0.12], [260; 2], None);
    let [x, y] = scenery.globe.at(scenery.base, 0.).unwrap_or([130; 2]);
    cut(&whole, [x, y - 5])
}

/// So much of a picture as a hexagon shows, with this pixel in the middle.
fn cut(whole: &Picture, [x, y]: [i32; 2]) -> Picture {
    let [width, height] = HOUSE;
    let mut cut = Picture::new(width as usize, height as usize, Tone::Snow);
    for (across, down) in (0..height).flat_map(|down| (0..width).map(move |across| (across, down))) {
        if let Some(tone) = whole.at(x - width / 2 + across, y - height / 2 + down) {
            cut.set(across, down, tone);
        }
    }
    cut
}

/// What a hexagon of free play shows from very near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Close {
    Units(Dress),
    Buildings(Race),
}

/// One unit without its head, or a base, in the colour of a side, 1 to 4. From the front: from above nobody sees what
/// a unit wears.
pub(crate) fn close(thing: Close, side: u8) -> Picture {
    let (look, middle, things, view, at) = match thing {
        Close::Units(units) => {
            let alone = Unit { rank: 1, pose: Pose::Alone };
            let things = [[(Kind::Empty, None); 3].to_vec(), vec![(Kind::Empty, Some(alone))]].concat();
            (Look { units, ..Look::default() }, Kind::Empty, things, [0., -47., 3.6], [0, -21])
        }
        Close::Buildings(race) => (race.into(), Kind::Base, Vec::new(), [0., -42., 1.], [0, -12]),
    };
    let mut scenery = Scenery::with(look, Home::ICE, side, middle, &things);
    let id = if matches!(thing, Close::Units(_)) { scenery.units[0] } else { scenery.base };
    // Right above it, or to the north of that: so it stands upright.
    let up = scenery.globe.up(id);
    scenery.at = [up.x.atan2(up.z), up.y.asin()].map(|angle| f64::from(angle).to_degrees());
    let whole = scenery.paint(view, [320; 2], None);
    let [x, y] = scenery.globe.at(id, 0.).unwrap_or([160; 2]);
    cut(&whole, [x + at[0], y + at[1]])
}

pub(crate) struct Store {
    shelves: Vec<Shelf>,
    /// The race that is chosen, whether its things are there, and which one of them.
    race: usize,
    inside: bool,
    thing: usize,
    /// The finger that is down, what it came down on, and whether it is still there.
    held: Option<(u32, Item, bool)>,
    /// Under the pointer, or with the focus of the keyboard: a key, never a hexagon of the comb.
    over: Option<Item>,
    focus: bool,
    /// Tapped, but too dear or closed, and for how many milliseconds.
    shaken: Option<(Item, f64)>,
    /// The races that were painted.
    houses: Vec<(Race, Picture)>,
    scenery: Option<Scenery>,
    /// What stands for a set of colours, on the ground that is chosen.
    ball: Option<(Ground, Picture)>,
    pause: Pause,
    /// Seconds since it was opened.
    time: f64,
    go: Option<Go>,
}

impl Default for Store {
    fn default() -> Self {
        Self::of(&WARES)
    }
}

impl Store {
    fn of(wares: &'static [Ware]) -> Self {
        Self {
            shelves: shelves(wares),
            race: 0,
            inside: false,
            thing: 0,
            held: None,
            over: None,
            focus: false,
            shaken: None,
            houses: Vec::new(),
            scenery: None,
            ball: None,
            pause: Pause::default(),
            time: 0.,
            go: None,
        }
    }

    fn shelf(&self) -> &Shelf {
        &self.shelves[self.race]
    }

    fn chosen(&self) -> &Thing {
        &self.shelf().things[self.thing]
    }

    /// How many shelves there are: the last one, the colours, comes once it is open.
    fn races(&self, save: &Save) -> usize {
        self.shelves.iter().filter(|shelf| !shelf.is_colours() || shelf.is_open(save)).count()
    }

    fn plan(&self, zones: &Zones, save: &Save) -> Plan {
        if self.inside {
            let shown = self.shelf().shown(save);
            let chosen = shown.iter().position(|i| *i == self.thing).unwrap_or(0);
            let plan = if self.shelf().is_colours() { Plan::colours } else { Plan::things };
            let plan = plan(zones, shown.len(), chosen);
            Plan { comb: plan.comb.into_iter().map(|(i, at)| (shown[i], at)).collect(), ..plan }
        } else {
            let shown = &self.shelves[..self.races(save)];
            let name = shown.iter().map(|shelf| text::width(shelf.name(), false)).max();
            Plan::races(zones, shown.len(), self.race, name.unwrap_or(0))
        }
    }

    /// The hexagon of the comb that is chosen.
    fn mark(&self) -> Item {
        if self.inside { Item::Thing(self.thing) } else { Item::Race(self.race) }
    }

    fn comb(&self, i: usize) -> Item {
        if self.inside { Item::Thing(i) } else { Item::Race(i) }
    }

    /// The word under the star, if anything leads on.
    fn star(&self, save: &Save) -> Option<&'static str> {
        if !self.inside {
            return self.shelf().is_open(save).then(|| self.shelf().name());
        }
        match self.chosen().state(save) {
            State::Open => Some(word!("store.buy")),
            State::Own => Some(word!("store.use")),
            _ => None,
        }
    }

    /// Which galaxy has to be won for what is chosen, or why it cannot be had.
    fn gate(&self, save: &Save) -> Option<String> {
        let things = &self.shelf().things;
        if self.inside && things[self.thing].state(save) == State::Unfit {
            return Some(word!("store.unfit").into());
        }
        let is_closed = if self.inside {
            things[self.thing].state(save) == State::Closed
        } else {
            !self.shelf().is_open(save)
        };
        let ware =
            if self.inside { things[self.thing].ware } else { things.iter().find_map(|thing| thing.ware) };
        ware.filter(|_| is_closed).map(|ware| word!("map.win", galaxy = galaxy(ware.after)))
    }

    /// What the window says of the thing that is chosen.
    fn told(&self, save: &Save) -> String {
        // A planet is seen in no match of the story: who pays for it has to know.
        let (state, kind) = (self.chosen().state(save), self.chosen().skin.kind());
        if state == State::Used && kind >= 2 || state == State::Open && kind == 2 {
            return word!("store.free").into();
        }
        match self.chosen().state(save) {
            State::Used => word!("store.in-use").into(),
            State::Own => word!("store.yours").into(),
            State::Short(coins) => word!("store.short", coins = coins),
            State::Open | State::Closed | State::Unfit => String::new(),
        }
    }

    /// All that can be tapped, with its place.
    fn items(&self, zones: &Zones, save: &Save) -> Vec<(Item, Area)> {
        let plan = self.plan(zones, save);
        let comb = plan.comb.iter().map(|(i, at)| (self.comb(*i), plan.cell(*at)));
        let star = self.star(save).map(|_| (Item::Star, plan.star));
        let keys = [(Item::Back, plan.back)].into_iter().chain(star);
        comb.chain(keys).chain([(Item::Pause, corners(zones, save.purse())[1])]).collect()
    }

    fn under(&self, shared: &Shared, x: f32, y: f32) -> Option<Item> {
        let zones = Zones::new(&shared.screen);
        let (x, y) = zones.pixel(x, y);
        let hit = |[left, top, width, height]: Area| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let all = self.items(&zones, &shared.save);
        all.into_iter().find(|(_, place)| hit(*place)).map(|(item, _)| item)
    }

    fn tap(&mut self, item: Item, shared: &mut Shared) {
        let again = !self.inside && item == self.mark();
        let sound = match item {
            Item::Race(race) => {
                self.race = race;
                if again { self.lead(shared) } else { self.answer(&shared.save) }
            }
            Item::Thing(thing) => {
                self.thing = thing;
                self.answer(&shared.save)
            }
            Item::Star => self.lead(shared),
            Item::Back if self.inside => {
                (self.inside, self.scenery) = (false, None);
                Sound::Step
            }
            Item::Back => {
                self.go = Some(Go::Back);
                Sound::Tap
            }
            Item::Pause => {
                self.pause.open_in_store();
                Sound::Tap
            }
        };
        self.over = None;
        shared.output.sounds.push(sound);
    }

    /// What is chosen now shakes if it cannot be had.
    fn answer(&mut self, save: &Save) -> Sound {
        let is_dear = self.inside && matches!(self.chosen().state(save), State::Short(_));
        if is_dear || self.gate(save).is_some() {
            self.shaken = Some((self.mark(), 0.));
            return Sound::No;
        }
        Sound::Choose
    }

    /// The star: to the things of a race, to buy one, to use it.
    fn lead(&mut self, shared: &mut Shared) -> Sound {
        if self.star(&shared.save).is_none() {
            return self.answer(&shared.save);
        }
        if !self.inside {
            (self.inside, self.thing) = (true, 0);
            return Sound::Choose;
        }
        let Thing { skin, ware } = *self.chosen();
        let sound = match ware {
            Some(ware) if shared.save.buy(ware) => Sound::Claim(4),
            _ => {
                shared.save.choose(skin);
                Sound::Rank
            }
        };
        shared.output.save = Some(shared.save.to_string());
        sound
    }

    fn key(&mut self, key: Key, shared: &mut Shared) {
        let step = match key {
            Key::Right | Key::Down => 1,
            Key::Left | Key::Up => -1,
            Key::Back | Key::Undo => return self.tap(Item::Back, shared),
            Key::Accept => return self.tap(self.over.unwrap_or(Item::Star), shared),
            Key::Next => {
                let star = self.star(&shared.save).map(|_| Item::Star);
                let keys: Vec<Item> = [Item::Back].into_iter().chain(star).chain([Item::Pause]).collect();
                let now = keys.iter().position(|item| self.over == Some(*item));
                (self.over, self.focus) = (Some(keys[now.map_or(0, |now| (now + 1) % keys.len())]), true);
                return;
            }
            _ => return,
        };
        let (at, all) = if self.inside {
            (&mut self.thing, self.shelves[self.race].shown(&shared.save))
        } else {
            let races = self.races(&shared.save);
            (&mut self.race, (0..races).collect())
        };
        let now = all.iter().position(|i| i == at).unwrap_or(0) as i32;
        *at = all[(now + step).rem_euclid(all.len() as i32) as usize];
        (self.over, self.shaken) = (None, None);
        shared.output.sounds.push(Sound::Choose);
    }

    /// Whether a finger is on it, and how far it is aside.
    fn moved(&self, item: Item) -> (bool, i32) {
        let is_held = self.held.is_some_and(|(_, held, on)| on && held == item);
        let shaken = self.shaken.filter(|(shaken, _)| *shaken == item);
        (is_held, shaken.map_or(0, |(_, ms)| motion::shake(ms)))
    }

    fn draw(&mut self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        if self.pause.is_open() {
            return self.pause.draw(picture, shared, zones);
        }
        let (save, plan) = (&shared.save, self.plan(zones, &shared.save));
        let ground = save.home.ground;
        if self.ball.as_ref().is_none_or(|(one, _)| *one != ground) {
            self.ball = Some((ground, ball(ground)));
        }
        if let Some(window) = plan.window {
            self.draw_window(picture, save, window, (!shared.still).then_some(self.time));
        } else {
            let [x, y] = plan.title;
            text::centred(picture, word!("key.store"), x, y, true, Tone::Snow);
        }
        // The one that is chosen lies over those beside it.
        for is_chosen in [false, true] {
            for (i, at) in plan.comb.iter().filter(|(i, _)| (self.comb(*i) == self.mark()) == is_chosen) {
                match self.inside {
                    true if self.shelf().is_colours() => self.draw_colours(picture, save, *i, *at),
                    true => self.draw_thing(picture, save, *i, *at, plan.tall),
                    false => self.draw_race(picture, save, *i, *at),
                }
            }
        }
        draw_head(picture, zones, save.purse());
        self.draw_keys(picture, save, zones, &plan);
    }

    fn draw_keys(&self, picture: &mut Picture, save: &Save, zones: &Zones, plan: &Plan) {
        let touch = |item| match () {
            () if self.moved(item).0 => Touch::Pressed,
            () if self.over != Some(item) => Touch::None,
            () if self.focus => Touch::Focus,
            () => Touch::Over,
        };
        let ms = self.time * 1000.;
        let (sign, word) = if self.inside { ("back", word!("key.back")) } else { ("map", word!("key.map")) };
        let room = if self.inside && !zones.upright { 0 } else { ALONE };
        Cap { sign, word, room, touch: touch(Item::Back), ms, ..Cap::default() }.draw(picture, plan.back);
        if let Some(word) = self.star(save) {
            let state = Beat::Next;
            Cap { word, form: Form::Star, state, touch: touch(Item::Star), ms, ..Cap::default() }
                .draw(picture, plan.star);
        } else if let Some(gate) = self.gate(save) {
            // Lying the other key stands beside these words.
            let beside = plan.back[0] + plan.back[2] / 2 + (text::width(word, false) / 2).max(20) + 4;
            let (room, low, from) = match zones.upright {
                true => (plan.star[2], 13, 0),
                false if self.inside => ((zones.width - 6 - beside).min(100), 9, beside),
                false => (100, 9, 0),
            };
            let [x, y, width, height] = plan.star;
            let rows = text::split(&gate, room, false);
            let top = y + height - low - (rows.len() as i32 - 1) * SECOND;
            for (i, row) in (0..).zip(rows) {
                let half = text::width(row, false) / 2;
                let x = (x + width / 2).min(zones.width - 6 - half).max(from + half);
                text::centred(picture, row, x, top + i * SECOND, false, Tone::Snow);
            }
        }
    }

    fn draw_race(&self, picture: &mut Picture, save: &Save, race: usize, [x, y]: [i32; 2]) {
        let shelf = &self.shelves[race];
        let is_chosen = self.race == race;
        let (is_held, aside) = self.moved(Item::Race(race));
        let (x, radius) = (x + aside, RACE + if is_chosen { MORE } else { 0 } - if is_held { 2 } else { 0 });
        let border = if is_chosen { Tone::Snow } else { Tone::Glacier };
        let ink = if shelf.is_open(save) && shelf.is_colours() {
            let ball = self.ball.as_ref().map(|(_, ball)| ball);
            looks_out(picture, [x, y], radius, ball, border);
            // One planet in three colours.
            let third = (2 * radius + 2) / 3;
            for (i, colours) in (0..).zip([Colours::Lava, Colours::Sand, Colours::Moss]) {
                let part = [x - third * 3 / 2 + i * third, y - radius, third, 2 * radius];
                picture.open(part, colours.palette(), |across, down| {
                    within([part[0] + across - x, down - radius], radius - 1)
                });
            }
            Tone::Snow
        } else if shelf.is_open(save) {
            let house = self.houses.iter().find(|(race, _)| *race == shelf.race()).map(|(_, house)| house);
            looks_out(picture, [x, y], radius, house, border);
            Tone::Snow
        } else {
            shape::hexagon(
                picture,
                [x, y],
                radius,
                [Tone::Night, if is_chosen { Tone::Snow } else { Tone::Shade }],
            );
            mark(picture, "guide", [x, y], Tone::Glacier);
            Tone::Glacier
        };
        text::centred(picture, shelf.name(), x, y + radius + 6, false, ink);
        if shelf.is_used(save) {
            picture.fill(x - 1, y - radius - 6, 3, 3, Tone::Snow);
        }
    }

    /// A small planet in these colours, with a coin below it as long as it is not bought.
    fn draw_colours(&self, picture: &mut Picture, save: &Save, i: usize, [x, y]: [i32; 2]) {
        let thing = &self.shelf().things[i];
        let (state, is_chosen) = (thing.state(save), self.thing == i);
        let (is_held, aside) = self.moved(Item::Thing(i));
        let (x, radius) = (x + aside, SET + if is_chosen { MORE } else { 0 } - if is_held { 2 } else { 0 });
        if state == State::Closed {
            let border = if is_chosen { Tone::Snow } else { Tone::Shade };
            shape::hexagon(picture, [x, y], radius, [Tone::Night, border]);
            return mark(picture, "guide", [x, y], Tone::Glacier);
        }
        let Skin::Colours(colours) = thing.skin else { return };
        let border = if is_chosen || state == State::Used { Tone::Snow } else { Tone::Glacier };
        let Some((_, ball)) = &self.ball else { return };
        looks_out(picture, [x, y], radius, Some(ball), border);
        let place = [x - radius, y - radius, 2 * radius, 2 * radius];
        picture.open(place, colours.palette(), |across, down| {
            within([across - radius, down - radius], radius - 1)
        });
        // Read on this sky in these colours.
        let [ink, _] =
            Picture { palette: colours.palette(), sky: ball.sky, ..Picture::new(1, 1, ball.sky) }.ink();
        if thing.ware.is_some_and(|ware| !save.bought.contains_key(ware.name)) {
            let at = [x, y + radius - 9];
            for [aside, down] in [[-1, 0], [1, 0], [0, -1], [0, 1]] {
                mark(picture, "coin-flat", [at[0] + aside, at[1] + down], Tone::Night);
            }
            mark(picture, "coin-flat", at, Tone::Snow);
        }
        if state == State::Used {
            picture.fill(x - 1, y - radius + 4, 3, 3, ink);
        }
    }

    fn draw_thing(&self, picture: &mut Picture, save: &Save, i: usize, [x, y]: [i32; 2], tall: bool) {
        let (shelf, thing) = (self.shelf(), &self.shelf().things[i]);
        let (state, is_chosen) = (thing.state(save), self.thing == i);
        let (is_held, aside) = self.moved(Item::Thing(i));
        let (x, radius) = (x + aside, THING + if is_chosen { MORE } else { 0 } - if is_held { 2 } else { 0 });
        let (face, ink) = match state {
            State::Used => (Tone::Snow, Tone::Night),
            State::Closed => (Tone::Night, Tone::Glacier),
            _ => (Tone::Shade, Tone::Snow),
        };
        let border = match state {
            _ if is_chosen => Tone::Snow,
            State::Closed => Tone::Shade,
            _ => Tone::Glacier,
        };
        shape::hexagon(picture, [x, y], radius, [face, border]);
        let more = if tall { SECOND / 2 } else { 0 };
        mark(picture, shelf.sign(i), [x, y - 15 - more], ink);
        let (first, second) = text::whole(thing.skin.word(), ROOM);
        let up = if second.is_some() { SECOND / 2 } else { 0 };
        text::centred(picture, first, x, y - 4 - up, false, ink);
        text::centred(picture, second.unwrap_or_default(), x, y - 4 + up, false, ink);
        if !matches!(state, State::Used | State::Own) {
            let ink = if state == State::Open { Tone::Snow } else { Tone::Glacier };
            price(picture, thing.price(), [x, y + 11 + more], ink);
        }
    }

    /// The own side with what is chosen in the place of its kind.
    fn draw_window(&mut self, picture: &mut Picture, save: &Save, window: Area, time: Option<f64>) {
        let [x, y, width, height] = window;
        let [left, top, wide, high] = [x - EDGE, y - EDGE, width + 2 * EDGE, height + FOOT];
        plate::cut(picture, [left - 1, top - 1, wide + 2, high + 2], Tone::Night, 3);
        plate::cut(picture, [left, top, wide, high], Tone::Snow, 3);
        let low = y + height + EDGE;
        let name = if self.shelf().is_colours() { self.chosen().skin.word() } else { self.shelf().name() };
        text::line(picture, name, x, low, false, Tone::Night);
        let told = self.told(save);
        text::line(picture, &told, x + width - text::width(&told, false), low, false, Tone::Shade);
        if self.shelf().is_colours() && self.chosen().state(save) == State::Open {
            price(picture, self.chosen().price(), [x + width - 12, low], Tone::Shade);
        }
        let skin = self.chosen().skin;
        let (mut look, mut home) = (save.look, save.home);
        match skin {
            Skin::Units(units) => look.units = units,
            Skin::Buildings(buildings) => look.buildings = buildings,
            Skin::Planet(planet) => home = planet,
            Skin::Colours(colours) => home.colours = colours,
        }
        // Other colours change nothing that is built.
        let mut scenery =
            self.scenery.take().filter(|one| (one.look, one.home.ground) == (look, home.ground));
        let scenery = self.scenery.insert(scenery.take().unwrap_or_else(|| Scenery::new(look, home)));
        scenery.home = home;
        scenery.draw(picture, window, skin.kind(), time);
    }

    /// Paints the next race that is not there yet: false if all are.
    fn prepare(&mut self, save: &Save) -> bool {
        let known = |race: Race| self.houses.iter().any(|(one, _)| *one == race);
        let mut open = self.shelves.iter().filter(|shelf| shelf.is_open(save)).map(Shelf::race);
        let next = open.find(|race| !known(*race)).filter(|_| !self.inside);
        self.houses.extend(next.map(|race| (race, house(race))));
        next.is_some()
    }

    fn name(&self, item: Item, save: &Save) -> String {
        match item {
            Item::Race(race) => {
                let shelf = &self.shelves[race];
                let stands = match () {
                    () if shelf.is_used(save) => word!("store.in-use"),
                    () if shelf.is_open(save) => "",
                    () => word!("said.closed"),
                };
                words::commas(&[shelf.name(), stands])
            }
            Item::Thing(i) => {
                let (shelf, thing) = (self.shelf(), &self.shelf().things[i]);
                let alike = shelf.things.iter().filter(|one| one.skin.kind() == thing.skin.kind()).count();
                let number = if alike > 1 { shelf.number(i).to_string() } else { String::new() };
                let price = || word!("store.price", coins = thing.price());
                let stands = match thing.state(save) {
                    State::Used => word!("store.in-use").into(),
                    State::Own => word!("store.yours").into(),
                    State::Open => price(),
                    State::Short(coins) => words::commas(&[price(), word!("store.short", coins = coins)]),
                    State::Closed => words::commas(&[&price(), word!("said.closed")]),
                    State::Unfit => word!("store.unfit").into(),
                };
                words::commas(&[thing.skin.word(), &number, stands.as_str()])
            }
            Item::Back if self.inside => word!("key.back").into(),
            Item::Back => word!("key.map").into(),
            Item::Star => self.star(save).unwrap_or_default().into(),
            Item::Pause => word!("said.pause").into(),
        }
    }
}

/// Whether this place, counted from the middle of a hexagon, lies in it.
fn within([x, y]: [i32; 2], radius: i32) -> bool {
    let [x, y] = [x, y].map(|far| (f64::from(far) + 0.5).abs());
    x <= f64::from(radius) * 0.866 && y + x * 0.5774 <= f64::from(radius)
}

/// So many coins, around this middle and from this height on.
fn price(picture: &mut Picture, coins: u32, [x, top]: [i32; 2], ink: Tone) {
    let (coins, coin) = (coins.to_string(), Sheet::Signs.sprite("coin-flat").expect("the file has it"));
    let wide = text::width(&coins, false) + 3;
    let left = x - (wide + coin.width) / 2;
    text::line(picture, &coins, left, top, false, ink);
    coin.draw(picture, left + wide, top - 1, Paint { ink: Some(ink), ..Paint::default() });
}

/// A small sign with its middle there.
fn mark(picture: &mut Picture, sign: &str, [x, y]: [i32; 2], ink: Tone) {
    let sign = Sheet::Signs.sprite(sign).expect("the file has this sign");
    let paint = Paint { ink: Some(ink), ..Paint::default() };
    sign.draw(picture, x - sign.width / 2, y - sign.height / 2, paint);
}

/// A house in a hexagon, its middle in the middle. None: it is not painted yet.
pub(crate) fn looks_out(
    picture: &mut Picture,
    [x, y]: [i32; 2],
    radius: i32,
    house: Option<&Picture>,
    border: Tone,
) {
    let mut shape = Picture::new(2 * radius as usize, 2 * radius as usize, Tone::Night);
    shape::hexagon(&mut shape, [radius; 2], radius, [Tone::Snow, Tone::Shade]);
    for (across, down) in (0..2 * radius).flat_map(|down| (0..2 * radius).map(move |across| (across, down))) {
        let inside = || house?.at(HOUSE[0] / 2 - radius + across, HOUSE[1] / 2 - radius + down);
        let tone = match shape.at(across, down) {
            Some(Tone::Snow) => inside().unwrap_or(Tone::Snow),
            Some(Tone::Shade) => border,
            _ => continue,
        };
        picture.set(x - radius + across, y - radius + down, tone);
    }
}

impl Place for Store {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if self.pause.is_open() {
            if let Paused::Go(go) = self.pause.input(shared, input) {
                self.go = Some(go);
            }
            return;
        }
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                (self.over, self.held) = (None, self.under(shared, x, y).map(|item| (id, item, true)));
            }
            Input::Move { id, x, y } => {
                let under = self.under(shared, x, y);
                if let Some((_, item, on)) = self.held.as_mut().filter(|(finger, ..)| *finger == id) {
                    *on = under == Some(*item);
                }
            }
            Input::Release { id, x, y } => {
                let held = self.held.take_if(|(finger, ..)| *finger == id).map(|(_, item, _)| item);
                if let Some(item) = held.filter(|item| self.under(shared, x, y) == Some(*item)) {
                    self.tap(item, shared);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(finger, ..)| *finger == id);
            }
            Input::Hover { x, y } => {
                let key = |item: &Item| !matches!(item, Item::Race(_) | Item::Thing(_));
                (self.over, self.focus) = (self.under(shared, x, y).filter(key), false);
            }
            Input::Key(key) => self.key(key, shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let (still, beat) = (shared.still, (self.time * BEAT) as u64);
        self.time += if still { 0. } else { seconds };
        let flaps = self.pause.is_open() && self.pause.step(seconds, still);
        let moves = flaps || self.shaken.is_some();
        self.shaken = self.shaken.map(|(item, ms)| (item, ms + seconds * 1000.));
        self.shaken.take_if(|(_, ms)| still || *ms >= SHAKEN);
        // One race for each picture, so that the store opens at once. Where nothing moves all of them.
        let mut painted = self.prepare(&shared.save);
        while still && self.prepare(&shared.save) {
            painted = true;
        }
        let fresh = shared.stale || moves || painted || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let next = if moves || painted { 0. } else { (1. - (self.time * BEAT).fract()) / BEAT + 1e-4 };
        Frame { fresh, next: (!still || moves).then_some(next), go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if self.pause.is_open() {
            return self.pause.controls(&zones);
        }
        let control = |(item, place)| Control { name: self.name(item, &shared.save), place, on: true };
        self.items(&zones, &shared.save).into_iter().map(control).collect()
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        if self.pause.is_open() {
            return self.pause.said();
        }
        let save = &shared.save;
        let place = if self.inside { self.shelf().name() } else { word!("key.store") };
        let coins = word!("said.coins", now = save.purse());
        let gate = self.gate(save).unwrap_or_default();
        vec![self.name(self.over.unwrap_or(self.mark()), save), place.into(), coins, gate]
    }
}

/// A scene: this race is chosen, or something it has. `won`: so many planets, all of them hard.
fn shown(
    wares: &'static [Ware],
    won: usize,
    [race, thing]: [Option<usize>; 2],
    change: fn(&mut Save),
) -> Box<dyn Place> {
    let race = race.unwrap_or(0);
    let mut store = Store { race, inside: thing.is_some(), thing: thing.unwrap_or(0), ..Store::of(wares) };
    let races = store.shelves.iter_mut().filter(|shelf| !shelf.is_colours());
    for (shelf, name) in races.skip(galaxies().len()).zip(INVENTED) {
        shelf.galaxy = name;
    }
    with(Box::new(store), move |save| {
        *save = crate::map::shown(won, won).save;
        change(save);
    })
}

/// These are bought, and the last one of each kind is used.
fn take(save: &mut Save, wares: &'static [Ware], names: &[&str]) {
    for ware in wares.iter().filter(|ware| names.contains(&ware.name)) {
        save.bought.insert(ware.name.into(), ware.price);
        save.choose(ware.skin);
    }
}

/// Twelve races with three units, three buildings and a planet each. Their looks are those there are.
fn many() -> &'static [Ware] {
    static MANY: OnceLock<Vec<Ware>> = OnceLock::new();
    let ware = |i: usize| {
        let (race, thing) = (i / 7, i % 7);
        // Never basalt.
        let look = 1 + (race + thing % 3 * 2) % 5;
        let (skin, price) = match thing {
            0..3 => (Skin::Units(Dress::ALL[look].1), 6 + 2 * u32::from(thing > 0)),
            3..6 => (Skin::Buildings(Race::ALL[look].1), 10 + 2 * u32::from(thing > 3)),
            _ => (Skin::Planet(Home::ALL[look].1), 4),
        };
        let after = &galaxies()[1 + race % 5].id;
        Ware { name: format!("{race}-{thing}").leak(), race: format!("{race}").leak(), skin, price, after }
    };
    MANY.get_or_init(|| (0..12 * 7).map(ware).collect())
}

/// All wares, and those of solar systems that are not on the map yet can be had with others.
fn full() -> &'static [Ware] {
    static FULL: OnceLock<Vec<Ware>> = OnceLock::new();
    let here = |ware: &Ware| galaxies().iter().position(|galaxy| galaxy.id == ware.after);
    let ware = |(i, ware): (usize, &Ware)| {
        let after = &galaxies()[here(ware).unwrap_or(1 + i % 5)].id;
        Ware { name: ware.name, race: ware.race, skin: ware.skin, price: ware.price, after }
    };
    FULL.get_or_init(|| WARES.iter().enumerate().map(ware).collect())
}

pub(crate) const SCENES: &[Scene] = &[
    ("store-colours", || {
        shown(full(), planets().len(), [Some(7), Some(8)], |save| {
            take(save, full(), &["saucer-planet", "colours-deep", "colours-rust", "colours-mint"]);
        })
    }),
    ("store-colours-new", || shown(full(), 7, [Some(7), Some(1)], |_| ())),
    ("store-colours-races", || {
        shown(full(), 18, [Some(7), None], |save| take(save, full(), &["saucer-planet"]))
    }),
    ("store-colours-all", || {
        shown(full(), planets().len(), [Some(7), Some(16)], |save| {
            full().iter().for_each(|ware| take(save, full(), &[ware.name]));
        })
    }),
    ("store-everybody", || shown(full(), planets().len(), [Some(6), Some(0)], |_| ())),
    ("store", || shown(&WARES, 11, [Some(2), Some(1)], |save| take(save, &WARES, &["keep-units"]))),
    ("store-first", || shown(&WARES, 0, [None; 2], |_| ())),
    ("store-races", || shown(&WARES, 11, [Some(2), None], |save| take(save, &WARES, &["keep-units"]))),
    ("store-closed", || shown(&WARES, 11, [Some(5), None], |_| ())),
    ("store-dear", || shown(&WARES, 7, [Some(1), Some(1)], |save| take(save, &WARES, &["keep-units"]))),
    ("store-all", || {
        shown(&WARES, planets().len(), [Some(3), Some(2)], |save| {
            WARES.iter().for_each(|ware| take(save, &WARES, &[ware.name]));
        })
    }),
    ("store-many", || {
        shown(many(), 18, [Some(7), Some(2)], |save| take(save, many(), &["6-1", "6-3", "6-6"]))
    }),
    ("store-many-races", || shown(many(), 18, [Some(7), None], |save| take(save, many(), &["6-1", "6-3"]))),
];

/// The names of the races behind Granite. No player sees them, so they are the same in every language.
pub(crate) const INVENTED: [&str; 7] = ["Marble", "Slate", "Chalk", "Gneiss", "Jasper", "Pumice", "Schist"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, Screen};

    fn screens() -> impl Iterator<Item = Screen> {
        let sizes = [
            (780, 1688, 2., [47., 34.]),
            (1688, 780, 2., [0., 21.]),
            (640, 1136, 2., [20., 0.]),
            (1136, 640, 2., [0.; 2]),
            (2796, 1290, 3., [0., 21.]),
            (1640, 2360, 2., [24., 20.]),
            (1440, 900, 1., [0.; 2]),
            (585, 745, 1., [0.; 2]),
            (1920, 1080, 1., [0.; 2]),
        ];
        sizes.into_iter().map(|(width, height, density, [top, low])| Screen {
            width,
            height,
            density,
            covered: [top, 0., low, 0.],
        })
    }

    /// With enough coins for everything, and all galaxies won.
    fn rich(screen: Screen) -> Shared {
        let mut shared = crate::map::shown(planets().len(), planets().len());
        shared.screen = screen;
        shared
    }

    fn press(store: &mut Store, shared: &mut Shared, item: Item) {
        let zones = Zones::new(&shared.screen);
        let at = store.items(&zones, &shared.save).iter().position(|(one, _)| *one == item);
        store.press(shared, at.unwrap_or_else(|| panic!("no {item:?} on {zones:?}")));
    }

    /// To a hexagon that may lie outside of what is seen: nearer and nearer.
    fn reach(store: &mut Store, shared: &mut Shared, i: usize) {
        for _ in 0..40 {
            let zones = Zones::new(&shared.screen);
            let all: Vec<usize> = store.plan(&zones, &shared.save).comb.iter().map(|(i, _)| *i).collect();
            let near = *all.iter().min_by_key(|one| one.abs_diff(i)).unwrap();
            let item = store.comb(near);
            if item != store.mark() {
                press(store, shared, item);
            }
            if near == i {
                return;
            }
        }
        panic!("{i} is out of reach: {:?}", store.plan(&Zones::new(&shared.screen), &shared.save).comb);
    }

    #[test]
    fn everything_is_bought_and_used_by_finger_and_by_keyboard() {
        for wares in [&WARES[..], many()] {
            for (screen, keys) in screens().flat_map(|screen| [(screen, false), (screen, true)]) {
                let mut store = Store::of(wares);
                let mut shared = rich(screen);
                for race in 0..store.shelves.len() {
                    for thing in 0..store.shelves[race].things.len() {
                        // Each thing costs all there is anew, and a set of colours is tried on a ground that suits it.
                        shared.save.bought.clear();
                        if let Skin::Colours(colours) = store.shelves[race].things[thing].skin {
                            let mut homes = Ground::ALL.iter().map(|(_, ground)| ground.home());
                            let fits = |home: &Home| !Home { colours, ..*home }.is_refused();
                            shared.save.home = homes.find(fits).unwrap();
                        }
                        if keys {
                            while store.race != race {
                                store.key(Key::Right, &mut shared);
                            }
                            store.key(Key::Accept, &mut shared);
                            while store.thing != thing {
                                store.key(Key::Down, &mut shared);
                            }
                            store.key(Key::Accept, &mut shared);
                            store.key(Key::Accept, &mut shared);
                            store.key(Key::Back, &mut shared);
                        } else {
                            reach(&mut store, &mut shared, race);
                            press(&mut store, &mut shared, Item::Star);
                            reach(&mut store, &mut shared, thing);
                            while store.star(&shared.save).is_some() {
                                press(&mut store, &mut shared, Item::Star);
                            }
                            press(&mut store, &mut shared, Item::Back);
                        }
                        let one = &store.shelves[race].things[thing];
                        assert_eq!(
                            one.state(&shared.save),
                            State::Used,
                            "{race} {thing} on {screen:?}, {keys}"
                        );
                        assert_eq!(shared.save.bought.values().sum::<u32>(), one.price());
                    }
                }
            }
        }
    }

    #[test]
    fn what_is_closed_or_too_dear_shakes_and_nothing_is_bought() {
        let mut shared = crate::map::shown(7, 0);
        let mut store = Store::default();
        for (race, gate) in [(1, None), (2, Some("Win Galena"))] {
            press(&mut store, &mut shared, Item::Race(race));
            assert_eq!((store.gate(&shared.save).as_deref(), store.shaken.is_some()), (gate, gate.is_some()));
            assert_eq!(store.star(&shared.save).is_some(), gate.is_none());
        }
        store.key(Key::Accept, &mut shared);
        assert!(!store.inside);
        press(&mut store, &mut shared, Item::Race(1));
        press(&mut store, &mut shared, Item::Race(1));
        assert!(store.inside, "the same again leads in");
        press(&mut store, &mut shared, Item::Thing(1));
        assert_eq!((store.told(&shared.save).as_str(), store.shaken.is_some()), ("3 coins short", true));
        store.key(Key::Accept, &mut shared);
        assert!(shared.save.bought.is_empty() && shared.output.save.is_none());
    }

    #[test]
    fn colours_mix_with_the_ground_and_those_that_do_not_suit_it_are_told() {
        let mut shared = rich(screens().next().unwrap());
        let mut store = Store { inside: true, ..Store::of(full()) };
        store.race = store.shelves.len() - 1;
        let at = |store: &Store, colours| {
            store.shelf().things.iter().position(|thing| thing.skin == Skin::Colours(colours)).unwrap()
        };
        shared.save.home = Home::MOSS;
        for (colours, gate) in [(Colours::Ember, Some("Not on this ground")), (Colours::Deep, None)] {
            store.thing = at(&store, colours);
            assert_eq!(store.gate(&shared.save).as_deref(), gate);
            store.key(Key::Accept, &mut shared);
            store.key(Key::Accept, &mut shared);
        }
        assert_eq!(shared.save.home, Home { colours: Colours::Deep, ..Home::MOSS });
        assert_eq!(shared.save.bought.keys().collect::<Vec<_>>(), ["colours-deep"]);
        // Before any solar system is won but the first two: what can be had, then the next that cannot.
        let start = crate::map::shown(7, 0).save;
        let states = store.shelf().shown(&start).into_iter().map(|i| store.shelf().things[i].state(&start));
        let states: Vec<_> = states.collect();
        assert_eq!(states.iter().filter(|state| **state == State::Closed).count(), 1, "{states:?}");
        assert_eq!(states.last(), Some(&State::Closed));
        // The colours themselves come with the first set besides that of ice.
        let races = |won: usize| store.races(&crate::map::shown(won, 0).save);
        assert_eq!([races(3), races(7)], [store.shelves.len() - 1, store.shelves.len()]);
    }

    #[test]
    fn from_the_coins_of_the_map_and_back_to_it_as_it_was() {
        let mut game = Game::new(Some(&crate::map::shown(7, 7).save.to_string()));
        game.input(Input::Still(true));
        let mut tap = |name: &str| {
            let names: Vec<String> = game.controls().into_iter().map(|control| control.name).collect();
            let at = names.iter().position(|one| one.starts_with(name));
            game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name} in {names:?}"))));
            (0..4).for_each(|_| drop(game.frame(0.5)));
            game.controls().into_iter().map(|control| control.name).collect::<Vec<_>>()
        };
        tap("Play");
        tap("Back");
        let before = tap("Galaxy");
        assert!(before.contains(&"Coins, 14, Store".to_owned()), "{before:?}");
        tap("Coins");
        tap("Obsidian");
        tap("Obsidian");
        tap("Buildings, 10 coins");
        tap("Buy");
        let used = tap("Use");
        assert!(used.contains(&"Buildings, In use".to_owned()) && !used.contains(&"Use".to_owned()));
        tap("Pause");
        tap("Store");
        tap("Back");
        let after = tap("Map");
        let same: Vec<String> = before.iter().map(|name| name.replace("14", "4")).collect();
        assert_eq!(after, same);
        assert_eq!(game.shared.save.look.buildings, Race::Keep);
    }

    #[test]
    fn all_stands_on_the_screen_with_room_for_a_finger_and_its_words() {
        words::in_each(|| {
            for (wares, screen) in screens().flat_map(|screen| [(&WARES[..], screen), (many(), screen)]) {
                let (zones, name) = (Zones::new(&screen), format!("{screen:?} in {}", words::spoken()));
                let shared = rich(screen);
                for race in 0..Store::of(wares).shelves.len() {
                    for inside in [false, true] {
                        let store = Store { race, inside, ..Store::of(wares) };
                        let (items, plan) =
                            (store.items(&zones, &shared.save), store.plan(&zones, &shared.save));
                        let lowest = zones.height - zones.bottom;
                        for (i, (item, place)) in items.iter().enumerate() {
                            let [x, y, wide, high] = *place;
                            // The pause sign may be hit beside the screen too.
                            assert!(
                                *item == Item::Pause || x >= 0 && y >= 0 && x + wide <= zones.width,
                                "{item:?} {place:?}, {name}"
                            );
                            assert!(y + high <= lowest + 20, "{item:?}, {name}");
                            let least = wide.min(high) as f32 * zones.points;
                            assert!(least >= 43. || zones.points < 1.4, "{item:?} {least}, {name}");
                            let apart = |[a, b, w, h]: Area| {
                                x + wide <= a || a + w <= x || y + high <= b || b + h <= y
                            };
                            let is_sign = |item: &Item| *item == Item::Pause;
                            let other = items[..i]
                                .iter()
                                .find(|(other, place)| !is_sign(item) && !is_sign(other) && !apart(*place));
                            assert!(other.is_none(), "{item:?} lies on {other:?}, {name}");
                        }
                        for two in plan.comb.windows(2).filter(|two| !inside && two[0].1[1] == two[1].1[1]) {
                            let wide = |i: usize| text::width(store.shelves[two[i].0].name(), false);
                            let air = two[1].1[0] - two[0].1[0] - (wide(0) + wide(1) + 1) / 2;
                            assert!(air >= 3, "two names {air} apart, {name}");
                        }
                        if let Some([_, y, width, height]) = plan.window {
                            assert!(
                                width >= 180 && height >= 60 && y + height + FOOT - EDGE <= lowest,
                                "{name}"
                            );
                            let told = [
                                word!("store.short", coins = 10),
                                word!("store.yours").into(),
                                word!("store.in-use").into(),
                                word!("store.free").into(),
                            ];
                            let told = told.iter().map(|told| text::width(told, false)).max().unwrap();
                            let of_colours = Colours::ALL.iter().map(|(_, colours)| super::name(*colours));
                            let is_colours = store.shelf().is_colours();
                            for title in
                                [store.shelf().name()].into_iter().chain(of_colours.filter(|_| is_colours))
                            {
                                let all = text::width(title, false) + told;
                                assert!(all + 8 <= width, "{title} {all} of {width}, {name}");
                            }
                        }
                    }
                }
            }
        });
    }
}
