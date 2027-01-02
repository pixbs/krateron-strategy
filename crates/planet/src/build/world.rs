//! What stands on which tile, and what belongs together: zones, realms, borders.

use super::chance::hash;
use super::materials::homely;
use super::sphere::{Ground, Point3, SEA, Tile, acos, add, dot, mul, sphere, unit};
use super::units::Feet;
use crate::{Blanket, Border, Home, Planet, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sea,
    /// Land with nothing on it but, perhaps, a unit.
    Empty,
    Base,
    Panels,
    Drill,
    Spires,
    Tower {
        high: bool,
    },
}

/// How the base, the drills, the panels and the towers of a side look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Race {
    #[default]
    Basalt,
    Shell,
    Saucer,
    Keep,
    Fortress,
    Tether,
    /// The last look: each kind of building is that of another people. A [`Site`] has the race of that people.
    Every,
}

/// The word that files have for a look of all peoples.
const EVERY: &str = "every";

impl Race {
    /// All peoples, with the words that files have for them.
    pub const ALL: [(&str, Race); 6] = [
        ("basalt", Race::Basalt),
        ("shell", Race::Shell),
        ("saucer", Race::Saucer),
        ("keep", Race::Keep),
        ("fortress", Race::Fortress),
        ("tether", Race::Tether),
    ];

    pub fn named(word: &str) -> Option<Race> {
        let race = Self::ALL.iter().find(|(name, _)| *name == word).map(|(_, race)| *race);
        race.or((word == EVERY).then_some(Race::Every))
    }

    pub fn name(self) -> &'static str {
        Self::ALL.get(self as usize).map_or(EVERY, |(name, _)| name)
    }

    /// Who built a thing of this kind.
    fn of(self, kind: Kind) -> Race {
        match (self, kind) {
            (Race::Every, Kind::Base) => Race::Keep,
            (Race::Every, Kind::Drill) => Race::Saucer,
            (Race::Every, Kind::Panels) => Race::Shell,
            (Race::Every, Kind::Tower { high: false }) => Race::Tether,
            (Race::Every, Kind::Tower { high: true }) => Race::Fortress,
            (Race::Every, _) => Race::Basalt,
            (race, _) => race,
        }
    }
}

/// How the units of a side look. What each brings with it: `OUTFITS` in `units.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Dress {
    #[default]
    Basalt,
    Shell,
    Saucer,
    Keep,
    Fortress,
    Tether,
    /// The last look: the three of a squad are of three peoples.
    Every,
}

impl Dress {
    /// All peoples, with the words that files have for them.
    pub const ALL: [(&str, Dress); 6] = [
        ("basalt", Dress::Basalt),
        ("shell", Dress::Shell),
        ("saucer", Dress::Saucer),
        ("keep", Dress::Keep),
        ("fortress", Dress::Fortress),
        ("tether", Dress::Tether),
    ];

    pub fn named(word: &str) -> Option<Dress> {
        let dress = Self::ALL.iter().find(|(name, _)| *name == word).map(|(_, dress)| *dress);
        dress.or((word == EVERY).then_some(Dress::Every))
    }

    pub fn name(self) -> &'static str {
        Self::ALL.get(self as usize).map_or(EVERY, |(name, _)| name)
    }

    /// What one of the three in a squad of this rank wears.
    pub(super) fn of(self, rank: u8, figure: usize) -> Dress {
        const MIXED: [[Dress; 3]; 3] = [
            [Dress::Basalt, Dress::Shell, Dress::Saucer],
            [Dress::Keep, Dress::Tether, Dress::Fortress],
            [Dress::Fortress, Dress::Saucer, Dress::Basalt],
        ];
        match self {
            Dress::Every => MIXED[usize::from(rank.clamp(1, 3)) - 1][figure],
            dress => dress,
        }
    }
}

/// How a side looks. Its buildings can be of one race and its units of another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub buildings: Race,
    pub units: Dress,
}

/// The look of each side, from side 1 on.
pub type Looks = [Look; 4];

/// All of one race.
impl From<Race> for Look {
    fn from(race: Race) -> Self {
        let units = Dress::named(race.name()).expect("each race has units of its name");
        Self { buildings: race, units }
    }
}

/// What a unit does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Ready,
    Done,
    /// One of the three, without his head: for a picture of what he wears.
    Alone,
    /// Bought. The number is that of the picture; [`super::acts::pictures`] says how many there are.
    Rising(u8),
    /// A rank higher. The rank is the new one.
    Growing(u8),
    /// Lost for want of energy.
    Out {
        done: bool,
        picture: u8,
    },
    /// Lost to a rival.
    Breaking {
        done: bool,
        picture: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    /// 1 to 3.
    pub rank: u8,
    pub pose: Pose,
}

/// What the game says about a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stand {
    pub kind: Kind,
    /// 0 for nobody, else a side, 1 to 4.
    pub side: u8,
    pub unit: Option<Unit>,
}

/// What the builders know about a tile beyond its shape.
#[derive(Clone, Debug)]
pub struct Site {
    pub kind: Kind,
    pub side: u8,
    /// Who built what stands there: the people of its side's buildings, basalt where it is nobody's.
    pub race: Race,
    /// That of the units of its side.
    pub dress: Dress,
    pub unit: Option<Unit>,
    /// Which of the layouts a drill has.
    pub variant: usize,
    /// Place in [`World::zones`], for panels and spires.
    pub zone: Option<usize>,
    /// How large a drill or a unit stands on it: less than 1 where the tile is small.
    pub size: f64,
    /// Where the figures of a squad stand, if it is not the same on each tile of this kind.
    pub squad: Option<[Feet; 3]>,
    /// The borders a wire crosses, as places in [`Tile::beside`].
    pub gates: Vec<usize>,
}

impl Site {
    /// Whether the units here are of the race of the buildings.
    pub(super) fn is_own(&self) -> bool {
        Look::from(self.race).units == self.dress
    }
}

/// Tiles of panels or of spires that touch and have one owner.
#[derive(Clone, Debug)]
pub struct Zone {
    pub kind: Kind,
    pub side: u8,
    pub tiles: Vec<usize>,
    /// Around the middle of all its tiles.
    pub ground: Ground,
}

#[derive(Clone, Debug)]
pub struct World {
    pub n: usize,
    pub radius: f64,
    pub tiles: Vec<Tile>,
    /// One for each tile, by id.
    pub sites: Vec<Site>,
    pub zones: Vec<Zone>,
    pub blanket: Blanket,
    pub home: Home,
}

/// How many layouts of a drill there are.
const LAYOUTS: usize = 11;
/// So far a honeycomb of panels stays flat enough around the middle of its zone.
const REACH: f64 = 26.;

impl World {
    /// `stands` has one entry for each tile of a planet of size n, by id. All sides are basalt.
    pub fn new(n: usize, stands: &[Stand]) -> Self {
        Self::of(n, stands, Looks::default())
    }

    /// The same with a look for each side.
    pub fn of(n: usize, stands: &[Stand], looks: [impl Into<Look>; 4]) -> Self {
        let looks = looks.map(Into::into);
        let tiles = sphere(n);
        assert_eq!(tiles.len(), stands.len(), "a planet of size {n} has other tiles");
        let site = |(stand, tile): (&Stand, &Tile)| {
            let look = usize::from(stand.side).checked_sub(1).map_or(Look::default(), |side| looks[side]);
            Site {
                kind: stand.kind,
                side: if stand.kind == Kind::Sea { 0 } else { stand.side },
                race: look.buildings.of(stand.kind),
                dress: look.units,
                unit: stand.unit,
                variant: 0,
                zone: None,
                size: (tile.room / 9.4).clamp(0.8, 1.),
                squad: None,
                gates: Vec::new(),
            }
        };
        let sites = stands.iter().zip(&tiles).map(site).collect();
        let mut world = Self {
            n,
            radius: tiles[0].ground.radius,
            tiles,
            sites,
            zones: Vec::new(),
            blanket: Blanket::Snow,
            home: Home::ICE,
        };
        world.vary();
        world.join();
        world
    }

    /// Where the ground of a tile lies: 0, or that of the sea.
    pub fn level(&self, id: usize) -> f64 {
        if self.sites[id].kind == Kind::Sea { SEA } else { 0. }
    }

    /// The tiles of one owner that touch, from one of them outwards.
    pub fn realm(&self, id: usize) -> Vec<usize> {
        let own = |k: usize| self.sites[k].kind != Kind::Sea && self.sites[k].side == self.sites[id].side;
        self.spread(id, own)
    }

    fn spread(&self, from: usize, joins: impl Fn(usize) -> bool) -> Vec<usize> {
        let (mut all, mut seen) = (vec![from], vec![false; self.tiles.len()]);
        seen[from] = true;
        let mut next = 0;
        while next < all.len() {
            for &k in &self.tiles[all[next]].beside {
                if !seen[k] && joins(k) {
                    seen[k] = true;
                    all.push(k);
                }
            }
            next += 1;
        }
        all
    }

    /// Equal drills do not meet: one after the other takes the layout that is rarest around it so far.
    fn vary(&mut self) {
        let mut picked: Vec<Option<usize>> = vec![None; self.tiles.len()];
        for id in 0..self.tiles.len() {
            if self.sites[id].kind != Kind::Drill {
                continue;
            }
            let mut near: [f64; LAYOUTS] =
                std::array::from_fn(|v| hash([id as i32, v as i32, LAYOUTS as i32]));
            for &k in &self.tiles[id].beside {
                if let Some(v) = picked[k] {
                    near[v] += 6.;
                }
                for v in self.tiles[k].beside.iter().filter_map(|j| picked[*j]) {
                    near[v] += 1.;
                }
            }
            let rarest = (0..LAYOUTS).min_by(|a, b| near[*a].total_cmp(&near[*b])).unwrap_or(0);
            self.sites[id].variant = rarest;
            picked[id] = Some(rarest);
        }
    }

    /// Finds the zones. Spires may spread as far as they like. Panels lie on one flat honeycomb, so a zone that goes too
    /// far around the planet is cut into patches of a tile and its neighbours.
    fn join(&mut self) {
        for id in 0..self.tiles.len() {
            let Site { kind, side, zone, .. } = self.sites[id];
            if zone.is_some() || !matches!(kind, Kind::Panels | Kind::Spires) {
                continue;
            }
            let ids = self.spread(id, |k| self.sites[k].kind == kind && self.sites[k].side == side);
            let mid = self.middle(&ids);
            let far = |i: &usize| acos(dot(self.tiles[*i].ground.up, mid)) * self.radius >= REACH;
            if kind == Kind::Spires || !ids.iter().any(far) {
                self.put(kind, side, ids);
                continue;
            }
            let mut free = ids;
            while !free.is_empty() {
                let near = |i: usize| self.tiles[i].beside.iter().copied().filter(|k| free.contains(k));
                let best =
                    free.iter().copied().reduce(|a, b| if near(b).count() > near(a).count() { b } else { a });
                let patch: Vec<usize> = best.into_iter().chain(best.into_iter().flat_map(near)).collect();
                free.retain(|i| !patch.contains(i));
                self.put(kind, side, patch);
            }
        }
    }

    fn put(&mut self, kind: Kind, side: u8, tiles: Vec<usize>) {
        for &i in &tiles {
            self.sites[i].zone = Some(self.zones.len());
        }
        let ground = Ground::new(self.middle(&tiles), self.radius);
        self.zones.push(Zone { kind, side, tiles, ground });
    }

    fn middle(&self, ids: &[usize]) -> Point3 {
        unit(ids.iter().map(|i| self.tiles[*i].ground.up).reduce(add).unwrap_or_default())
    }

    /// What the painter wants to know. `ice` says which tiles of the sea are frozen: the builder of the sea decides it.
    pub fn planet(&self, ice: &[bool]) -> Planet {
        let tile = |t: &Tile| crate::Tile {
            up: small(t.ground.up),
            mid: small(mul(t.ground.up, self.radius + self.level(t.id))),
            owner: self.sites[t.id].side,
            wood: self.home.ground != crate::Ground::Ice && self.sites[t.id].kind == Kind::Spires,
        };
        Planet {
            home: self.home,
            radius: self.radius as f32,
            tiles: self.tiles.iter().map(tile).collect(),
            borders: self.borders(ice),
            materials: homely(self.home, self.blanket),
        }
    }

    /// Each border once. None inside a zone, and none where the colours differ anyway: on a coast, around spires,
    /// between ice and open water.
    fn borders(&self, ice: &[bool]) -> Vec<Border> {
        let parts = |a: usize, b: usize| {
            let (s, t) = (&self.sites[a], &self.sites[b]);
            self.level(a) == self.level(b)
                && (s.zone.is_none() || s.zone != t.zone)
                && (s.kind == Kind::Spires) == (t.kind == Kind::Spires)
                && ice[a] == ice[b]
        };
        let mut out = Vec::new();
        for t in &self.tiles {
            let height = self.radius + self.level(t.id);
            let end = |k: usize| {
                let u = t.corners[k % t.corners.len()];
                small(mul(u, height / dot(u, t.ground.up)))
            };
            for (k, &other) in t.beside.iter().enumerate().filter(|(_, other)| **other > t.id) {
                if parts(t.id, other) {
                    let tiles = [t.id as u16, other as u16];
                    let sea = self.sites[t.id].kind == Kind::Sea;
                    out.push(Border { ends: [end(k), end(k + 1)], tiles, sea });
                }
            }
        }
        out
    }
}

/// A point as the painter keeps it.
pub(super) fn small([x, y, z]: Point3) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}
