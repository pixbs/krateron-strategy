//! What the map, the title and the screen of free play share: how a planet without a name looks, its number, and the way
//! of a planet into its match.

use kit::{Picture, Tone};
use planet::Home;
use planet::build::world::{Dress, Look, Looks, Race};
use rules::{FREE, Free, Level, Random};

use crate::match_::{PLAYER, Scenery};
use crate::near;
use crate::play::hud::Zones;
use crate::play::stage::{Room, Stage};
use crate::space::Camera;

/// Digits of a number.
pub(crate) const LONG: usize = 7;
/// The parts of free play, by the words of the planets that give them: `Level::gives`.
pub(crate) const PARTS: [&str; 4] = ["free", "size6", "rivals3", "sharp3"];
/// Radius of a planet that is seen whole, as a part of the square it lies in.
pub(crate) const RADIUS: f64 = 0.46;
/// Milliseconds until the chosen planet lies as the match opens.
pub(crate) const NEARER: f64 = 600.;
/// Points a finger may move and it is still a tap.
const SLACK: f32 = 8.;

/// How a planet and its sides look: as its file says. In free play and on the weekly planet every rival has a race of his
/// own, by the number of the planet, and stands on ice as long as no other planet is chosen: `Save::home`. Red is basalt here,
/// or in the house his planet gives him: `Scenery::with` adds what he has chosen.
pub(crate) fn scenery(level: &Level) -> Scenery {
    let mut looks = Looks::default();
    for (side, [buildings, units]) in &level.races {
        let look = || Some(Look { buildings: Race::named(buildings)?, units: Dress::named(units)? });
        looks[*side as usize] = look().expect("a test reads the races of all planets");
    }
    if level.id >= FREE {
        let mut left: Vec<Race> = Race::ALL[1..].iter().map(|(_, race)| *race).collect();
        let mut random = Random(level.id as i32);
        for rival in &level.rivals {
            let race = random.pick(&left);
            left.retain(|other| *other != race);
            looks[rival.side as usize] = race.into();
        }
        return Scenery { looks, ..Scenery::default() };
    }
    let home = Home::of(&looks[PLAYER as usize + 1..]);
    let home = home.told(level.ground.as_deref(), level.colours.as_deref());
    let home = home.unwrap_or_else(|why| panic!("planet {}: {why}", level.id));
    Scenery { looks, home, north: level.north }
}

/// A planet that is painted once and kept.
pub(crate) struct Shot {
    /// What stands out above its square.
    above: i32,
    pub picture: Picture,
    sky: Vec<bool>,
}

pub(crate) struct Finger {
    pub id: u32,
    /// Where it came down.
    pub from: (i32, i32),
    /// It is no tap any more.
    pub drags: bool,
}

impl Finger {
    pub fn go(&mut self, (x, y): (i32, i32), zones: &Zones) {
        let far = (x - self.from.0).abs().max((y - self.from.1).abs());
        self.drags |= far as f32 * zones.points > SLACK;
    }
}

/// How much of the way to the match is done after so many milliseconds.
pub(crate) fn eased(ms: f64) -> f64 {
    let part = (ms / NEARER).min(1.);
    part * part * (3. - 2. * part)
}

/// The planet on its way from a place to where the match opens, `ms` after play was tapped.
pub(crate) fn nearer(stage: &mut Stage, picture: &mut Picture, zones: &Zones, from: Room, ms: f64) {
    stage.step(0., near::between(from, Room::of(zones), eased(ms)), true);
    stage.draw_over(picture);
}

impl Shot {
    pub fn take(stage: &mut Stage, room: Room) -> Shot {
        stage.step(0., room, true);
        let mut picture = Picture::new(room.frame.width, room.frame.height, Tone::Glacier);
        stage.draw(&mut picture);
        let sky = sky(&picture, stage);
        Shot { above: room.frame.above as i32, picture, sky }
    }

    /// `x`, `y`: of the square. All of the picture takes the colours of this planet.
    pub fn draw(&self, picture: &mut Picture, x: i32, y: i32) {
        picture.palette = self.picture.palette;
        for (i, tone) in self.picture.tones.iter().enumerate().filter(|(i, _)| !self.sky[*i]) {
            let (across, down) = ((i % self.picture.width) as i32, (i / self.picture.width) as i32);
            picture.set(x + across, y - self.above + down, *tone);
        }
    }
}

/// Which pixels are the sky around a planet: all of its tone, and its clouds, that lead to the edge.
fn sky(picture: &Picture, stage: &Stage) -> Vec<bool> {
    let (wide, high) = (picture.width, picture.height);
    let mut sky = vec![false; wide * high];
    let edge =
        |i: &usize| i.is_multiple_of(wide) || i % wide == wide - 1 || i / wide == 0 || i / wide == high - 1;
    let mut open: Vec<usize> = (0..sky.len()).filter(edge).collect();
    while let Some(i) = open.pop() {
        let (x, y) = (i % wide, i / wide);
        if sky[i] || picture.tones[i] != picture.sky && !stage.is_sky([x as i32, y as i32]) {
            continue;
        }
        sky[i] = true;
        let beside = [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < wide, i + 1),
            (y > 0, i.wrapping_sub(wide)),
            (y + 1 < high, i + wide),
        ];
        open.extend(beside.into_iter().filter(|(there, _)| *there).map(|(_, i)| i));
    }
    sky
}

pub(crate) fn inside([left, top, width, height]: [i32; 4], (x, y): (i32, i32)) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// Among the stars, far from every sun.
pub(crate) const HERE: Camera = Camera { at: [0.; 2], zoom: 1. };

/// Where the ten figures stand: two rows of five, set off by half a one.
pub(crate) fn digits(zones: &Zones) -> Vec<[i32; 4]> {
    let Zones { width, height, upright, .. } = *zones;
    let low = height - (zones.bottom - 20).max(0);
    // From one to the next, and from row to row: what a finger needs.
    let least = (44. / zones.points).ceil() as i32;
    let down = least.max(if upright { 40 } else { 35 });
    let step = (down * 8 / 7).max(if upright { 46 } else { 40 });
    let (middle, last) =
        if upright { (width / 2, low - 132) } else { (((width - 248) / 2).max(step * 11 / 4 + 4), low - 49) };
    let place = |i: i32| {
        let (row, at) = (i / 5, i % 5);
        let x = middle + (at - 2) * step + (2 * row - 1) * step / 4;
        [x - step / 2 + 1, last - (1 - row) * down - down / 2, step - 2, down]
    };
    (0..10).map(place).collect()
}

/// Whether a planet can have this digit next.
pub(crate) fn fits(typed: &[u32], digit: u32) -> bool {
    typed.len() < LONG && Free::digits(typed).contains(&digit)
}

/// The word of the part of free play that a digit at this place of a number belongs to.
pub(crate) fn part(place: usize, digit: u32) -> &'static str {
    let [free, size, rivals, sharp] = PARTS;
    match (place, digit) {
        (0, 6) => size,
        (1, 3) => rivals,
        (2, 3) => sharp,
        _ => free,
    }
}

/// As it is read to somebody else.
pub(crate) fn title(free: Free) -> String {
    let number = free.number();
    format!("{} {:04}", number / 10_000, number % 10_000)
}

#[cfg(test)]
mod tests {
    use rules::planets;

    use super::*;

    #[test]
    fn every_rival_has_a_race_of_his_own() {
        let of = |rivals, planet| {
            scenery(&Free { size: 5, rivals, sharp: 1, planet }.level()).looks.map(|look| look.buildings)
        };
        assert_eq!(of(3, 471), of(3, 471));
        let mut seen = Vec::new();
        for planet in 0..30 {
            let all = of(3, planet);
            assert_eq!(all[0], Race::Basalt);
            assert!((0..4).all(|i| !all[..i].contains(&all[i])), "{planet}: {all:?}");
            seen.extend(all);
        }
        assert!(Race::ALL.iter().all(|(_, race)| seen.contains(race)));
        assert_eq!(of(1, 7)[1..3], [Race::Basalt; 2], "nobody plays yellow and green");
    }

    #[test]
    fn a_file_says_how_a_side_looks() {
        let text = "level 1\nplanet 2\nland 0-9\nred 0\nblue 9\nbase 0 9\nrace red shell\nrace blue saucer\nhard race blue keep fortress";
        let level = rules::read_levels(text).unwrap().remove(0);
        let blue = |level: &Level| scenery(level).looks[rules::Side::Blue as usize];
        assert_eq!(
            (blue(&level), blue(level.hard.as_ref().unwrap())),
            (Race::Saucer.into(), Look { buildings: Race::Keep, units: Dress::Fortress })
        );
        assert_eq!(scenery(&level).home, Home::MOSS, "never the planet of red");
        let bought = Look { buildings: Race::Keep, units: Dress::Keep };
        let red = scenery(&level).with(bought).looks[PLAYER as usize];
        assert_eq!(red, Look { buildings: Race::Shell, ..bought }, "the house of the planet, his own units");
        let level = rules::read_levels(&format!("{text}\nground sand\nhard colours ice")).unwrap().remove(0);
        let [home, hard] = [&level, level.hard.as_ref().unwrap()].map(|level| scenery(level).home.name());
        assert_eq!((home.as_str(), hard.as_str()), ("sand/moss", "sand/ice"));
        planets().iter().flat_map(|level| [Some(level), level.hard.as_deref()]).flatten().for_each(|level| {
            scenery(level);
        });
    }
}
