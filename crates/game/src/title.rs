//! The name over the planet that comes next, in the night, and the first start.

use kit::key::{ALONE, Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone, motion};
use rules::planets;

use crate::free::{Finger, NEARER, eased, inside, nearer};
use crate::map::{self, Map};
use crate::near::{self, Near};
use crate::place::{Frame, Go, Main, Place, Row, Shared, amid, places};
use crate::play::hud::Zones;
use crate::play::stage::Stage;
use crate::scenes::Scene;
use crate::space::{Camera, disc, draw_stars};
use crate::trails::Trails;
use crate::words::word;
use crate::{Control, Input, Key, Sound};

const NAME: [&str; 8] = ["K", "R", "A", "T", "E", "R", "O", "N"];
/// Of the name in big letters, and between two of them.
const WIDTH: i32 = 110;
const GAP: i32 = 2;
/// The rows of a big letter where a capital begins and ends.
const CAPITAL: [i32; 2] = [4, 22];
/// The next letter begins to fall so many milliseconds later.
const NEXT: f64 = 70.;
/// Milliseconds until all letters stand.
const FALLEN: f64 = 7. * NEXT + 160.;
/// Milliseconds until the very first start goes on by itself.
const FIRST: f64 = 1500.;
/// Milliseconds until the planet lies where the map has it.
const AWAY: f64 = 400.;
/// So many trails, and pictures a second while nothing but they and the planet move.
const TRAILS: usize = 84;
const BEAT: f64 = 24.;
/// Degrees the planet still has to turn when it comes.
const COMES: f64 = -40.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Guide,
    Free,
    Week,
    Play,
}

pub(crate) struct Title {
    stage: Stage,
    /// How far it has turned.
    near: Near,
    /// The place of its planet on the map.
    map: Map,
    /// The campaign is done: twice as many trails.
    done: bool,
    /// Free play was given, and the weekly planet with it.
    free: bool,
    /// Where the star leads.
    to: Go,
    /// Milliseconds since it stands here, and since it began to leave.
    time: f64,
    leaves: Option<f64>,
    /// Seconds the sky has turned, and until it is drawn again.
    sky: f64,
    rest: f64,
    finger: Option<Finger>,
    /// Under the pointer, and with the focus of the keys.
    over: Option<Item>,
    focus: Option<Item>,
    /// `Shared::came` when it began.
    came: u32,
    go: Option<Go>,
}

/// Where name and planet stand.
struct Laid {
    /// Left, top, and how many pixels one of a letter has.
    name: [i32; 3],
    middle: [i32; 2],
    radius: f64,
}

/// The game starts with the title, but a match that was left goes on at once.
pub(crate) fn start(shared: &Shared) -> Go {
    if shared.save.playing.is_some() { Go::Left } else { Go::Title }
}

impl Title {
    /// With the planet that comes next. Nothing is won: the first start.
    pub fn new(shared: &Shared) -> Self {
        let first = !planets().iter().any(|planet| shared.save.has_won(planet));
        let to = if first { Go::Play { level: planets()[0].id, hard: false } } else { Go::Near };
        let map = Map::new(shared);
        let given = shared.save.given();
        let mut near = Near::default();
        if !first && !shared.still {
            near.comes(None, COMES);
        }
        Self {
            stage: map.stage(),
            near,
            map,
            done: given.contains(&"end"),
            free: given.contains(&"free"),
            to,
            time: 0.,
            leaves: None,
            sky: 0.,
            rest: 0.,
            finger: None,
            over: None,
            focus: None,
            came: shared.came,
            go: None,
        }
    }

    /// It goes on by itself, so it has no keys.
    fn is_first(&self) -> bool {
        self.to != Go::Near
    }

    /// The star is the last one.
    fn keys(&self, zones: &Zones) -> Vec<(Item, Cap<'static>, [i32; 4])> {
        if self.is_first() {
            return Vec::new();
        }
        let room = if self.free && zones.upright { 0 } else { ALONE };
        let key = |sign, word| Cap { sign, word, room, ms: self.sky * 1000., ..Cap::default() };
        // There is room for two. The guide stands in every pause too.
        let mut keys = match self.free {
            true => vec![
                (Item::Free, key("free", word!("key.free"))),
                (Item::Week, key("week", word!("key.week"))),
            ],
            false => vec![(Item::Guide, key("guide", word!("key.guide")))],
        };
        keys.push((Item::Play, Cap { form: Form::Star, state: State::Next, ..key("", word!("key.play")) }));
        let mut main = places(zones, Main::Outside(keys.len() as i32), Row::None, &Told::default()).main;
        if let ([left, right, star], true) = (&mut main[..], zones.upright) {
            amid(star, [(left, keys[0].1.word), (right, keys[1].1.word)], zones.width);
        }
        keys.into_iter().zip(main).map(|((item, key), place)| (item, key, place)).collect()
    }

    /// What is not a key is the star.
    fn under(&self, zones: &Zones, spot: (i32, i32)) -> Item {
        let key = self.keys(zones).into_iter().find(|(.., place)| inside(*place, spot));
        key.map_or(Item::Play, |(item, ..)| item)
    }

    fn tap(&mut self, item: Item, shared: &mut Shared) {
        shared.output.sounds.push(Sound::Tap);
        match item {
            Item::Guide => self.go = Some(Go::Guide(None)),
            Item::Free => self.go = Some(Go::Free),
            Item::Week => self.go = Some(Go::Week),
            Item::Play => self.leaves = Some(0.),
        }
    }

    fn key(&mut self, key: Key, shared: &mut Shared) {
        let items: Vec<Item> =
            self.keys(&Zones::new(&shared.screen)).iter().map(|(item, ..)| *item).collect();
        let now = items.iter().position(|item| Some(*item) == self.focus);
        let go = |way: usize| items.get(now.map_or(0, |now| (now + way) % items.len())).copied();
        match key {
            Key::Accept => self.tap(self.focus.unwrap_or(Item::Play), shared),
            Key::Next | Key::Right | Key::Down => self.focus = go(1),
            Key::Left | Key::Up => self.focus = go(items.len().max(1) - 1),
            _ => {}
        }
    }

    /// The letters fall from above the screen, and go back there.
    fn draw_name(&self, picture: &mut Picture, [left, top, large]: [i32; 3], still: bool) {
        let time = if still { f64::MAX } else { self.time };
        let way = top + CAPITAL[1] * large + 2;
        let mut x = left;
        for (i, name) in NAME.into_iter().enumerate() {
            let letter = Sheet::LettersBig.sprite(name).expect("the file has this letter");
            let fallen = match self.leaves {
                Some(ms) => motion::sink(ms, way),
                None => motion::rise(time - i as f64 * NEXT, way),
            };
            let y = top + fallen - way;
            for (rim, tone) in [(1, Tone::Night), (0, Tone::Snow)] {
                let size = large + 2 * rim;
                for pixel in 0..letter.width * letter.height {
                    let (across, down) = (pixel % letter.width, pixel / letter.width);
                    if letter.tone(across, down, Paint::default()).is_some() {
                        picture.fill(x + across * large - rim, y + down * large - rim, size, size, tone);
                    }
                }
            }
            x += (letter.width + GAP) * large;
        }
    }

    /// The sky, and the planet somewhere on its way.
    fn draw_planet(&mut self, picture: &mut Picture, zones: &Zones, laid: &Laid) {
        let part = self.leaves.map_or(0., |ms| (ms / AWAY).min(1.));
        let part = part * part * (3. - 2. * part);
        let corner = f64::from(zones.width).hypot(zones.height.into());
        let [x, y] = laid.middle;
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.sky);
        let trails = Trails {
            middle: laid.middle.map(f64::from),
            radius: laid.radius + 26.,
            many: if self.done { 2 * TRAILS } else { TRAILS },
            seconds: self.sky,
            // The map has none.
            within: if self.is_first() { corner } else { corner * (1. - part) },
            ..Trails::default()
        };
        trails.draw(picture);
        let size = near::size(laid.radius);
        let square = near::square([x - size / 2, y - size / 2, size], zones);
        if let (true, Some(ms)) = (self.is_first(), self.leaves) {
            // Day comes from the planet, as on the map.
            disc(picture, laid.middle, eased(ms) * corner, self.stage.sky());
            return nearer(&mut self.stage, picture, zones, square, ms);
        }
        // Not so exact that each picture is another one.
        let east = (self.near.turned * (1. - part) * 2.).round() / 2.;
        self.stage.aside(east, 0.);
        self.stage.step(0., near::between(square, self.map.rests(zones), part), true);
        self.stage.draw_over(picture);
    }

    fn draw(&mut self, picture: &mut Picture, zones: &Zones, still: bool) {
        let laid = Laid::new(zones);
        self.draw_planet(picture, zones, &laid);
        self.draw_name(picture, laid.name, still);
        if self.leaves.is_some() {
            return;
        }
        let held = self.finger.as_ref().filter(|finger| !finger.drags);
        let held = held.map(|finger| self.under(zones, finger.from));
        for (i, (item, key, place)) in self.keys(zones).into_iter().rev().enumerate() {
            let touch = match Some(item) {
                item if item == held => Touch::Pressed,
                item if item == self.focus => Touch::Focus,
                item if item == self.over => Touch::Over,
                _ => Touch::None,
            };
            let ms = if still { f64::MAX } else { self.time - i as f64 * motion::FLAP_NEXT };
            Cap { touch, ..key }.appear(picture, place, ms);
        }
    }
}

impl Laid {
    fn new(zones: &Zones) -> Self {
        let Zones { width, height, upright, .. } = *zones;
        // Lying the keys stand at the right.
        let room = if upright { width } else { width - 100 };
        let large = ((room - 24) / WIDTH).min(if upright { 9 } else { height / 90 }).max(1);
        let top = if upright { (height * 13 / 100).max(zones.top) } else { height * 7 / 100 };
        let [_, star, ..] = places(zones, Main::Outside(1), Row::None, &Told::default()).main[0];
        let (low, tall) = (f64::from(star - 6), f64::from(height));
        let (y, radius) = if upright {
            let free = low - f64::from(top + CAPITAL[1] * large);
            let radius = (f64::from(width) * 0.46).min(tall * 0.34).min(free / 1.9);
            ((tall * 0.56).min(low - radius * 0.95), radius)
        } else {
            (tall * 0.6, tall * 0.34)
        };
        Self { name: [(room - WIDTH * large) / 2, top, large], middle: [room / 2, y.round() as i32], radius }
    }
}

impl Place for Title {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        if self.leaves.is_some() {
            return;
        }
        let zones = Zones::new(&shared.screen);
        match input {
            Input::Press { id, x, y } if self.finger.is_none() => {
                (self.focus, self.over) = (None, None);
                self.finger = Some(Finger { id, from: zones.pixel(x, y), drags: false });
            }
            Input::Move { id, x, y } => {
                if let Some(finger) = self.finger.as_mut().filter(|finger| finger.id == id) {
                    finger.go(zones.pixel(x, y), &zones);
                }
            }
            Input::Release { id, .. } | Input::Cancel { id } => {
                let Some(finger) = self.finger.take_if(|finger| finger.id == id) else { return };
                if !finger.drags && matches!(input, Input::Release { .. }) {
                    self.tap(self.under(&zones, finger.from), shared);
                }
            }
            Input::Hover { x, y } => {
                let spot = zones.pixel(x, y);
                let key = self.keys(&zones).into_iter().find(|(.., place)| inside(*place, spot));
                self.over = key.map(|(item, ..)| item);
            }
            Input::Key(key) => self.key(key, shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        if self.came != shared.came && self.leaves.is_none() {
            // Another planet comes next, and it is no first start any more.
            *self = Self { time: self.time, sky: self.sky, ..Self::new(shared) };
        }
        let (zones, still) = (Zones::new(&shared.screen), shared.still);
        let before = self.time;
        self.time += seconds * 1000.;
        let first = self.is_first();
        let long = if first { NEARER } else { AWAY };
        match &mut self.leaves {
            Some(ms) => *ms += seconds * 1000.,
            None if first && self.time >= FIRST => self.leaves = Some(0.),
            None => {}
        }
        if still && self.leaves.is_some() {
            self.leaves = Some(long);
        }
        if !still {
            self.sky += seconds;
            self.rest -= seconds;
        }
        let comes = !first && self.leaves.is_none() && self.near.step(seconds, still);
        let moves = self.leaves.is_some() || !still && (before < FALLEN || comes);
        let fresh = shared.stale || moves || !still && self.rest <= 0.;
        if fresh {
            self.draw(picture, &zones, still);
            self.rest = 1. / BEAT;
        }
        let first = first.then_some((FIRST - self.time).max(0.) / 1000.);
        let sky = (!still).then_some(self.rest.max(0.001));
        let next = if moves { Some(0.) } else { [sky, first].into_iter().flatten().reduce(f64::min) };
        let gone = self.leaves.is_some_and(|ms| ms >= long).then_some(self.to);
        Frame { fresh, next, go: gone.or(self.go.take()) }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let zones = Zones::new(&shared.screen);
        if self.is_first() {
            let place = [0, 0, zones.width, zones.height];
            return vec![Control { name: word!("key.play").into(), place, on: true }];
        }
        let control = |(_, key, place): (Item, Cap, _)| Control { name: key.word.into(), place, on: true };
        self.keys(&zones).into_iter().map(control).collect()
    }
}

/// So many planets are won, all letters stand and the planet has turned a little.
fn scene(won: usize) -> Box<dyn Place> {
    let mut title = Title::new(&map::shown(won, 0));
    title.near.turned = -20.;
    Box::new(Title { time: FALLEN, ..title })
}

pub(crate) const SCENES: &[Scene] = &[("title", || scene(3)), ("title-done", || scene(planets().len()))];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::play::stage::Room;

    const FRAME: f64 = 1. / 60.;

    fn begin(saved: &str) -> (Shared, Title, Picture) {
        let mut shared = Shared::new(Some(saved));
        shared.screen = Screen { width: 1170, height: 2532, density: 3., covered: [47., 0., 34., 0.] };
        let (title, picture) = (Title::new(&shared), shared.screen.picture());
        (shared, title, picture)
    }

    /// Seconds until it goes on, and where.
    fn wait((shared, title, picture): &mut (Shared, Title, Picture), most: f64) -> Option<(f64, Go)> {
        (0..(most / FRAME) as u32).find_map(|i| {
            let go = title.frame(shared, FRAME, picture).go;
            go.map(|go| (f64::from(i) * FRAME, go))
        })
    }

    fn won() -> String {
        format!("won 31\n{}.\n", planets()[0].first)
    }

    #[test]
    fn the_first_start_leads_to_stolpen_by_itself() {
        let mut first = begin("");
        assert_eq!(start(&first.0), Go::Title);
        let (seconds, go) = wait(&mut first, 3.).unwrap();
        assert_eq!(go, Go::Play { level: 31, hard: false });
        assert!((1.5..2.5).contains(&seconds), "{seconds}");
        // The match begins with a new stage: nothing may jump.
        let (shared, _, picture) = first;
        let mut stage = Stage::new(&planets()[0].first);
        stage.step(0., Room::of(&Zones::new(&shared.screen)), false);
        let mut opened = shared.screen.picture();
        stage.draw(&mut opened);
        let differ = picture.tones.iter().zip(&opened.tones).filter(|(a, b)| a != b).count();
        assert!(differ < picture.tones.len() / 100, "{differ} pixels");
    }

    #[test]
    fn a_later_start_waits_for_a_tap() {
        let mut later = begin(&won());
        assert_eq!(wait(&mut later, 5.), None);
        later.1.input(&mut later.0, Input::Press { id: 0, x: 9., y: 9. });
        later.1.input(&mut later.0, Input::Release { id: 0, x: 9., y: 9. });
        assert_eq!(wait(&mut later, 1.).unwrap().1, Go::Near);
    }

    #[test]
    fn its_keys_lead_to_the_guide_then_to_free_play_and_the_weekly_planet() {
        let (mut shared, mut title, mut picture) = begin(&won());
        for (free, control, go) in [(false, 0, Go::Guide(None)), (true, 0, Go::Free), (true, 1, Go::Week)] {
            title.free = free;
            assert_eq!(title.controls(&shared).len(), 2 + usize::from(free));
            title.press(&mut shared, control);
            assert_eq!(title.frame(&mut shared, FRAME, &mut picture).go, Some(go));
        }
        assert_eq!(title.frame(&mut shared, FRAME, &mut picture).go, None);
    }

    #[test]
    fn nothing_moves_with_less_motion() {
        let (mut shared, mut title, mut picture) = begin(&won());
        shared.still = true;
        title.frame(&mut shared, FRAME, &mut picture);
        let before = picture.tones.clone();
        let frame = title.frame(&mut shared, 1., &mut picture);
        assert!(picture.tones == before && frame.next.is_none());
    }

    #[test]
    fn a_match_that_was_left_goes_on_at_once() {
        assert_eq!(start(&begin("match 1\nend\n.\n").0), Go::Left);
    }
}
