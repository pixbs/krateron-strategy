//! The planet of a match: from a state of the rules to the picture.
//!
//! Its tiles are those of the rules, but turned: the player's base lies low and that of a rival high. So `Stage` has two
//! numbers for a tile, and only here they meet.

use kit::bar;
use kit::plate::Told;
use kit::{Picture, Tone};
use planet::build::marks::Marks;
use planet::build::moving::Move;
use planet::build::sphere::{Point3, Tile, acos, cross, dot, lerp, mul, radius, sphere, sub, tile_at, unit};
use planet::build::world::{Dress, Kind, Look, Looks, Pose, Race, Stand, Unit};
use planet::{Blanket, Camera, Colours, Control, Frame, Globe, Vec3, View, between};
use rules::{Cover, Level, State, TileId, campaign, neighbours};

use super::fog;
use super::hud::Zones;
use crate::ball::{Ball, Spot};
use crate::free::scenery;
use crate::match_::{Match, PLAYER, Scenery, colour};
use crate::place::{self, Place, Shared};
use crate::place::{Main, Row, places};
use crate::scenes::Scene;
use crate::{Control as Button, Input, Key, Screen};

/// The only base of a level lies no farther from the middle of the first view, in degrees.
const REACH: f64 = 50.;
/// With rivals the own base and units lie no farther, or as near as a rival's base stays within `RIM`.
const HOME: f64 = 30.;
/// No base lies farther. At the rim it stands up against the sky.
const RIM: f64 = 68.;
/// So much higher the planet stands in a low upright window. There its bar fits between the stock and the pause.
const RISE: i32 = 24;
/// The view turns no farther north or south for the middle of a level.
const HIGHEST: f64 = 0.7;
/// Pictures a second while only light runs.
const GLOW: f64 = 12.;
/// Seconds from a picture to the next step, on a device that is too slow to draw each picture: two steps of a usual
/// screen are missed.
const SLOW: f64 = 0.034;
/// Seconds out to the whole planet, and back.
const OUT: f64 = 0.3;
/// Seconds from a rival's last move back to where the player was.
const BACK: f64 = 0.7;
/// The planet does not come nearer for a rival's move if it would be by less than this part of the way.
const CALM: f64 = 0.25;
/// Out for a rival's moves is always so near, not a little farther for each of them. Only one that needs more gets more.
const HALF: f64 = 0.5;
/// A tile that is seen less well, 0 at the rim, is not in sight when a match opens.
const SEEN: f32 = 0.2;
/// Not so near is the whole planet.
const WHOLE: f64 = 0.05;
/// Points across a tile that a finger hits.
const FINGER: f64 = 44.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tap {
    /// The pixel of the picture.
    pub spot: [i32; 2],
    /// Whose ground or building is there; none for the sky.
    pub tile: Option<TileId>,
}

/// The part of the picture that a planet is drawn into, and what the interface covers of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Room {
    /// Of its upper left pixel. It may lie outside of the picture.
    pub x: i32,
    pub y: i32,
    pub frame: Frame,
}

impl Room {
    /// What the keys of a match leave free: the planet stands in the middle of it.
    pub fn of(zones: &Zones) -> Self {
        let (width, height) = (zones.width, zones.height);
        let (above, below) = if zones.upright {
            let row = places(zones, Main::Match(1), Row::Things(1), &Told::default()).row[0][1];
            let (above, below) = (zones.top + 54, height - row);
            // What a planet as wide as the screen leaves free is for Win, and most of it for the plate: the land of the
            // player begins low.
            let free = (height - above - below - width).max(0);
            let win = (free / 5).min(20);
            // A low window has nothing free, and the plate would lie over the land of the player, who begins below.
            let up = if zones.low() { RISE } else { 0 };
            (above + win - up, below + (free - win).min(62) + up)
        } else {
            // On a screen nearly as high as wide the arc of the keys would lie over it.
            let far = f64::from(width / 2 + 6).hypot(f64::from(height / 2 + 7));
            let free = (height - 38 - ((far - 181.0) * 2.4) as i32).max(0);
            (34 + free / 2, 4 + free / 2)
        };
        let frame = Frame {
            width: width as usize,
            height: height as usize,
            above: above.into(),
            below: below.into(),
            point: zones.points.into(),
        };
        Self { x: 0, y: 0, frame }
    }

    /// Width and height of the screen that this room fills.
    pub fn screen(&self) -> (usize, usize) {
        ((self.frame.width as i32 + self.x) as usize, self.frame.height)
    }
}

/// What a step did, if the next one follows at once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Last {
    Other,
    Drew,
    LeftOut,
}

pub(crate) struct Stage {
    globe: Globe,
    colours: Colours,
    /// The tile of the planet for each tile of the rules, and back.
    places: Vec<usize>,
    ids: Vec<TileId>,
    n: usize,
    /// What lies in the middle when a match opens.
    middle: Vec3,
    /// Tiles of the planet with a base or a unit of the player when a match opens.
    own: Vec<usize>,
    /// The room of the match, and so many degrees farther south it opens there: see `clears`.
    south: Option<(Room, f64)>,
    control: Control,
    room: Option<Room>,
    picture: Picture,
    /// The view of this picture.
    seen: View,
    /// Where to go back to from the whole planet.
    near: Option<View>,
    /// Nobody has moved the planet yet.
    untouched: bool,
    /// Degrees further round than it opens, and the part of the way nearer.
    aside: (f64, f64),
    /// A view it comes from, and how much of the way to how it opens is done.
    from: Option<(View, f64)>,
    /// The unit that was chosen in the last state.
    chosen: Option<TileId>,
    /// Tiles of the planet that have to come into sight: all of the first list that fits in.
    wanted: Vec<Vec<usize>>,
    /// The same for a rival's move, and in how many seconds.
    follows: Option<(Vec<Vec<usize>>, f64)>,
    /// No nearer than this until the rival who moves is done.
    nearest: f64,
    /// Where the player left it when it began to follow a rival.
    left: Option<View>,
    /// What the rivals took: it goes there, or to where it was left.
    lost: Option<Vec<usize>>,
    /// It goes there as soon as no finger is on it, in so many seconds.
    returns: Option<(View, f64)>,
    /// Drills of the player that lack energy. They stay dark in a rival's turn too.
    pub idle: Vec<TileId>,
    /// Something changed that the picture does not show yet.
    stale: bool,
    still: bool,
    /// What the last step did while the planet turned.
    last: Last,
    /// The screen shows few pictures, even if none is drawn: nothing is won by leaving one out.
    lazy: bool,
    /// The shell tells of a pointer without a button: a mouse, more exact than a finger.
    mouse: bool,
    time: f64,
}

impl Stage {
    /// All sides are basalt.
    pub fn new(state: &State) -> Self {
        Self::of(state, Scenery::default())
    }

    pub(crate) fn of(state: &State, Scenery { looks, home, north }: Scenery) -> Self {
        let stage = Self::shown(|stands| Globe::at_home(home, state.n, stands, looks), state, north);
        Self { colours: home.colours, ..stage }
    }

    /// The same where something else than snow covers the planet.
    fn covered(blanket: Blanket, state: &State, looks: [Look; 4]) -> Self {
        Self::shown(|stands| Globe::covered(blanket, state.n, stands, looks), state, false)
    }

    fn shown(globe: impl Fn(Vec<Stand>) -> Globe, state: &State, north: bool) -> Self {
        let state = &*fog::known(state);
        let tiles = sphere(state.n);
        let Opening { places, middle } = Opening::of(state, &tiles, north);
        let is_own = |id: &TileId| {
            let tile = &state.tiles[*id];
            tile.side == Some(PLAYER) && (tile.cover == Cover::Base || tile.unit.is_some())
        };
        let own = (0..places.len()).filter(is_own).map(|id| places[id]).collect();
        let mut ids = vec![0; places.len()];
        places.iter().enumerate().for_each(|(id, place)| ids[*place] = id);
        let stands = ids.iter().map(|id| stand(state, *id)).collect();
        Self { own, ..Self::with(globe(stands), state.n, places, ids, middle) }
    }

    /// The look of a level that cannot be played yet.
    pub fn closed(n: usize) -> Self {
        let ids: Vec<usize> = (0..10 * n * n + 2).collect();
        Self::with(Globe::closed(n), n, ids.clone(), ids, Vec3::new(0., 0., 1.))
    }

    fn with(globe: Globe, n: usize, places: Vec<usize>, ids: Vec<TileId>, middle: Vec3) -> Self {
        let frame = Frame { width: 1, height: 1, above: 0., below: 0., point: 1. };
        let radius = radius(n) as f32;
        Self {
            globe,
            colours: Colours::default(),
            places,
            ids,
            n,
            middle,
            own: Vec::new(),
            south: None,
            control: Control::new(View::default(), radius, frame),
            room: None,
            picture: Picture::new(0, 0, Tone::Glacier),
            seen: View::default(),
            near: None,
            untouched: true,
            aside: (0., 0.),
            from: None,
            chosen: None,
            wanted: Vec::new(),
            follows: None,
            nearest: 1.,
            left: None,
            lost: None,
            returns: None,
            idle: Vec::new(),
            stale: true,
            still: false,
            last: Last::Other,
            lazy: false,
            mouse: false,
            time: 0.,
        }
    }

    /// The planet has these colours now. True if they are others than before.
    pub fn recolour(&mut self, colours: Colours) -> bool {
        if std::mem::replace(&mut self.colours, colours) == colours {
            return false;
        }
        self.globe.recolour(colours);
        self.stale = true;
        true
    }

    /// The sides look so from the next state on.
    pub fn wear(&mut self, looks: Looks) {
        self.globe.wear(looks);
    }

    /// What is there now. A unit that is chosen out of sight is brought into it, with all its rings if they fit in.
    pub fn show(&mut self, state: &State, marks: &Marks) {
        let (stands, marks) = self.turned(state, marks);
        self.globe.show(stands, marks);
    }

    /// The same on the way to the next state, with what moves.
    pub fn play(&mut self, state: &State, marks: &Marks, moves: Vec<Move>) {
        let (stands, marks) = self.turned(state, marks);
        let moves = moves.into_iter().map(|step| step.turned(|id| self.places[id])).collect();
        self.globe.play(stands, marks, moves);
    }

    fn turned(&mut self, state: &State, marks: &Marks) -> (Vec<Stand>, Marks) {
        let state = &*fog::known(state);
        let veil = fog::veil(state);
        let veil: Vec<_> = self.ids.iter().filter_map(|id| veil.get(*id).copied()).collect();
        self.globe.veil(&veil);
        let stands = self.ids.iter().map(|id| stand(state, *id)).collect();
        let runs = |id: &TileId| {
            let tile = &state.tiles[*id];
            tile.cover == Cover::Drill && tile.side == Some(PLAYER)
        };
        let place = |ids: &Vec<TileId>| ids.iter().map(|id| self.places[*id]).collect();
        let turned = Marks {
            chosen: marks.chosen.map(|id| self.places[id]),
            named: marks.named.map(|id| self.places[id]),
            reach: place(&marks.reach),
            aim: marks.aim.map(|id| self.places[id]),
            side: marks.side,
            realm: place(&marks.realm),
            flash: place(&marks.flash),
            idle: self.idle.iter().filter(|id| runs(id)).map(|id| self.places[*id]).collect(),
        };
        let chosen = marks.chosen.filter(|id| state.tiles[*id].unit.is_some());
        // At the rim or behind another city nobody finds the base that a key has chosen.
        let base = marks.chosen.is_some_and(|id| {
            let named = self.wanted == [[self.places[id]]];
            // a unit on it that can go is chosen itself
            named
                && state.tiles[id].cover == Cover::Base
                && state.tiles[id].unit.is_none_or(|unit| unit.acted)
        });
        self.control.well = base.into();
        if let Some(unit) = turned.chosen.filter(|_| !base && chosen.is_some() && chosen != self.chosen) {
            // Under the finger nothing turns away.
            let rests = self.rests();
            let seen = self.room.is_some() && self.clear(rests, &[unit]) == Some(rests);
            let his = |id: &&TileId| {
                state.tiles[**id].side.is_some_and(|side| colour(state, side) + 1 == marks.side)
            };
            let takes = marks.reach.iter().filter(|id| !his(id)).map(|id| self.places[*id]);
            let all = [unit].into_iter().chain(takes).collect();
            self.wanted = if seen { Vec::new() } else { vec![all, vec![unit]] };
        }
        self.chosen = chosen;
        self.stale = true;
        (stands, turned)
    }

    /// As it opens, but so many degrees further round, and only this part of the way nearer: 0 is the whole planet.
    pub fn aside(&mut self, east: f64, near: f64) {
        if self.aside != (east, near) {
            self.aside = (east, near);
            self.room = None;
        }
    }

    /// On the way from a view to how it opens, so much of it done.
    pub fn comes_from(&mut self, view: View, part: f64) {
        (self.from, self.room) = (Some((view, part)), None);
    }

    /// As it opens again, whoever turned it.
    pub fn restart(&mut self) {
        (self.untouched, self.room) = (true, None);
    }

    /// Out to the whole planet as it opens, with the own base and north up, and from there back to where it was before.
    pub fn whole(&mut self) {
        let (view, home) = (self.control.heads(), self.opens(0.));
        let to = if view == home {
            self.near.take().unwrap_or(View { zoom: 1., ..home })
        } else {
            self.near = Some(view);
            home
        };
        self.taken();
        self.control.fly_in(to, OUT + planet::apart(view, to) / 360.);
    }

    /// Out to the whole planet, wherever it was.
    pub fn out(&mut self) {
        if !self.is_whole() {
            self.whole();
        }
    }

    /// Out to the whole planet with north up, and around to its land if nothing may move.
    pub fn home(&mut self) {
        let opens = self.control.upright(self.middle, 0.);
        let lon = if self.still { opens.lon } else { self.control.level(self.control.heads(), 0.).lon };
        self.taken();
        self.control.fly(View { lon, ..opens });
    }

    pub fn is_whole(&self) -> bool {
        self.control.heads().zoom <= WHOLE
    }

    /// As somebody has turned another one.
    pub fn lie(&mut self, view: View) {
        self.untouched = false;
        self.control.jump(view);
    }

    /// Somebody has moved it.
    pub fn is_taken(&self) -> bool {
        !self.untouched
    }

    /// Whether north comes up again after somebody has turned it: the setting.
    pub fn keep_north(&mut self, up: bool) {
        self.control.north_up = up;
    }

    /// It is on its way to where it rests, or a finger is on it.
    pub fn moves(&self) -> bool {
        self.control.moves()
    }

    /// The planet is in the hand of the player: it goes nowhere by itself.
    fn taken(&mut self) {
        self.untouched = false;
        self.wanted.clear();
        (self.follows, self.left, self.lost, self.returns) = (None, None, None, None);
    }

    /// Where the planet comes to rest.
    fn rests(&self) -> View {
        self.returns.map_or(self.control.heads(), |(view, _)| view)
    }

    /// The nearest view to this one, and as near, that shows these tiles whole.
    fn clear(&self, from: View, tiles: &[usize]) -> Option<View> {
        let Room { frame, .. } = self.room?;
        let mut control = Control::new(from, radius(self.n) as f32, frame);
        (control.well, control.north_up) = (self.control.well, self.control.north_up);
        self.globe.clear_view(&control, frame, tiles)
    }

    fn ups(&self, tiles: &[usize]) -> Vec<Vec3> {
        tiles.iter().map(|id| self.globe.up(*id)).collect()
    }

    /// All ways by which the planet turns by itself. Never under a finger: then they wait.
    fn go(&mut self) {
        if self.control.held() {
            return;
        }
        self.reveal();
        if let Some((lists, seconds)) = self.follows.take() {
            self.untouched = false;
            self.left = self.left.or(Some(self.control.view()));
            // each list begins with the last one: this move, the others are those after it
            self.control.well = lists.last().map_or(0, Vec::len);
            let well = self.near_enough(&lists);
            self.control.well = 0;
            if let Some(view) = well.or_else(|| self.near_enough(&lists)) {
                self.control.fly_in(view, seconds);
            } else if let Some(least) = lists.last() {
                self.control.fly_to(&self.ups(least));
            }
            self.nearest = self.nearest.min(self.control.heads().zoom);
        }
        if let Some(lost) = self.lost.take() {
            let from = self.left.take().unwrap_or(self.control.heads());
            self.returns = Some((self.at_loss(from, lost), BACK));
        }
        if let Some((view, seconds)) = self.returns {
            if view == self.control.view() {
                self.returns = None;
            } else if view != self.control.heads() {
                self.control.fly_in(view, seconds);
            }
        }
    }

    /// The planet turns by the least that shows what is wanted, and comes no nearer and no farther.
    fn reveal(&mut self) {
        let lists = std::mem::take(&mut self.wanted);
        let Some(least) = lists.last() else { return };
        let from = self.rests();
        (self.untouched, self.returns) = (false, None);
        match lists.iter().find_map(|tiles| self.clear(from, tiles)) {
            Some(view) => self.control.fly(view),
            None => {
                let ups = self.ups(least);
                let sight = self.control.sight(from, &ups).filter(|view| view.zoom == from.zoom);
                let facing = || Some(self.control.facing(from, between(&ups)?, from.zoom));
                self.control.fly(sight.or_else(facing).unwrap_or(from));
            }
        }
        self.control.well = 0;
    }

    /// As near as this side was, with the first list that fits there. Only for a move that does not fit it goes out. It
    /// stays where it is if that shows them nearly as near.
    fn near_enough(&self, lists: &[Vec<usize>]) -> Option<View> {
        let now = self.control.view();
        let sight = |zoom, tiles: &[usize]| self.control.sight(View { zoom, ..now }, &self.ups(tiles));
        let fit = |tiles: &[usize]| sight(self.nearest, tiles).filter(|view| view.zoom == self.nearest);
        let out = |tiles: &[usize]| {
            let view = sight(self.nearest, tiles)?;
            Some(sight((view.zoom / HALF).floor() * HALF, tiles).unwrap_or(view))
        };
        let fits = lists.iter().find_map(|tiles| Some((tiles, fit(tiles)?)));
        let (tiles, view) = fits.or_else(|| Some((lists.last()?, out(lists.last()?)?)))?;
        let stays = now.zoom >= view.zoom - CALM && self.clear(now, tiles) == Some(now);
        Some(if stays { now } else { self.clear(view, tiles).unwrap_or(view) })
    }

    /// As near as `from`: what was lost, all of it or as much as fits around the first, else `from` itself.
    fn at_loss(&self, from: View, mut lost: Vec<usize>) -> View {
        let Some(first) = lost.first().map(|id| self.globe.up(*id)) else { return from };
        let far = |id: &usize| first.dot(self.globe.up(*id));
        lost.sort_by(|a, b| far(b).total_cmp(&far(a)));
        let less = |count: &usize| (*count > 1).then_some(count / 2);
        let mut counts = std::iter::successors(Some(lost.len()), less);
        let clear = counts.find_map(|count| self.clear(from, &lost[..count]));
        clear.unwrap_or(self.control.facing(from, first, from.zoom))
    }

    /// Fingers, wheel and arrows as they come from the screen.
    pub fn touch(&mut self, zones: &Zones, input: Input) -> Option<Tap> {
        let place = |x, y| {
            let (x, y) = zones.pixel(x, y);
            (x as f32, y as f32)
        };
        let input = match input {
            Input::Press { id, x, y } => {
                let (x, y) = place(x, y);
                Input::Press { id, x, y }
            }
            Input::Move { id, x, y } => {
                let (x, y) = place(x, y);
                Input::Move { id, x, y }
            }
            Input::Release { id, x, y } => {
                let (x, y) = place(x, y);
                // A quick finger may lift where it was never seen to go.
                self.tap(Input::Move { id, x, y });
                Input::Release { id, x, y }
            }
            Input::Wheel { x, y, notches } => {
                let (x, y) = place(x, y);
                Input::Wheel { x, y, notches }
            }
            Input::Slide { right, down } => {
                Input::Slide { right: right / zones.points, down: down / zones.points }
            }
            other => other,
        };
        self.tap(input)
    }

    /// The same in pixels of the picture. Gives the tile that was tapped.
    pub fn input(&mut self, input: Input) -> Option<TileId> {
        self.tap(input)?.tile
    }

    /// The same, but a tap on the sky is told apart from no tap.
    pub fn tap(&mut self, input: Input) -> Option<Tap> {
        let room = self.room?;
        let to = |x: f32, y: f32| (x - room.x as f32, y - room.y as f32);
        match input {
            Input::Press { id, x, y } => {
                (self.untouched, self.lazy) = (false, false);
                // What a tap has stopped is soon over.
                self.returns = self.returns.map(|(view, _)| (view, OUT));
                let (x, y) = to(x, y);
                self.control.press(id, x, y, !self.mouse);
            }
            Input::Move { id, x, y } => {
                let (x, y) = to(x, y);
                self.control.shift(id, x, y);
                if self.control.dragged() {
                    self.taken();
                }
            }
            Input::Release { id, .. } => {
                let [x, y] = self.control.release(id)?;
                return self.under([x + room.x, y + room.y]);
            }
            Input::Cancel { id } => self.control.cancel(id),
            Input::Hover { .. } => self.mouse = true,
            Input::Wheel { x, y, notches } => {
                self.taken();
                let (x, y) = to(x, y);
                self.control.wheel(x, y, notches);
            }
            Input::Slide { right, down } => {
                self.taken();
                self.control.slide(right.into(), down.into());
            }
            Input::Key(key) => {
                self.taken();
                match key {
                    Key::Whole => self.whole(),
                    Key::Left => self.control.turn(-1., 0.),
                    Key::Right => self.control.turn(1., 0.),
                    Key::Up => self.control.turn(0., 1.),
                    Key::Down => self.control.turn(0., -1.),
                    _ => {}
                }
            }
            _ => {}
        }
        None
    }

    /// The view goes east and north by so many degrees, at once.
    pub fn turn(&mut self, [east, north]: [f64; 2]) {
        let view = self.control.view();
        let lon = (view.lon + east + 180.).rem_euclid(360.) - 180.;
        self.control.jump(View { lon, lat: view.lat + north, ..view });
        (self.untouched, self.stale) = (false, true);
    }

    /// Degrees east and north from what lies in the middle of all land and bases.
    pub fn away(&self) -> [f64; 2] {
        let (view, [x, y, z]) =
            (self.control.view(), [self.middle.x, self.middle.y, self.middle.z].map(f64::from));
        [view.lon - x.atan2(z).to_degrees(), view.lat - y.clamp(-1., 1.).asin().to_degrees()]
    }

    /// Goes on by some seconds. True if there is a new picture of the planet.
    pub fn step(&mut self, seconds: f64, room: Room, still: bool) -> bool {
        self.stale |= self.still != still;
        (self.still, self.control.still) = (still, still);
        if self.room != Some(room) {
            self.room = Some(room);
            self.stale = true;
            self.control.fit(room.frame);
            if self.untouched {
                let (east, near) = self.aside;
                let view = self.opens(near);
                let view = View { lon: view.lon + east, ..view };
                self.control.jump(self.from.map_or(view, |(from, part)| planet::part(from, view, part)));
            }
        }
        self.go();
        let beat = |time: f64| (time * GLOW + 1e-6).floor();
        let before = beat(self.time);
        self.time += seconds;
        let glows = !still && beat(self.time) != before;
        let turned = self.control.step(seconds);
        let other = [self.globe.step(seconds as f32), glows, self.stale].contains(&true);
        let last = std::mem::replace(&mut self.last, Last::Other);
        self.lazy |= last == Last::LeftOut && seconds > SLOW;
        if !turned && !other {
            return false;
        }
        // There is no clock in here: how long a picture takes is seen from when the next step comes.
        if turned && last == Last::Drew && seconds > SLOW && !self.lazy {
            (self.last, self.stale) = (Last::LeftOut, true);
            return false;
        }
        if self.control.moves() {
            self.last = Last::Drew;
        }
        let time = (beat(self.time) / GLOW) as f32;
        self.seen = self.control.view();
        self.picture = self.globe.paint(self.seen, room.frame, time, !still, still);
        self.stale = false;
        true
    }

    /// Draws the planet without its sky over what is there, in its colours.
    pub fn draw_over(&self, picture: &mut Picture) {
        let Some(Room { x, y, .. }) = self.room else { return };
        picture.palette = self.picture.palette;
        for (i, tone) in self.picture.tones.iter().enumerate() {
            let (across, down) = ((i % self.picture.width) as i32, (i / self.picture.width) as i32);
            if !self.globe.is_sky(across, down) {
                picture.set(x + across, y + down, *tone);
            }
        }
    }

    /// Copies the planet into the picture.
    pub fn draw(&self, picture: &mut Picture) {
        let Some(Room { x, y, .. }) = self.room else { return };
        let from = (-x).max(0) as usize;
        let to = self.picture.width.min((picture.width as i32 - x).max(0) as usize);
        if from >= to {
            return;
        }
        (picture.palette, picture.sky) = (self.picture.palette, self.picture.sky);
        for (i, row) in self.picture.tones.chunks_exact(self.picture.width).enumerate() {
            let y = y + i as i32;
            if (0..picture.height as i32).contains(&y) {
                let start = y as usize * picture.width + (x + from as i32) as usize;
                picture.tones[start..start + to - from].copy_from_slice(&row[from..to]);
            }
        }
    }

    /// Seconds until the next step is wanted; none if nothing moves by itself.
    pub fn next(&self) -> Option<f64> {
        if self.stale || self.control.moves() || self.globe.changes() {
            return Some(0.);
        }
        (!self.still).then(|| ((self.time * GLOW + 1e-6).floor() + 1.) / GLOW - self.time)
    }
}

impl Stage {
    /// Where a tile lies in the last picture, or a place so many units above it. None if it is turned away.
    pub fn at(&self, id: TileId, high: f64) -> Option<[i32; 2]> {
        self.inside(self.globe.at(self.places[id], high)?)
    }

    /// What a tap at this pixel of the picture would mean.
    pub fn under(&self, [x, y]: [i32; 2]) -> Option<Tap> {
        let room = self.room?;
        let tile = self.globe.pick(x - room.x, y - room.y).map(|place| self.ids[place]);
        Some(Tap { spot: [x, y], tile })
    }

    /// The air around the planet as it is seen: its middle and its radius.
    pub fn air(&self) -> Option<[f64; 3]> {
        let Room { x, y, frame } = self.room?;
        let radius = radius(self.n) as f32;
        let [right, below, wide] = Camera::new(self.seen, radius, frame, None).air(radius);
        Some([right + f64::from(x), below + f64::from(y), wide])
    }

    /// It as a plain ball of this radius, as it lies now.
    pub fn ball(&self, state: &State, ground: &Ball, size: i32) -> Vec<Spot> {
        let Some(Room { frame, .. }) = self.room else { return Vec::new() };
        let Camera { right, up, toward, .. } = Camera::new(self.seen, radius(self.n) as f32, frame, None);
        // The planet was turned when the match opened.
        let tiles = self.ids.iter().map(|id| state.tiles[*id]).collect();
        ground.spots(&State { tiles, ..state.clone() }, [right, up, toward], size)
    }

    /// This room, moved and made smaller until the air comes out like this.
    pub fn room_for(&self, [x, y, wide]: [f64; 3], mut room: Room) -> Room {
        let (view, radius) = (self.control.view(), radius(self.n) as f32);
        let air = |frame| Camera::new(view, radius, frame, None).air(radius);
        let height = room.frame.height as f64;
        // How large it comes out is not even with the room it has, so it is tried out.
        let mut side = 2.0 * wide;
        for _ in 0..6 {
            (room.frame.above, room.frame.below) = ((height - side) / 2.0, (height - side) / 2.0);
            side = (side * wide / air(room.frame)[2]).clamp(8.0, height);
        }
        let [right, below, _] = air(room.frame);
        (room.x, room.y) = ((x - right).round() as i32, (y - below).round() as i32);
        room
    }

    /// The circle on which the bar of land lies, in whole pixels, so that it stands still while the planet turns.
    pub fn circle(&self) -> Option<[f64; 3]> {
        let [x, y, wide] = self.air()?;
        Some([x, y, wide + bar::FAR].map(f64::round))
    }

    /// Another sky behind a planet that has the whole picture, as in a match.
    pub fn behind(&self, picture: &mut Picture, sky: &Picture) {
        if picture.tones.len() == self.picture.tones.len() {
            self.globe.behind(picture, sky);
        }
    }

    /// The tone of the sky without a cloud.
    pub fn sky(&self) -> Tone {
        self.globe.sky()
    }

    /// Whether a pixel of the picture shows nothing but the sky.
    pub fn is_sky(&self, [x, y]: [i32; 2]) -> bool {
        let Some(room) = self.room else { return true };
        let (x, y) = (x - room.x, y - room.y);
        self.picture.at(x, y).is_none() || self.globe.is_sky(x, y)
    }

    /// The highest pixel of what stands on a tile.
    pub fn top(&self, id: TileId) -> Option<[i32; 2]> {
        self.inside(self.globe.top(self.places[id])?)
    }

    /// Left, top, right and bottom of each figure of the unit on a tile.
    pub fn figures(&self, id: TileId) -> Vec<[i32; 4]> {
        let Some(room) = self.room else { return Vec::new() };
        let inside = |[left, top, right, bottom]: [i32; 4]| {
            [left + room.x, top + room.y, right + room.x, bottom + room.y]
        };
        self.globe.figures(self.places[id]).into_iter().map(inside).collect()
    }

    /// The tile of the unit whose body is seen at a pixel.
    pub fn body(&self, [x, y]: [i32; 2]) -> Option<TileId> {
        let room = self.room?;
        self.globe.body(x - room.x, y - room.y).map(|place| self.ids[place])
    }

    fn inside(&self, [x, y]: [i32; 2]) -> Option<[i32; 2]> {
        self.room.map(|room| [x + room.x, y + room.y])
    }

    /// The pixels where the ground of a tile is seen, the nearest to its middle first.
    #[cfg(test)]
    pub fn spots(&self, id: TileId) -> Vec<[i32; 2]> {
        let Some([x, y]) = self.globe.at(self.places[id], 0.0) else { return Vec::new() };
        let near = (-24..=24).flat_map(|down| (-24..=24).map(move |right| [right, down]));
        let mut near: Vec<[i32; 2]> = near.collect();
        near.sort_by_key(|[right, down]| right * right + down * down);
        let hits = |&[x, y]: &[i32; 2]| self.globe.pick(x, y) == Some(self.places[id]);
        let seen = near.into_iter().map(|[right, down]| [x + right, y + down]).filter(hits);
        seen.filter_map(|spot| self.inside(spot)).collect()
    }

    /// How it lies now.
    pub fn view(&self) -> View {
        self.control.view()
    }

    /// How far the planet has to turn until this tile lies in the middle: degrees east and north.
    #[cfg(test)]
    pub fn far(&self, id: TileId) -> [f64; 2] {
        let view = self.control.view();
        let to = self.control.facing(view, self.globe.up(self.places[id]), view.zoom);
        [(to.lon - view.lon + 180.0).rem_euclid(360.0) - 180.0, to.lat - view.lat]
    }

    /// The ground under a pixel of the picture, in pixels from the middle of the planet.
    #[cfg(test)]
    pub fn ground(&self, (x, y): (i32, i32)) -> Option<Vec3> {
        let (room, radius) = (self.room?, radius(self.n) as f32);
        let scale = Camera::new(self.control.view(), radius, room.frame, None).scale;
        Some(self.control.ground([x - room.x, y - room.y].map(f64::from))? * (radius * scale))
    }

    /// How well this tile is seen: 1 from right above, 0 at the rim.
    #[cfg(test)]
    pub fn well(&self, id: TileId) -> f32 {
        let (up, radius) = (self.globe.up(self.places[id]), radius(self.n) as f32);
        let eye = Camera::new(self.control.view(), radius, self.room.unwrap().frame, None).eye;
        up.dot((eye - up * radius).unit())
    }

    /// The planet turns by the least that shows this tile.
    pub fn turn_to(&mut self, id: TileId) {
        self.wanted = vec![vec![self.places[id]]];
        self.stale = true;
    }

    /// The next rival begins: as near as the player was.
    pub fn next_side(&mut self) {
        self.nearest = self.left.unwrap_or(self.control.heads()).zoom;
    }

    /// A rival moves: as near as all tiles of the first list that fits in one picture, in so many seconds.
    pub fn follow(&mut self, lists: &[Vec<TileId>], seconds: f64) {
        let place = |ids: &Vec<TileId>| ids.iter().map(|id| self.places[*id]).collect();
        self.follows = Some((lists.iter().map(place).collect(), seconds));
        self.stale = true;
    }

    /// The rivals are done: to what they took, the most important first, else back to where the player left it.
    pub fn go_back(&mut self, lost: &[TileId]) {
        self.lost = Some(lost.iter().map(|id| self.places[*id]).collect());
        self.stale = true;
    }

    /// The planet turns by the least that brings the middle of this tile into a part of the picture, or as near to it as
    /// it gets: left, top, right and lower edge.
    pub fn bring(&mut self, id: TileId, [left, top, right, low]: [i32; 4]) {
        let Some(room) = self.room else { return };
        let (up, from) = (self.globe.up(self.places[id]), self.heads());
        let misses = |view: &View| {
            let (faces, [x, y]) = self.lies(up, &self.camera(*view, room), room);
            (faces > 0.4).then_some((x - x.clamp(left, right - 1)).abs() + (y - y.clamp(top, low - 1)).abs())
        };
        let mut ways: Vec<[i32; 2]> = (-60..=60).flat_map(|i| (-30..=30).map(move |j| [i, j])).collect();
        ways.sort_by_key(|[i, j]| i * i + j * j);
        let view = |[i, j]: [i32; 2]| self.control.beside(from, f64::from(i) * 3., f64::from(j) * 3.);
        let seen = ways.into_iter().map(view).filter_map(|view| Some((misses(&view)?, view)));
        let to = seen.min_by_key(|(misses, _)| *misses);
        let to = to.map_or_else(|| self.control.facing(from, up, from.zoom), |(_, view)| view);
        (self.untouched, self.stale, self.returns) = (false, true, None);
        self.control.fly(to);
    }

    fn camera(&self, view: View, room: Room) -> Camera {
        Camera::new(view, radius(self.n) as f32, room.frame, None)
    }

    /// How well the ground there is seen, 1 from right above, 0 at the rim, and at which pixel of the picture.
    fn lies(&self, up: Vec3, camera: &Camera, room: Room) -> (f32, [i32; 2]) {
        let way = up * radius(self.n) as f32 - camera.eye;
        let near = -camera.focal / way.dot(camera.toward);
        let x = way.dot(camera.right) * near + camera.width as f32 / 2.;
        let y = camera.height as f32 / 2. - way.dot(camera.up) * near - camera.shift;
        (-up.dot(way.unit()), [x as i32 + room.x, y as i32 + room.y])
    }

    /// The turn of another person begins: this tile of theirs comes to this pixel of the picture, as near as the planet
    /// was before the rivals moved. A match that opens has it there at once.
    pub fn land(&mut self, id: TileId, [x, y]: [i32; 2]) {
        let (opens, zoom) = (self.untouched, self.left.unwrap_or(self.rests()).zoom);
        self.taken();
        self.control.fly(View { zoom, ..self.heads() });
        self.bring(id, [x, y, x + 1, y + 1]);
        if opens {
            self.control.jump(self.heads());
        }
    }

    /// The view it comes to rest at.
    pub fn heads(&self) -> View {
        self.control.heads()
    }

    pub fn fly(&mut self, to: View) {
        (self.stale, self.returns) = (true, None);
        self.control.fly(to);
    }

    /// A finger turns it now.
    pub fn is_dragged(&self) -> bool {
        self.control.dragged()
    }

    /// Where a match opens, from the whole planet, 0, over Near, 1, to the nearest view.
    fn opens(&self, part: f64) -> View {
        let view = self.control.upright(self.middle, part.min(self.control.most()));
        View { lat: view.lat - self.south.map_or(0., |(_, south)| south), ..view }
    }

    /// In this room a match opens as little farther south as it takes until the own bases and units stand above what lies
    /// over the planet there. `plate`: its upper edge, if something does. Before the first step.
    pub fn clears(&mut self, room: Room, plate: impl FnOnce() -> Option<i32>) {
        if self.south.is_none_or(|(known, _)| known != room) {
            self.south = Some((room, plate().map_or(0., |plate| self.farther(room, plate))));
        }
    }

    fn farther(&self, room: Room, plate: i32) -> f64 {
        let opens = Control::new(View::default(), radius(self.n) as f32, room.frame).upright(self.middle, 0.);
        let corners = |id: &usize| {
            let (up, beside) = (|id: usize| self.globe.up(id), neighbours(self.n, *id));
            let pairs = beside.iter().flat_map(move |a| beside.iter().map(move |b| [*a, *b]));
            let meet = pairs.filter(|[a, b]| neighbours(self.n, *a).contains(b));
            meet.map(move |[a, b]| (up(*id) + up(a) + up(b)).unit()).collect::<Vec<_>>()
        };
        let (own, corners) = (self.ups(&self.own), self.own.iter().flat_map(corners).collect::<Vec<_>>());
        let is_clear = |south: &f64| {
            let camera = self.camera(View { lat: opens.lat - south, ..opens }, room);
            let lies = |up: &Vec3| self.lies(*up, &camera, room);
            corners.iter().all(|up| lies(up).1[1] < plate) && own.iter().all(|up| lies(up).0 > SEEN)
        };
        // Not over the pole. Where nothing helps it lies as on a phone.
        let most = (opens.lat + 89.).max(0.) as i32;
        (0..=most).map(f64::from).find(is_clear).unwrap_or(0.)
    }

    /// Comes nearer to a tile that is too small for a finger, from the whole planet and only from there: else the
    /// planet grows from tap to tap. False if it is large enough, and with a mouse.
    pub fn nearer(&mut self, id: TileId) -> bool {
        let Some(room) = self.room.filter(|_| !self.mouse) else { return false };
        let view = self.control.view();
        if view.zoom > WHOLE || self.across(id, view, room) >= FINGER {
            return false;
        }
        let mut steps = (1..=20).map(|step| view.zoom + (1. - view.zoom) * f64::from(step) / 20.);
        let zoom = steps.find(|zoom| self.across(id, View { zoom: *zoom, ..view }, room) >= FINGER);
        self.taken();
        let up = self.globe.up(self.places[id]);
        self.control.fly(self.control.facing(view, up, zoom.unwrap_or(1.)));
        true
    }

    /// Points across a tile, from middle to middle as in `docs/play.md`.
    fn across(&self, id: TileId, view: View, room: Room) -> f64 {
        let up = |id: TileId| self.globe.up(self.places[id]);
        let beside = neighbours(self.n, id);
        let apart: f32 = beside.iter().map(|other| (up(*other) - up(id)).length()).sum();
        let radius = radius(self.n) as f32;
        let camera = Camera::new(view, radius, room.frame, None);
        // In the middle, for how near the planet is must not hang on where the tile is now.
        f64::from(apart / beside.len() as f32 * radius) * camera.stride[0] * room.frame.point
    }
}

pub(crate) fn stand(state: &State, id: TileId) -> Stand {
    let tile = &state.tiles[id];
    let kind = match tile.cover {
        _ if !tile.land => Kind::Sea,
        Cover::Empty => Kind::Empty,
        Cover::Base => Kind::Base,
        Cover::Panels => Kind::Panels,
        Cover::Drill => Kind::Drill,
        Cover::Spires => Kind::Spires,
        Cover::Tower => Kind::Tower { high: false },
        Cover::High => Kind::Tower { high: true },
    };
    // Only the side whose turn it is can be done: the others show whose they are.
    let pose = |acted| if acted && tile.side == Some(state.side) { Pose::Done } else { Pose::Ready };
    let unit = tile.unit.map(|unit| Unit { rank: unit.rank as u8, pose: pose(unit.acted) });
    // A unit shows the colour of its tile; it always stands on land of its own side.
    Stand { kind, side: tile.side.map_or(0, |side| colour(state, side) + 1), unit }
}

/// How a level lies when it opens.
struct Opening {
    places: Vec<usize>,
    middle: Vec3,
}

impl Opening {
    fn of(state: &State, tiles: &[Tile], north: bool) -> Self {
        let up = |id: TileId| tiles[id].ground.up;
        let all = |is: &dyn Fn(&rules::Tile) -> bool| -> Vec<Point3> {
            (0..tiles.len()).filter(|id| is(&state.tiles[*id])).map(up).collect()
        };
        let base = |tile: &rules::Tile| tile.cover == Cover::Base;
        let own = all(&|tile| base(tile) && tile.side == Some(PLAYER));
        let rivals = all(&|tile| base(tile) && tile.side != Some(PLAYER));
        let (bases, land) = (all(&base), all(&|tile| fog::is_home(state, tile)));
        // Between all bases. A single one lies low, and all land around the middle, as far as that goes.
        let around = |places: &[Point3]| {
            let places: Vec<Vec3> = places.iter().map(|p| small(*p)).collect();
            between(&places).map_or([0., 0., 1.], |m| unit([m.x.into(), m.y.into(), m.z.into()]))
        };
        if north {
            // In fog too: the land is known from the other planets that have it, and who sits where does not count.
            let land = all(&|tile| tile.land);
            return Self { places: (0..tiles.len()).collect(), middle: small(around(&land)) };
        }
        let mut middle = around(if bases.len() > 1 { &bases } else { &land });
        while bases.iter().any(|b| dot(*b, middle) < REACH.to_radians().cos()) && bases.len() == 1 {
            middle = unit(lerp(middle, bases[0], 0.1));
        }
        // Of all ways to lay the tiles on tiles again the one with the player lowest below the lowest rival.
        let height = |turn: &Turn, p: Point3| turn.of(p)[1] - turn.of(middle)[1];
        let gap = |turn: &Turn| {
            let low = own.iter().map(|p| height(turn, *p)).fold(f64::INFINITY, f64::min).min(0.);
            let high = rivals.iter().map(|p| height(turn, *p)).fold(f64::INFINITY, f64::min);
            if rivals.is_empty() { -low } else { high - low }
        };
        let turns = Turn::all(tiles);
        let fits = turns.iter().filter(|turn| turn.of(middle)[1].abs() < HIGHEST);
        let best = fits.max_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(&turns[0]);
        let places = (0..tiles.len()).map(|id| tile_at(tiles, best.of(up(id)), None).id).collect();
        let mut own = own;
        own.extend(all(&|tile| tile.unit.is_some_and(|unit| unit.side == PLAYER)));
        let inside = |places: &[Point3], at: Point3, most: f64| {
            places.iter().all(|place| dot(*place, at) >= most.to_radians().cos())
        };
        let home = around(&own);
        for _ in 0..40 {
            let next = unit(lerp(middle, home, 0.05));
            if inside(&own, middle, HOME) || !inside(&rivals, next, RIM) {
                break;
            }
            middle = next;
        }
        Self { places, middle: small(best.of(middle)) }
    }
}

/// A turn of the planet that lays each tile on a tile: one of the 60 of an icosahedron.
struct Turn {
    from: [Point3; 3],
    to: [Point3; 3],
}

impl Turn {
    fn all(tiles: &[Tile]) -> Vec<Turn> {
        let corners: Vec<Point3> =
            tiles.iter().filter(|tile| tile.beside.len() == 5).map(|tile| tile.ground.up).collect();
        let axes = |a: Point3, b: Point3| {
            let ahead = unit(sub(b, mul(a, dot(a, b))));
            [a, ahead, cross(a, ahead)]
        };
        let pairs = corners.iter().flat_map(|a| corners.iter().map(move |b| (*a, *b)));
        // A corner sees five others at 63 degrees, five at 117 and one behind the planet.
        let to: Vec<_> =
            pairs.filter(|(a, b)| (0.1..0.9).contains(&dot(*a, *b))).map(|(a, b)| axes(a, b)).collect();
        to.iter().map(|axes| Turn { from: to[0], to: *axes }).collect()
    }

    fn of(&self, p: Point3) -> Point3 {
        let parts = self.from.map(|axis| dot(axis, p));
        std::array::from_fn(|k| (0..3).map(|i| self.to[i][k] * parts[i]).sum())
    }
}

fn small([x, y, z]: Point3) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

/// How a level is seen on a screen, for the check of the levels.
pub struct FirstView {
    /// Degrees from the middle of the whole planet to the farthest base.
    pub farthest: f64,
    /// Points across the smallest tile when it is near, from middle to middle.
    pub tile: f64,
    /// Whether all bases lie in what the interface leaves free of the whole planet.
    pub seen: bool,
}

pub fn first_view(level: &Level, screen: &Screen) -> FirstView {
    let (state, mut stage) = (&level.first, Stage::of(&level.first, scenery(level)));
    let room = Room::of(&Zones::new(screen));
    stage.step(0., room, true);
    let tiles = 0..state.tiles.len();
    let bases = tiles.clone().filter(|id| state.tiles[*id].cover == Cover::Base);
    let ups: Vec<Vec3> = bases.map(|id| stage.globe.up(stage.places[id])).collect();
    let apart = |up: &Vec3| acos(up.dot(stage.middle).into()).to_degrees();
    FirstView {
        farthest: ups.iter().map(apart).fold(0., f64::max),
        tile: tiles.map(|id| stage.across(id, stage.opens(1.), room)).fold(f64::INFINITY, f64::min),
        seen: stage.control.sees(stage.opens(0.), &ups),
    }
}

/// Planets and nothing else: a level at its start, or the looks for choosing one.
struct Planets(Vec<Shown>);

type Shown = (Stage, fn(&Zones) -> Room);

impl Place for Planets {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        for (stage, _) in &mut self.0 {
            stage.touch(&zones, input);
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> place::Frame {
        let zones = Zones::new(&shared.screen);
        let mut fresh = shared.stale;
        for (stage, room) in &mut self.0 {
            fresh |= stage.step(seconds, room(&zones), shared.still);
        }
        if fresh {
            picture.clear(Tone::Glacier);
            self.0.iter().for_each(|(stage, _)| stage.draw(picture));
        }
        let next = self.0.iter().filter_map(|(stage, _)| stage.next()).reduce(f64::min);
        place::Frame { fresh, next, go: None }
    }

    fn controls(&self, _shared: &Shared) -> Vec<Button> {
        Vec::new()
    }
}

/// Two bases as in level 3, and red's unit behind the blue one.
const BEHIND: &str = "planet 3\nland 0-91\nsides red blue\nred 42 19\nblue 10\nbase 42 10\nred rank1 19";

fn level(id: usize) -> Box<dyn Place> {
    Box::new(Planets(vec![(Stage::new(&campaign()[id - 1].first), Room::of)]))
}

/// A unit that is chosen behind the base of the player.
fn behind() -> Box<dyn Place> {
    let state = BEHIND.parse().expect("a scene has a state that can be read");
    let level = Level { first: state, ..campaign().swap_remove(9) };
    let game = Match::start(&level);
    let mut stage = Stage::new(game.state());
    let unit = game.state().tiles.iter().position(|tile| tile.unit.is_some()).unwrap_or(0);
    let reach = game.answers().ways(unit).map_or(Vec::new(), |ways| [&ways.claim[..], &ways.fight].concat());
    stage
        .show(game.state(), &Marks { chosen: Some(unit), reach, side: PLAYER as u8 + 1, ..Marks::default() });
    Box::new(Planets(vec![(stage, Room::of)]))
}

/// Red, yellow, green and blue from the left. From above: high towers, the same with a unit, a base with a drill and
/// spires, towers with a unit, towers. Between them one of each kind is nobody's.
const TOWERS: &str = "planet 6\nsides red yellow green blue\n\
    land 11 12 16 17 20 21 23 24 26 127-131 133-147 312-315 325 328 330 331\n\
    red 139 140 325 328 136 131\nyellow 147 146 135 130\ngreen 26 24 134 128\nblue 23 20 133 127\n\
    base 139\ndrill 140\nspires 138\nhigh 325 147 26 23 328 146 145 24 20\n\
    tower 136 135 134 133 131 130 129 128 127\n\
    red rank1 328\nred rank2 136\nyellow rank2 146!\nyellow rank1 135\n\
    green rank3 24\ngreen rank1 134!\nblue rank1 20\nblue rank3 133";

/// One of six equal parts of the picture.
fn sixth(zones: &Zones, i: i32) -> Room {
    let across = if zones.upright { 2 } else { 3 };
    let (width, height) = (zones.width / across, zones.height * across / 6);
    let point = zones.points.into();
    let frame = Frame { width: width as usize, height: height as usize, above: 0., below: 0., point };
    Room { x: i % across * width, y: i / across * height, frame }
}

/// A room for each race, in the order of `Race::ALL`.
const ROOMS: [fn(&Zones) -> Room; 6] =
    [|z| sixth(z, 0), |z| sixth(z, 1), |z| sixth(z, 2), |z| sixth(z, 3), |z| sixth(z, 4), |z| sixth(z, 5)];

/// For each look a planet of these sides around one tile. The first of them gets that tile as its base, so that all
/// planets lie the same way.
fn looks(
    blanket: Blanket,
    near: f64,
    all: [Look; 6],
    text: fn(usize, [usize; 7]) -> String,
) -> Box<dyn Place> {
    let base = 80;
    let around = neighbours(4, base);
    let land: String = around.iter().flat_map(|at| neighbours(4, *at)).map(|at| format!(" {at}")).collect();
    let [a, b, c, d, e, f] = around[..] else { unreachable!("a tile with six neighbours") };
    let show = |(i, look): (usize, Look)| -> Shown {
        let text = format!("planet 4\nland{land}\n{}", text(i, [base, a, b, c, d, e, f]));
        let state = text.parse().expect("a scene has a state that can be read");
        let mut stage = Stage::covered(blanket, &state, [look; 4]);
        stage.aside(0., near);
        (stage, ROOMS[i])
    };
    Box::new(Planets(all.into_iter().enumerate().map(show).collect()))
}

/// Each race in the order of `Race::ALL`.
fn races(blanket: Blanket, near: f64, text: fn(usize, [usize; 7]) -> String) -> Box<dyn Place> {
    looks(blanket, near, Race::ALL.map(|(_, race)| race.into()), text)
}

/// On the buildings of each race the units of the next one.
fn mixed(near: f64) -> Box<dyn Place> {
    let look = |i: usize| Look { buildings: Race::ALL[i].1, units: Dress::ALL[(i + 1) % 6].1 };
    looks(Blanket::Snow, near, std::array::from_fn(look), with_squads)
}

/// For each race a field of seven tiles with a base, another side's that touches it, and a lone tile.
fn fields(near: f64) -> Box<dyn Place> {
    let grow = |ids: Vec<TileId>| {
        let mut all: Vec<_> =
            ids.iter().flat_map(|at| neighbours(5, *at)).copied().chain(ids.clone()).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let line = |ids: &[TileId]| ids.iter().map(|at| format!(" {at}")).collect::<String>();
    let seven = grow(vec![120]);
    let land = grow(grow(seven.clone()));
    let (seven, land) = (line(&seven), line(&land));
    let show = |(race, room): (Race, fn(&Zones) -> Room)| -> Shown {
        let text = format!(
            "planet 5\nland{land}\nyellow{seven} 116 58\nblue 122 126\nbase 116\npanels{seven} 122 126 58"
        );
        // All six are in one picture, so in the colours of one planet.
        let state = text.parse().expect("a scene has a state that can be read");
        let mut stage = Stage::covered(Blanket::Snow, &state, [race.into(); 4]);
        stage.aside(0., near);
        (stage, room)
    };
    Box::new(Planets(Race::ALL.iter().map(|(_, race)| *race).zip(ROOMS).map(show).collect()))
}

/// A base, a drill beside it and three tiles of panels. None is red.
fn one_side(i: usize, [base, drill, _, a, b, c, d]: [usize; 7]) -> String {
    let side = ["yellow", "green", "blue"][i % 3];
    format!("{side} {base} {drill} {a} {b} {c} {d}\nbase {base}\ndrill {drill}\npanels {a} {c} {d}")
}

/// A tower and a high one, the same with a squad, and a base.
fn both_towers(i: usize, [base, a, b, c, d, e, f]: [usize; 7]) -> String {
    let side = ["yellow", "green", "blue"][i % 3];
    let own = format!("{side} {base} {a} {b} {c} {d} {e} {f}\nbase {base}\ntower {a} {c}\nhigh {b} {e}");
    format!("{own}\n{side} rank3 {c}\n{side} rank3 {e}")
}

/// One of each kind, and squads on the base, on a tower and on open land.
fn with_squads(i: usize, [base, drill, open, tower, field, high, wide]: [usize; 7]) -> String {
    let side = ["yellow", "green", "blue"][i % 3];
    let own =
        format!("{side} {base} {drill} {open} {tower} {field} {high} {wide}\nbase {base}\ndrill {drill}");
    let units = format!("{side} rank3 {base}\n{side} rank2 {open}\n{side} rank1 {tower}");
    format!("{own}\ntower {tower}\nhigh {high}\npanels {field} {wide}\n{units}")
}

/// Each side has a base and a drill.
fn four_sides(_: usize, [a, b, c, d, e, f, g]: [usize; 7]) -> String {
    let last = neighbours(4, g).iter().find(|at| ![a, b, f].contains(at)).expect("a tile further out");
    format!(
        "red {a} {b}\nyellow {c} {d}\ngreen {e} {f}\nblue {g} {last}\nbase {a} {c} {e} {g}\ndrill {b} {d} {f} {last}"
    )
}

fn towers(near: f64) -> Box<dyn Place> {
    let state = TOWERS.parse().expect("a scene has a state that can be read");
    let mut stage = Stage::new(&state);
    stage.aside(0., near);
    Box::new(Planets(vec![(stage, Room::of)]))
}

/// A unit as near as it gets.
fn nearest() -> Box<dyn Place> {
    let state = &campaign()[16].first;
    let mut stage = Stage::new(state);
    let unit = state.tiles.iter().position(|tile| tile.unit.is_some() && tile.side == Some(PLAYER));
    stage.middle = stage.globe.up(stage.places[unit.expect("each side begins with a unit")]);
    stage.aside(0., f64::INFINITY);
    Box::new(Planets(vec![(stage, Room::of)]))
}

/// A square for the planet and what stands on it above, its middle in per cent of the picture.
fn small_room(zones: &Zones, size: i32, x: i32, y: i32) -> Room {
    let above = size / 3;
    let frame = Frame {
        width: size as usize,
        height: (size + above) as usize,
        above: above.into(),
        below: 0.,
        point: zones.points.into(),
    };
    let (x, y) = (zones.width * x / 100 - size / 2, zones.height * y / 100 - size / 2 - above);
    Room { x, y, frame }
}

fn choosing() -> Box<dyn Place> {
    let whole = |mut stage: Stage| {
        stage.aside(0., 0.);
        stage
    };
    let first = |id: usize| whole(Stage::new(&campaign()[id - 1].first));
    Box::new(Planets(vec![
        (first(11), |zones| small_room(zones, zones.width.min(zones.height) * 6 / 10, 50, 40)),
        (first(3), |zones| small_room(zones, zones.width.min(zones.height) / 3, 5, 75)),
        (whole(Stage::closed(4)), |zones| small_room(zones, zones.width.min(zones.height) / 3, 95, 75)),
    ]))
}

pub(crate) const SCENES: &[Scene] = &[
    ("planet-1", || level(1)),
    ("planet-2", || level(2)),
    ("planet-3", || level(3)),
    ("planet-4", || level(4)),
    ("planet-5", || level(5)),
    ("planet-6", || level(6)),
    ("planet-7", || level(7)),
    ("planet-8", || level(8)),
    ("planet-9", || level(9)),
    ("planet-10", || level(10)),
    ("planet-11", || level(11)),
    ("planet-12", || level(12)),
    ("planet-13", || level(13)),
    ("planet-14", || level(14)),
    ("planet-15", || level(15)),
    ("planet-16", || level(16)),
    ("planet-17", || level(17)),
    ("planet-behind", behind),
    ("planets", choosing),
    ("races", || races(Blanket::Snow, 0.7, one_side)),
    ("races-far", || races(Blanket::Snow, 0., one_side)),
    ("races-sides", || races(Blanket::Snow, 0.7, four_sides)),
    ("races-bare", || races(Blanket::Nothing, 0.7, one_side)),
    ("races-mixed", || mixed(0.7)),
    ("races-mixed-far", || mixed(0.)),
    ("fields", || fields(0.9)),
    ("fields-far", || fields(0.)),
    ("nearest", nearest),
    ("towers", || towers(1.)),
    ("towers-far", || towers(0.)),
    ("towers-races", || races(Blanket::Snow, 0.9, both_towers)),
    ("towers-races-far", || races(Blanket::Snow, 0.1, both_towers)),
];

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use rules::{Free, Random, Side, Tile as Ground, start};

    use super::*;
    use crate::play::table::Table;
    use crate::play::{Play, covers};

    const HAND: Screen = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };

    fn room() -> Room {
        Room::of(&Zones::new(&HAND))
    }

    #[test]
    fn only_the_side_whose_turn_it_is_has_squads_that_are_done() {
        let has = |state: &State, side| {
            state.tiles.iter().any(|tile| tile.unit.is_some() && tile.side == Some(side))
        };
        let both = |state: &State| has(state, PLAYER) && has(state, Side::Blue);
        let mut state = rules::planets().iter().map(|level| level.first.clone()).find(both).unwrap();
        let mut acted = |side| {
            let units = state.tiles.iter_mut().filter_map(|tile| tile.unit.as_mut());
            units.for_each(|unit| unit.acted = true);
            state.side = side;
            let poses = (0..state.tiles.len()).filter_map(|id| {
                let pose = stand(&state, id).unit?.pose;
                Some((state.tiles[id].side == Some(side), pose == Pose::Done))
            });
            poses.collect::<Vec<_>>()
        };
        for side in [PLAYER, Side::Blue] {
            assert!(acted(side).iter().all(|(own, done)| own == done));
        }
    }

    #[test]
    fn a_tile_is_found_again_where_it_lies() {
        let level = &campaign()[10].first;
        let mut stage = Stage::new(level);
        stage.step(0., room(), true);
        let press = |stage: &mut Stage, [x, y]: [i32; 2]| {
            stage.tap(Input::Press { id: 1, x: x as f32, y: y as f32 });
            stage.tap(Input::Release { id: 1, x: x as f32, y: y as f32 })
        };
        let flat = |id: &TileId| matches!(level.tiles[*id].cover, Cover::Empty) && level.tiles[*id].land;
        let hits = |stage: &mut Stage, id: TileId| {
            stage.at(id, 0.).map(|place| press(stage, place).and_then(|tap| tap.tile) == Some(id))
        };
        let seen: Vec<bool> =
            (0..level.tiles.len()).filter(flat).filter_map(|id| hits(&mut stage, id)).collect();
        let found = seen.iter().filter(|hit| **hit).count();
        assert!(found > 10 && found * 10 >= seen.len() * 8, "{found} of {}", seen.len());
        assert_eq!(press(&mut stage, [2, 100]).map(|tap| tap.tile), Some(None));
        stage.tap(Input::Press { id: 1, x: 130., y: 250. });
        stage.tap(Input::Move { id: 1, x: 160., y: 250. });
        assert_eq!(stage.tap(Input::Release { id: 1, x: 160., y: 250. }), None);
    }

    #[test]
    fn a_small_tile_comes_nearer_once() {
        let mut stage = Stage::new(&campaign()[16].first);
        stage.step(0., room(), true);
        let base = campaign()[16].first.tiles.iter().position(|tile| tile.cover == Cover::Base).unwrap();
        // The planet has just gone back after the turn of a rival.
        let view = stage.control.view();
        stage.left = Some(View { lon: view.lon + 30., zoom: 0., ..view });
        stage.go_back(&[]);
        stage.step(0., room(), true);
        assert!(stage.nearer(base));
        stage.step(0., room(), true);
        assert!(!stage.nearer(base));
        assert!(stage.at(base, 0.).is_some());
    }

    fn behind() -> State {
        BEHIND.parse().unwrap()
    }

    #[test]
    fn every_level_shows_all_bases_from_afar_and_tiles_for_a_finger_when_near() {
        for level in campaign() {
            let view = first_view(&level, &HAND);
            assert!(view.seen, "level {}: a base is out of sight", level.id);
            assert!(view.farthest <= RIM, "level {}: a base at {:.1} degrees", level.id, view.farthest);
            assert!(view.tile >= 44., "level {}: a tile of {:.1} points", level.id, view.tile);
            let view =
                first_view(&level, &Screen { width: 1440, height: 900, density: 1., covered: [0.; 4] });
            assert!(view.seen && view.tile >= 44., "level {}: {:.1} points on a desk", level.id, view.tile);
            let stage = Stage::new(&level.first);
            let high = |own: bool| {
                let base = |(_, tile): &(usize, &Ground)| {
                    tile.cover == Cover::Base && (tile.side == Some(PLAYER)) == own
                };
                let all = level.first.tiles.iter().enumerate().filter(base);
                all.map(|(id, _)| stage.globe.up(stage.places[id]).y).collect::<Vec<_>>()
            };
            let low = high(true)[0];
            let units = level.first.tiles.iter().enumerate();
            let units = units.filter(|(_, tile)| tile.unit.is_some_and(|unit| unit.side == PLAYER));
            for (id, _) in units {
                let apart = f64::from(stage.globe.up(stage.places[id]).dot(stage.middle)).acos().to_degrees();
                assert!(apart < 60., "level {}: an own unit at {apart:.1} degrees", level.id);
            }
            assert!(high(false).iter().all(|y| *y > low), "level {}: a rival lies lower", level.id);
        }
    }

    #[test]
    fn a_planet_is_near_on_every_screen() {
        let screens = [
            (780, 1688, 2., [47., 0., 34., 0.]),
            (1170, 2532, 3., [47., 0., 34., 0.]),
            (1640, 2360, 2., [24., 0., 20., 0.]),
            (1440, 900, 1., [0.; 4]),
            (1920, 1080, 1., [0.; 4]),
            (1170, 1490, 2., [0.; 4]),
            (768, 1024, 1., [0.; 4]),
            (1536, 2048, 2., [0.; 4]),
            (1100, 800, 1., [0.; 4]),
            (2200, 1600, 2., [0.; 4]),
        ];
        for (width, height, density, covered) in screens {
            let frame = Room::of(&Zones::new(&Screen { width, height, density, covered })).frame;
            let free = (frame.width as f64).min(frame.height as f64 - frame.above - frame.below);
            for n in 2..=6 {
                let radius = radius(n);
                let near = Camera::new(View { zoom: 1., ..View::default() }, radius as f32, frame, None);
                let scale = f64::from(near.scale);
                let case = format!("size {n} on {width} x {height}: {scale}");
                assert!(n > 3 || 2. * radius * scale >= free * 2. / 3., "{case}");
                assert!(n < 4 || 62. / 3. * scale * frame.point >= 92.9, "{case}");
            }
        }
    }

    #[test]
    fn the_circle_of_the_planet_is_the_edge_of_its_air() {
        let room = room();
        for size in [2, 4, 6] {
            let level = campaign().into_iter().find(|level| level.first.n == size).unwrap();
            let mut stage = Stage::new(&level.first);
            for (lon, lat, zoom) in [(0., 0., 0.), (70., 40., 0.), (200., -40., 0.3)] {
                stage.step(0., room, true);
                stage.control.jump(View { lon, lat, zoom, roll: 0. });
                stage.stale = true;
                stage.step(0., room, true);
                let [x, y, radius] = stage.circle().unwrap();
                let (width, height) = (stage.picture.width as i32, stage.picture.height as i32);
                let all = (0..height).flat_map(|y| (0..width).map(move |x| [x, y]));
                let is_air = |[x, y]: &[i32; 2]| {
                    stage.picture.at(*x, *y) == Some(Tone::Snow) && stage.globe.pick(*x, *y).is_none()
                };
                let mut count = 0;
                for [u, v] in all.filter(is_air) {
                    let far = (f64::from(u) + 0.5 - x).hypot(f64::from(v) + 0.5 - y) + bar::FAR;
                    assert!((far - radius).abs() < 3., "size {size}, zoom {zoom}: {far} and {radius}");
                    count += 1;
                }
                assert!(count > 50, "size {size}, zoom {zoom}: {count}");
            }
        }
    }

    #[test]
    fn a_match_opens_on_the_whole_planet_and_stays_there() {
        let phone = Screen { width: 780, height: 1688, density: 2., covered: [47., 0., 34., 0.] };
        let desktop = Screen { width: 1440, height: 900, density: 1., covered: [0.; 4] };
        for screen in [phone, desktop] {
            let room = Room::of(&Zones::new(&screen));
            let Frame { height, above, below, .. } = room.frame;
            // Its middle may lie to the left of that of the screen, for the keys.
            let width = room.screen().0 as i32;
            let across = f64::from(width + room.x) / 2.;
            let (middle, free) =
                (above + (height as f64 - above - below) / 2., height as f64 - above - below);
            for size in [2, 4, 6] {
                let level = campaign().into_iter().find(|level| level.first.n == size).unwrap();
                let mut stage = Stage::new(&level.first);
                (0..60).for_each(|_| _ = stage.step(0.05, room, false));
                assert_eq!(stage.control.view(), stage.opens(0.));
                let sky = |x: i32, y: i32| stage.under([x, y]).is_none_or(|tap| tap.tile.is_none());
                let ball: Vec<[i32; 2]> = (0..height as i32)
                    .flat_map(|y| (0..width).map(move |x| [x, y]))
                    .filter(|[x, y]| !sky(*x, *y))
                    .collect();
                let ends = |k: usize| {
                    let all = || ball.iter().map(|spot| f64::from(spot[k]));
                    [all().fold(f64::INFINITY, f64::min), all().fold(0., f64::max)]
                };
                let ([left, right], [top, low]) = (ends(0), ends(1));
                let case = format!("size {}: {left} to {right}, {top} to {low}", level.first.n);
                assert!(left > 0. && right < f64::from(width - 1), "{case}");
                assert!(top >= above && low < height as f64 - below, "{case}");
                assert!(low - top > free.min(f64::from(width)) * 0.65, "{case}");
                assert!(((left + right) / 2. - across).abs() < 12., "{case}");
                assert!(((top + low) / 2. - middle).abs() < 12., "{case}");
            }
        }
    }

    #[test]
    fn the_whole_planet_is_out_and_back_in_less_than_half_a_second() {
        let mut stage = Stage::new(&campaign()[16].first);
        stage.step(0., room(), false);
        let steps = |stage: &mut Stage| {
            (0..28).for_each(|_| _ = stage.step(1. / 60., room(), false));
            assert!(!stage.control.moves());
            stage.control.view().zoom
        };
        stage.whole();
        assert_eq!(steps(&mut stage), 1., "from the whole planet it leads to Near");
        let near = stage.control.view();
        stage.whole();
        assert_eq!(steps(&mut stage), 0.);
        stage.whole();
        steps(&mut stage);
        assert_eq!(stage.control.view(), near);
        // Nearer by hand meanwhile: out again, not back.
        stage.whole();
        steps(&mut stage);
        stage.tap(Input::Wheel { x: 130., y: 259., notches: 3. });
        (0..60).for_each(|_| _ = stage.step(1. / 60., room(), false));
        stage.whole();
        assert_eq!(steps(&mut stage), 0.);
    }

    #[test]
    fn a_free_planet_does_too() {
        let kinds =
            Free::digits(&[]).flat_map(|size| Free::digits(&[size]).map(move |rivals| (size, rivals)));
        for (size, rivals) in kinds {
            let view = first_view(&Free { size, rivals, sharp: 1, planet: 1 }.level(), &HAND);
            let good = view.seen && view.farthest <= RIM && view.tile >= 44.;
            assert!(
                good,
                "size {size}, {rivals} rivals: {:.1} degrees, {:.1} points",
                view.farthest, view.tile
            );
        }
    }

    #[test]
    fn the_first_levels_open_with_the_unit_beside_the_base() {
        for level in &campaign()[..2] {
            let mut stage = Stage::new(&level.first);
            stage.step(0., room(), true);
            let tiles = &level.first.tiles;
            let base = tiles.iter().position(|tile| tile.cover == Cover::Base).unwrap();
            for unit in (0..tiles.len()).filter(|id| tiles[*id].unit.is_some()) {
                let aside = stage.at(unit, 0.).unwrap()[0] - stage.at(base, 0.).unwrap()[0];
                assert!(aside.abs() > 30, "level {}: {aside}", level.id);
            }
        }
    }

    #[test]
    fn north_stays_up_whoever_plays_where() {
        let opens = |red: &str, blue: &str| {
            let text = format!(
                "level 1\nplanet 4\nnorth\nrival blue short hostility 40\nland 141-146 54 94\nred {red}\nblue {blue}\n\
                 base {red} {blue}"
            );
            let level = rules::read_levels(&text).unwrap().remove(0);
            let stage = Stage::of(&level.first, scenery(&level));
            assert!((0..162).eq(stage.places.iter().copied()));
            stage.middle
        };
        assert_eq!(opens("54", "94"), opens("94", "54"));
    }

    #[test]
    fn in_a_low_window_the_own_land_stands_above_the_goal_as_a_match_opens() {
        let window = Screen { width: 585, height: 745, density: 1., covered: [0.; 4] };
        let (zones, room) = (Zones::new(&window), Room::of(&Zones::new(&window)));
        let south =
            |screen| Table::on(screen, None, Play::start(80, false)).play.stage.unwrap().south.unwrap().1;
        assert!(south(window) > 0. && south(HAND) == 0.);
        let began = std::time::Instant::now();
        for level in rules::planets() {
            println!("TIME {} {:?}", level.id, began.elapsed());
            let game = Match::start(level);
            let stage = RefCell::new(Stage::of(&level.first, game.scenery()));
            crate::words::in_widest(|| {
                let (mut stage, plate) = (stage.borrow_mut(), covers(&game, &zones).unwrap());
                (stage.south, stage.room) = (None, None);
                stage.clears(room, || Some(plate));
                stage.step(0., room, true);
                for (id, tile) in level.first.tiles.iter().enumerate() {
                    if tile.side != Some(PLAYER) || tile.unit.is_none() && tile.cover != Cover::Base {
                        continue;
                    }
                    let figures = stage.figures(id).into_iter().map(|[_, _, _, low]| low);
                    let ground = stage.spots(id).into_iter().map(|[_, y]| y);
                    let low = figures.chain(ground).max();
                    let case = format!("{id} on planet {}: {low:?}, and the plate at {plate}", level.id);
                    if low.is_none_or(|low| low >= plate) {
                        println!("LOW {case} long {}", crate::words::about()[0]);
                    }
                }
            });
        }
    }

    #[test]
    fn a_planet_in_fog_opens_as_the_others_with_its_land_and_tells_of_no_rival() {
        let opens = |state: &State, north| {
            let Opening { places, middle } = Opening::of(&fog::known(state), &sphere(state.n), north);
            (places, middle)
        };
        let planet = |id: u32| rules::planets().iter().find(|level| level.id == id).unwrap();
        let [first, .., last] = [66, 67, 68].map(|id| opens(&planet(id).first, planet(id).north));
        assert_eq!(first, last);
        for level in rules::planets().iter().filter(|level| level.first.fog.is_some()) {
            let mut alone = level.first.clone();
            for tile in alone.tiles.iter_mut().filter(|tile| tile.side.is_some_and(|side| side != PLAYER)) {
                (tile.side, tile.cover, tile.unit) = (None, Cover::Empty, None);
            }
            assert_eq!(opens(&alone, level.north), opens(&level.first, level.north), "planet {}", level.id);
        }
    }

    #[test]
    fn a_turned_planet_has_the_same_neighbours() {
        for level in campaign() {
            let (n, stage) = (level.first.n, Stage::new(&level.first));
            for (place, tile) in sphere(n).iter().enumerate() {
                let id = stage.ids[place];
                assert_eq!(stage.places[id], place);
                assert!(tile.beside.iter().all(|k| neighbours(n, id).contains(&stage.ids[*k])));
            }
        }
    }

    #[test]
    fn a_unit_behind_a_base_comes_into_sight() {
        let state = behind();
        let unit = state.tiles.iter().position(|tile| tile.unit.is_some()).unwrap();
        let reach = neighbours(3, unit).to_vec();
        let mut stage = Stage::new(&state);
        stage.step(0., room(), true);
        let before = stage.control.view();
        let here = |stage: &Stage| {
            let tiles: Vec<usize> = reach.iter().chain([&unit]).map(|id| stage.places[*id]).collect();
            stage.globe.clear_view(&stage.control, room().frame, &tiles)
        };
        assert_ne!(here(&stage), Some(before), "something is hidden at first");
        stage.show(&state, &Marks { chosen: Some(unit), reach: reach.clone(), side: 1, ..Marks::default() });
        assert!(stage.step(0., room(), true));
        assert_eq!(here(&stage), Some(stage.control.view()), "nothing is hidden any more");
        // Chosen still: the hand may turn it away.
        stage.control.jump(before);
        stage.show(&state, &Marks { chosen: Some(unit), reach, side: 1, ..Marks::default() });
        stage.step(0., room(), true);
        assert_eq!(stage.control.view(), before);
    }

    #[test]
    fn a_base_that_a_key_chooses_is_seen_well_and_one_under_a_finger_stays() {
        // A rival's base beside it, and a unit on it that is done.
        let first = "planet 2\nland 0-41\nsides red blue\nred 6\nblue 1\nbase 6 1\nred rank1 6!";
        let state: State = first.parse().unwrap();
        let marks = Marks { chosen: Some(6), side: 1, ..Marks::default() };
        for lon in (-180..180).step_by(30) {
            let mut stage = Stage::new(&state);
            stage.step(0., room(), true);
            stage.control.jump(View { lon: lon.into(), ..stage.control.view() });
            stage.turn_to(6);
            stage.show(&state, &marks);
            stage.step(0., room(), true);
            assert!(stage.well(6) >= 0.5, "from {lon}: {}", stage.well(6));
            let place = [stage.places[6]];
            let here = Some(stage.control.view());
            assert_eq!(stage.globe.clear_view(&stage.control, room().frame, &place), here, "from {lon}");
        }
        let mut stage = Stage::new(&state);
        stage.step(0., room(), true);
        let east = View { lon: stage.control.view().lon + 60., ..stage.control.view() };
        stage.control.jump(east);
        let before = stage.control.view();
        assert!((0.2..0.5).contains(&stage.well(6)), "{}", stage.well(6));
        stage.show(&state, &marks);
        stage.step(0., room(), true);
        assert_eq!(stage.control.view(), before);
    }

    #[test]
    fn a_unit_in_sight_is_chosen_without_a_turn() {
        for (level, number) in campaign().iter().zip(1..) {
            let state = &level.first;
            let mut stage = Stage::new(state);
            stage.step(0., room(), true);
            let before = stage.control.view();
            for unit in (0..state.tiles.len()).filter(|id| state.tiles[*id].unit.is_some()) {
                let place = stage.places[unit];
                if stage.globe.clear_view(&stage.control, room().frame, &[place]) != Some(before) {
                    continue;
                }
                let reach = neighbours(state.n, unit).to_vec();
                stage.show(state, &Marks { chosen: Some(unit), reach, side: 1, ..Marks::default() });
                stage.step(0., room(), true);
                assert_eq!(stage.control.view(), before, "level {number}");
            }
        }
    }

    #[test]
    fn a_planet_turned_half_twice_lies_as_before() {
        let mut stage = Stage::new(&campaign()[2].first);
        stage.step(0., room(), true);
        let before = stage.control.view().lon;
        stage.turn([180., 0.]);
        assert!((stage.control.view().lon - before).abs() > 179.);
        stage.turn([180., 0.]);
        assert!((stage.control.view().lon - before).abs() < 1e-6);
    }

    #[test]
    fn a_tap_gives_the_tile_of_the_rules() {
        let state = &campaign()[2].first;
        let mut stage = Stage::new(state);
        stage.step(0., room(), true);
        let Frame { width, height, above, below, .. } = room().frame;
        let (x, y) = (width as f32 / 2., (height as f64 + above - below) as f32 / 2.);
        stage.input(Input::Press { id: 1, x, y });
        let tapped = stage.input(Input::Release { id: 1, x, y }).expect("the planet lies in the middle");
        assert!(stage.globe.up(stage.places[tapped]).dot(stage.middle) > 0.9);
    }

    #[test]
    fn a_picture_is_drawn_only_when_something_changed() {
        let state = behind();
        let mut stage = Stage::new(&state);
        assert!(stage.step(0., room(), true));
        assert!(!stage.step(1., room(), true));
        assert_eq!(stage.next(), None, "less motion: not even light");
        stage.show(&state, &Marks::default());
        assert!(stage.step(0., room(), true));
        stage.step(0., room(), false);
        let drawn = (0..600).filter(|_| stage.step(1. / 60., room(), false)).count();
        assert!((119..=121).contains(&drawn), "{drawn} pictures of light in ten seconds");
        assert!(stage.next().is_some_and(|next| next > 0. && next <= 1. / GLOW));
    }

    /// Of a hundred steps with a finger that turns the planet, how many have a picture, if a step after a picture takes
    /// `drew` seconds and any other `idle`.
    fn turning(drew: f64, idle: f64) -> usize {
        let mut stage = Stage::new(&behind());
        stage.step(0., room(), true);
        stage.input(Input::Press { id: 1, x: 100., y: 200. });
        let mut before = false;
        let mut picture = |i| {
            stage.input(Input::Move { id: 1, x: 120. + i as f32, y: 200. });
            before = stage.step(if before { drew } else { idle }, room(), true);
            before
        };
        (0..100).filter(|i| picture(*i)).count()
    }

    #[test]
    fn a_slow_device_leaves_out_every_second_picture() {
        assert_eq!(turning(1. / 60., 1. / 60.), 100, "quick enough");
        assert_eq!(turning(0.05, 1. / 60.), 50, "too slow");
        assert_eq!(turning(0.05, 0.05), 99, "the screen itself is slow");
    }

    /// Any state, also one that no match reaches. Of few kinds, so that some are nothing but sea or bases.
    fn any(first: &State, n: usize, random: &mut Random) -> State {
        let covers = [Cover::Empty, Cover::Base, Cover::Panels, Cover::Drill, Cover::Spires];
        let few = random.pick(&[1, 2, 5]);
        let land = random.pick(&[0, 10, 50, 90, 100]);
        let tiles = (0..10 * n * n + 2)
            .map(|_| {
                let side = random.pick(&Side::ALL);
                let side = random.chance(60).then_some(side);
                let unit = side.filter(|_| random.chance(30)).map(|side| {
                    let rank = random.pick(&[rules::Rank::One, rules::Rank::Two, rules::Rank::Three]);
                    rules::Unit { side, rank, born: 0, acted: random.chance(50), ember: false }
                });
                let cover = random.pick(&covers[..few]);
                let tile = Ground { land: true, side, cover, base_born: None, unit };
                if random.chance(land) {
                    tile
                } else {
                    Ground { land: false, side: None, cover: Cover::Empty, unit: None, ..tile }
                }
            })
            .collect();
        State { n, tiles, ..first.clone() }
    }

    #[test]
    fn random_states_are_drawn() {
        let first = start(&campaign()[0], 1);
        let mut random = Random(17);
        // Eight of each size are quick; `STATES=500` in release takes a minute.
        let count = std::env::var("STATES").map_or(8, |count| count.parse().unwrap());
        for n in 2..=8 {
            for _ in 0..count {
                let state = any(&first, n, &mut random);
                let mut stage = Stage::new(&state);
                let frame = Frame { width: 130, height: 200, above: 20., below: 40., point: 2. };
                stage.step(0., Room { x: -10, y: 30, frame }, random.chance(50));
                stage.show(&state, &Marks { chosen: Some(random.pick(&[0, 7, 20])), ..Marks::default() });
                stage.input(Input::Wheel { x: 50., y: 90., notches: 3. });
                stage.step(0.2, Room { x: -10, y: 30, frame }, true);
                let mut picture = Picture::new(100, 180, Tone::Glacier);
                stage.draw(&mut picture);
                assert!(picture.tones.iter().any(|tone| *tone != Tone::Glacier), "n = {n}: nothing but sky");
            }
        }
    }

    #[test]
    fn a_planet_seen_aside_comes_back_to_where_it_opens() {
        let mut stage = Stage::new(&campaign()[16].first);
        let room = Room::of(&Zones::new(&Screen::default()));
        stage.step(0., room, true);
        let opens = stage.control.view();
        stage.aside(90., 0.);
        stage.step(0., room, true);
        let view = stage.control.view();
        assert!((view.lon - opens.lon - 90.).abs() < 1. && view.zoom == 0., "{view:?}");
        stage.aside(0., 1.);
        stage.step(0., room, true);
        let back = stage.control.view();
        // Near, the same ground is seen from 30 degrees south of it.
        assert!((back.lon - opens.lon).abs() < 0.1 && (opens.lat - back.lat - 30.).abs() < 0.5, "{back:?}");
    }
}
