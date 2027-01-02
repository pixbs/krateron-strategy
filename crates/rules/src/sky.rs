//! The open sky: galaxies behind the last one of the map, one after the other without an end. Each is made from its number, so
//! it is the same for everybody. Who asks for what stands in `levels/sky.txt`, which maps they are in `levels/sky-maps.txt`.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use crate::level::{self, Cloud, Galaxy, Level, Map, STARS, Star};
use crate::make::{FREE, Free};
use crate::text::{lines, named};

/// The lowest number of a planet of the open sky. All of them lie below those of free play.
pub const SKY: u32 = 100_000;
/// So many solar systems has a galaxy: a first one, two in any order, a last one. And so many planets has each of them: two
/// in any order, and a last one.
pub const SYSTEMS: u32 = 4;
pub const PLANETS: u32 = 3;
const EACH: u32 = SYSTEMS * PLANETS;
/// So many names of solar systems there are. After them they come again, each in another galaxy.
pub const NAMES: u32 = 32;
/// After the last galaxy whose maps were measured those of the last eight come again: as sharp as it gets.
const AGAIN: u32 = 8;

const WISHES: &str = include_str!("../levels/sky.txt");
const MAPS: &str = include_str!("../levels/sky-maps.txt");

/// What somebody asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    Land,
    /// All that the others have.
    Base,
    Ore,
    Energy,
    Hold,
}

const AIMS: [(&str, Aim); 5] = [
    ("land", Aim::Land),
    ("base", Aim::Base),
    ("ore", Aim::Ore),
    ("energy", Aim::Energy),
    ("hold", Aim::Hold),
];

/// So many rounds one holds out, by the size of the planet.
const ROUNDS: [u32; 3] = [12, 14, 16];

/// Whose houses stand on a ground.
const HOUSES: [(&str, &str); 6] = [
    ("ice", "basalt"),
    ("pearl", "shell"),
    ("moss", "saucer"),
    ("lava", "keep"),
    ("sand", "fortress"),
    ("moor", "tether"),
];

/// One line of `levels/sky.txt`: who asks for something small, and where.
#[derive(Debug)]
pub struct Wish {
    who: &'static str,
    /// The name of its words: `sky.the-big-pot.card`.
    pub id: &'static str,
    /// Before, and after the win.
    moods: [&'static str; 2],
    pub aim: Aim,
    ground: &'static str,
    /// Who lives there.
    people: &'static str,
    pub fog: bool,
}

struct Theme {
    id: &'static str,
    /// Who asks in each system, its colours and its star.
    systems: Vec<(&'static str, &'static str, (Star, u32))>,
}

struct Design {
    wishes: Vec<Wish>,
    themes: Vec<Theme>,
}

fn design() -> &'static Design {
    static DESIGN: OnceLock<Design> = OnceLock::new();
    DESIGN.get_or_init(|| read(WISHES).unwrap_or_else(|mistake| panic!("sky.txt, {mistake}")))
}

fn read(text: &'static str) -> Result<Design, String> {
    let mut design = Design { wishes: Vec::new(), themes: Vec::new() };
    for (line, words) in lines(text) {
        let mistake = |what: String| format!("line {line}: {what}");
        match words[..] {
            ["galaxy", id] => design.themes.push(Theme { id, systems: Vec::new() }),
            ["system", who, colours, star, radius] => {
                let star = (named(&STARS, star).map_err(mistake)?, radius.parse().unwrap_or(17));
                let theme = design.themes.last_mut().ok_or_else(|| mistake("first a galaxy".into()))?;
                theme.systems.push((who, colours, star));
            }
            [who, id, before, after, aim, ground, people, ref fog @ ..] => design.wishes.push(Wish {
                who,
                id,
                moods: [before, after],
                aim: named(&AIMS, aim).map_err(mistake)?,
                ground,
                people,
                fog: fog == ["fog"],
            }),
            _ => return Err(mistake("a galaxy, a system or a wish".into())),
        }
    }
    Ok(design)
}

/// The maps that the bots have found, each with its `par` and how much ore or energy it asks for, or, where one holds out,
/// with how much ore the others begin.
fn maps() -> &'static [(Free, u32, u32)] {
    static ALL: OnceLock<Vec<(Free, u32, u32)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let read = |line: &str| {
            let mut numbers = line.split(' ').map(|word| word.parse().ok());
            Some((Free::of(numbers.next()??)?, numbers.next()??, numbers.next()??))
        };
        let lines = MAPS.lines().filter(|line| !line.starts_with('#'));
        lines.map(|line| read(line).expect("a line is a number of free play, `par` and an amount")).collect()
    })
}

/// So many galaxies have maps of their own.
pub fn measured() -> u32 {
    maps().len() as u32 / EACH
}

/// A planet of the open sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub galaxy: u32,
    /// 0 to 3.
    pub system: u32,
    /// 0 to 2.
    pub planet: u32,
}

impl Place {
    /// None: another level has this number.
    pub fn of(id: u32) -> Option<Place> {
        let at = id.checked_sub(SKY).filter(|_| id < FREE)?;
        Some(Place { galaxy: at / EACH, system: at / PLANETS % SYSTEMS, planet: at % PLANETS })
    }

    /// Those of a galaxy, in the order of the map.
    pub fn all(galaxy: u32) -> impl Iterator<Item = Place> {
        (0..EACH).map(move |at| Place { galaxy, system: at / PLANETS, planet: at % PLANETS })
    }

    pub fn id(self) -> u32 {
        SKY + self.galaxy * EACH + self.system * PLANETS + self.planet
    }

    fn theme(self) -> &'static Theme {
        &design().themes[self.galaxy as usize % design().themes.len()]
    }

    pub fn wish(self) -> &'static Wish {
        let (who, ..) = self.theme().systems[self.system as usize];
        // An officer is the same one behind his counter.
        let is_his = |wish: &&Wish| wish.who == who || (who, wish.who) == ("officer", "ticket");
        let mut own = design().wishes.iter().filter(is_his);
        own.nth(self.planet as usize).expect("a test counts the wishes of each")
    }

    /// Which of its two names it has. They change when its galaxy comes again.
    pub fn name(self) -> u32 {
        (self.galaxy / 4 + self.galaxy / 8) % 2 + 1
    }

    /// Its place in the list of all maps.
    fn map(self) -> usize {
        let over = (self.galaxy + 1).saturating_sub(measured());
        // Those of the same theme.
        let galaxy = self.galaxy - over.div_ceil(AGAIN) * AGAIN;
        Place { galaxy, ..self }.id() as usize - SKY as usize
    }

    pub fn level(self) -> Level {
        let (free, par, much) = maps()[self.map()];
        self.on(free, par, much)
    }

    /// The same planet on any map of free play.
    pub fn on(self, free: Free, par: u32, much: u32) -> Level {
        let (wish, (_, colours, _)) = (self.wish(), self.theme().systems[self.system as usize]);
        let goal = match wish.aim {
            Aim::Land => format!("land 60 turns 3\npar {par}"),
            Aim::Base => format!("land 100 turns 1\npar {par}"),
            Aim::Ore => format!("ore {much}\npar {par}"),
            Aim::Energy => format!("energy {much}\npar {par}"),
            Aim::Hold => format!("hold {}", ROUNDS[free.size as usize - 4]),
        };
        let Wish { who, moods: [before, after], ground, people, .. } = wish;
        let mut more = format!("goal {goal}\nground {ground}\ncolours {colours}\n");
        if wish.fog {
            more += "fog\n";
        }
        if (self.galaxy, self.system) == (0, 0) {
            more += "say begin ring calm\nsay begin hood thinking\n";
        }
        more += &format!("say start {who} {before}\nsay win {who} {after}\n");
        // One coin for a system.
        let is_last = self.planet + 1 == PLANETS;
        more += if is_last { "coins 1\nhard coins 1\n" } else { "hard coins 0\n" };
        let houses = HOUSES.iter().find(|(on, _)| on == ground).map_or(*people, |(_, houses)| houses);
        for (at, side) in free.sides()[1..].iter().enumerate() {
            // Every second rival has moved into the houses that stood there.
            more += &format!("race {side} {} {people}\n", if at % 2 == 1 { houses } else { people });
            if wish.aim == Aim::Hold {
                more += &format!("stock {side} {much} 10\n");
            }
        }
        let after = if is_last { vec![self.id() - 2, self.id() - 1] } else { Vec::new() };
        Level { after, ..free.told(self.id(), &more) }
    }
}

/// The number of a galaxy of the open sky, by the id of its cloud. None: one made by hand.
pub fn of_cloud(id: &str) -> Option<u32> {
    id.strip_prefix("sky-")?.parse().ok()
}

/// Which of the [`NAMES`] a solar system has, by the id of its galaxy.
pub fn name_of(galaxy: &str) -> Option<u32> {
    let system: u32 = galaxy.strip_prefix("sun-")?.parse().ok()?;
    Some((system + system / NAMES * SYSTEMS) % NAMES)
}

/// The word of the galaxy with this number.
pub fn theme(galaxy: u32) -> &'static str {
    Place { galaxy, system: 0, planet: 0 }.theme().id
}

/// So many galaxies of the open sky, and the whole map with them.
type Whole = (u32, &'static Map);

thread_local! {
    /// What this thread has on its map. None: nothing of the open sky.
    static WHOLE: Cell<Option<Whole>> = const { Cell::new(None) };
    /// Each map it has had, with the one made by hand that it was made from: none is made twice.
    static MADE: RefCell<Vec<(&'static Map, Whole)>> = const { RefCell::new(Vec::new()) };
}

fn whole() -> &'static Map {
    WHOLE.get().map_or_else(level::map, |(_, whole)| whole)
}

/// The galaxies, solar systems and planets made by hand, and behind them those of the open sky.
pub fn clouds() -> &'static [Cloud] {
    &whole().clouds
}

pub fn galaxies() -> &'static [Galaxy] {
    &whole().galaxies
}

pub fn planets() -> &'static [Level] {
    &whole().planets
}

/// So many galaxies of the open sky this thread has on its map.
pub fn reached() -> u32 {
    WHOLE.get().map_or(0, |(count, _)| count)
}

/// From now on this thread has so many of them. What was handed out before stays as it was.
pub fn reach(count: u32) {
    if reached() == count {
        return;
    }
    let by_hand = level::map();
    let known =
        |(from, whole): &(&Map, Whole)| (std::ptr::eq(*from, by_hand) && whole.0 == count).then_some(*whole);
    let whole = MADE.with_borrow(|made| made.iter().find_map(known)).or_else(|| {
        (count > 0).then(|| {
            let whole = (count, &*Box::leak(Box::new(with(by_hand, count))));
            MADE.with_borrow_mut(|made| made.push((by_hand, whole)));
            whole
        })
    });
    WHOLE.set(whole);
}

fn with(by_hand: &Map, count: u32) -> Map {
    let mut whole = by_hand.clone();
    for galaxy in 0..count {
        let begins = whole.galaxies.len();
        let id = |system: u32| format!("sun-{}", galaxy * SYSTEMS + system);
        for system in 0..SYSTEMS {
            let places = (0..PLANETS).map(|planet| Place { galaxy, system, planet });
            let (_, _, star) = Place { galaxy, system, planet: 0 }.theme().systems[system as usize];
            let after = match system {
                // It is on the map only once it is open.
                0 => Vec::new(),
                1 | 2 => vec![id(0)],
                _ => vec![id(1), id(2)],
            };
            let planets = places.clone().map(Place::id).collect();
            whole.galaxies.push(Galaxy { id: id(system), needs: after.len(), after, star, planets });
            whole.planets.extend(places.map(Place::level));
        }
        whole.clouds.push(Cloud { id: format!("sky-{galaxy}"), galaxies: begins..whole.galaxies.len() });
    }
    whole
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Goal, Side};

    #[test]
    fn a_planet_is_found_by_its_number() {
        for id in [SKY, SKY + 1, SKY + 47, SKY + 1234] {
            assert_eq!(Place::of(id).unwrap().id(), id);
        }
        let last = Place { galaxy: 2, system: 3, planet: 2 };
        assert_eq!((last.id(), Place::of(SKY - 1), Place::of(FREE)), (SKY + 35, None, None));
        assert!(Place::all(2).map(Place::id).eq(SKY + 24..SKY + 36));
    }

    #[test]
    fn in_four_galaxies_everybody_asks_for_all_his_wishes_once() {
        assert_eq!((design().themes.len(), design().wishes.len(), maps().len() % 12), (8, 48, 0));
        for round in 0..4 {
            let places = (4 * round..4 * round + 4).flat_map(Place::all);
            let mut wishes: Vec<&str> = places.map(|place| place.wish().id).collect();
            wishes.sort_unstable();
            wishes.dedup();
            assert_eq!(wishes.len(), 48);
        }
    }

    #[test]
    fn the_sky_goes_on_without_an_end_and_looks_like_the_map() {
        let by_hand = [level::map().clouds.len(), level::map().galaxies.len(), level::map().planets.len()];
        let count = || [clouds().len(), galaxies().len(), planets().len()];
        assert_eq!(count(), by_hand);
        // Farther than there are maps.
        let all = measured() + 3;
        reach(all);
        let [clouds, galaxies, planets] = by_hand.map(|count| count as u32);
        assert_eq!(count().map(|count| count as u32), [clouds + all, galaxies + 4 * all, planets + 12 * all]);
        let lands = |level: &Level| level.first.tiles.iter().map(|tile| tile.land).collect::<Vec<_>>();
        let sky = &super::planets()[by_hand[2]..];
        for (at, level) in sky.iter().enumerate() {
            let place = Place::of(level.id).unwrap();
            assert_eq!(place.id(), SKY + at as u32);
            let is_last = place.planet == 2;
            assert_eq!((level.after.len(), level.coins), if is_last { (2, 1) } else { (0, 0) });
            let goal = matches!(
                (place.wish().aim, level.first.goal),
                (Aim::Land | Aim::Base, Goal::Land { .. })
                    | (Aim::Ore, Goal::Ore(_))
                    | (Aim::Energy, Goal::Energy(_))
                    | (Aim::Hold, Goal::Hold(_))
            );
            assert!(goal && level.par.is_some() && level.hard.is_some() && level.races[0].0 != Side::Red);
        }
        // The next one of a theme is another map.
        assert_ne!(lands(&sky[0]), lands(&sky[96]));
        reach(1);
        assert_eq!(super::clouds().last().map(|cloud| of_cloud(&cloud.id)), Some(Some(0)));
        reach(0);
        assert_eq!(count(), by_hand);
    }

    #[test]
    fn a_solar_system_has_another_name_when_its_galaxy_comes_again() {
        let names: Vec<u32> = (0..64).map(|system| name_of(&format!("sun-{system}")).unwrap()).collect();
        assert!(names[..32].iter().copied().eq(0..32));
        assert!(names[32..].iter().zip(&names).all(|(later, first)| later != first));
        assert_eq!(name_of("flint"), None);
    }
}
