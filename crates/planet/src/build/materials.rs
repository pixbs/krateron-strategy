//! All materials in one table with a name for each, in the order in which the original numbers them.

use super::world::Race;
use crate::Colour::{Dusk, Frost, Glacier, Night, Owner, Pale, Shade, Snow, Steel};
use crate::{Blanket, Colour, Ground, Home, Material, Part};

/// A wall that looks left, a wall that looks right, a top in the shade, a top in the light.
const fn tones(left: Colour, right: Colour, dark: Colour, lit: Colour) -> Material {
    Material {
        walls: [left, right],
        top: [lit, dark],
        joint: [Glacier, Shade],
        rim: [Snow, Snow],
        framed: false,
        soft: false,
        loose: false,
        shines: false,
        sways: false,
        needle: false,
        bare: None,
        ghost: false,
        part: Part::Plain,
    }
}

const fn all(colour: Colour) -> Material {
    tones(colour, colour, colour, colour)
}

const fn shines(colour: Colour) -> Material {
    Material { shines: true, ..all(colour) }
}

/// The same from every side.
const fn loose(colour: Colour) -> Material {
    Material { loose: true, ..all(colour) }
}

/// Of the houses of the five races: they lean and bend, so no line runs along their tops.
const fn house(left: Colour, right: Colour, dark: Colour, lit: Colour) -> Material {
    Material { loose: true, ..tones(left, right, dark, lit) }
}

/// Snow lies on it. `bare` is its top without.
const fn covered(bare: Colour, material: Material) -> Material {
    Material { bare: Some(bare), ..material }
}

const fn wave(colour: Colour) -> Material {
    Material { part: Part::Wave, ghost: true, ..loose(colour) }
}

const fn figure(material: Material) -> Material {
    Material { part: Part::Figure, ..material }
}

/// A fold of cloth in the wind, which has light and shade on both sides.
const fn fold(dark: Colour, lit: Colour) -> Material {
    figure(Material { shines: true, ..tones(dark, lit, dark, lit) })
}

macro_rules! table {
    ($($(#[$note:meta])* $name:ident: $material:expr,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Stuff { $($(#[$note])* $name,)* }

        /// For [`crate::Planet::materials`]. Place 0 is nobody's, as in the original, which counts from 1.
        pub fn materials() -> Vec<Material> {
            vec![all(Night), $($material,)*]
        }

        impl Stuff {
            /// The word for it in the files of shapes is its name in small letters.
            pub fn named(word: &str) -> Option<Self> {
                [$((stringify!($name), Self::$name)),*]
                    .into_iter()
                    .find_map(|(name, stuff)| name.eq_ignore_ascii_case(word).then_some(stuff))
            }
        }
    };
}

impl Stuff {
    /// The same where nothing covers the houses of a race: what lies on them has the tone of the race.
    pub fn without_snow(self, race: Race) -> Self {
        match (self, race) {
            (Self::Cover | Self::Snow, Race::Shell | Race::Saucer) => Self::Milk,
            (Self::Cover | Self::Snow, Race::Fortress | Race::Tether) => Self::Pale,
            _ => self,
        }
    }

    /// Its place in [`materials`].
    pub fn place(self) -> u8 {
        self as u8 + 1
    }
}

table! {
    /// A basalt column under snow.
    Rock: covered(Shade, tones(Night, Shade, Glacier, Snow)),
    /// The snow plain, where cast shadows are deep.
    Ice: covered(Shade, Material { soft: true, ..tones(Night, Shade, Shade, Snow) }),
    /// Plates that the wind blew clear of snow: lighter than any panels.
    Clear: covered(Shade, Material { soft: true, joint: [Snow, Shade], ..tones(Night, Shade, Shade, Frost) }),
    /// Basalt without snow.
    Bare: tones(Night, Shade, Shade, Shade),
    /// The owner's roof inside a rim of snow. From higher up it is a white roof with a seal on it.
    Cap: covered(Shade, Material { framed: true, ..shines(Owner) }),
    Seal: Material { part: Part::Seal, ..shines(Owner) },
    Glow: shines(Owner),
    Fault: shines(Owner),
    Core: shines(Snow),
    Crack: Material { loose: true, ..tones(Shade, Night, Shade, Shade) },
    Mast: Material { part: Part::Mast, ..loose(Night) },
    Deck: covered(Shade, Material { loose: true, ..tones(Night, Night, Snow, Snow) }),
    Leaner: covered(Shade, Material { loose: true, ..tones(Shade, Shade, Snow, Snow) }),
    Cliff: covered(Shade, Material { loose: true, ..tones(Night, Shade, Glacier, Snow) }),
    /// Open water.
    Deep: Material { soft: true, joint: [Night, Night], ..all(Night) },
    /// Only in the original, for the joints beside its ice: it keeps the number of all that follow.
    LandCrust: covered(Shade, Material { soft: true, ..tones(Night, Shade, Shade, Snow) }),
    /// Basalt in the shade, wherever it looks.
    LandDark: loose(Night),
    /// Basalt in the light, wherever it looks.
    LandLit: loose(Shade),
    /// Sunken plates, blue where the sun reaches them.
    Shoal: Material { soft: true, joint: [Night, Night], ..tones(Night, Night, Night, Shade) },
    /// The same out at sea: now and then one sinks out of sight.
    Drift: Material { sways: true, joint: [Night, Night], ..tones(Night, Night, Night, Shade) },
    /// Pale ones at the shore.
    Thin: Material { soft: true, joint: [Night, Night], ..tones(Night, Shade, Shade, Glacier) },
    /// The frozen tiles seen from far away.
    Plate: Material { joint: [Night, Night], ..tones(Night, Night, Night, Shade) },
    Berg: tones(Shade, Glacier, Glacier, Snow),
    /// Dark melt water in a pan with a rim of snow.
    Melt: covered(Shade, Material { framed: true, rim: [Snow, Glacier], ..tones(Night, Shade, Night, Shade) }),
    /// Pale growth in such a pan.
    Algae: covered(Shade, Material { framed: true, rim: [Snow, Glacier], ..tones(Night, Shade, Shade, Glacier) }),
    /// The wall of a terrace that is seen edge-on.
    Frost: covered(Shade, tones(Shade, Glacier, Glacier, Snow)),
    /// The black side of a needle.
    Needle: Material { needle: true, ..loose(Night) },
    /// Its blue side.
    NeedleLit: Material { needle: true, ..loose(Shade) },
    /// Its white tip.
    NeedleCap: Material { needle: true, ..loose(Snow) },
    /// The broken end of the pillar that fell against the cliff.
    Stump: Material { loose: true, ..tones(Shade, Shade, Glacier, Glacier) },
    /// The snow around the owner's roof on a drill, white in the shade too.
    Rim: covered(Shade, Material { joint: [Snow, Snow], ..tones(Night, Shade, Snow, Snow) }),
    /// The owner's roof on a drill.
    Box: Material { framed: true, rim: [Owner, Owner], part: Part::Box, ..shines(Owner) },
    /// Black columns of a base or a drill seen from far away.
    Reed: covered(Shade, Material { loose: true, ..tones(Night, Night, Shade, Snow) }),
    /// Blue ones.
    Flute: covered(Shade, Material { loose: true, ..tones(Shade, Shade, Shade, Snow) }),
    MarkRim: Material { ghost: true, ..loose(Shade) },
    /// These four are the same from every side.
    Steel: loose(Steel),
    Pale: loose(Pale),
    White: loose(Snow),
    Milk: loose(Frost),
    // The houses of the five races, `shapes/races.txt`. First the snow on their flat tops: the only thing on them that
    // gets a line where it stands before other snow.
    Cover: covered(Shade, tones(Snow, Snow, Snow, Snow)),
    /// Thin: in the shade the house shows.
    Dusting: covered(Pale, tones(Pale, Pale, Pale, Snow)),
    // What has one tone from every side.
    Ink: loose(Night),
    Slate: loose(Shade),
    Chill: loose(Glacier),
    /// It lies on a house where that is no flat top.
    Snow: covered(Shade, loose(Snow)),
    Gloom: loose(Dusk),
    Slot: house(Night, Shade, Shade, Shade),
    Shaft: house(Night, Shade, Night, Shade),
    Stair: house(Night, Shade, Steel, Steel),
    Cornice: house(Night, Dusk, Dusk, Dusk),
    Hatch: house(Shade, Shade, Frost, Frost),
    Flight: house(Dusk, Dusk, Pale, Pale),
    Footing: house(Dusk, Steel, Steel, Steel),
    Ring: house(Dusk, Steel, Steel, Pale),
    Brim: house(Steel, Pale, Pale, Pale),
    Crag: house(Steel, Frost, Steel, Frost),
    // Below snow, so that only their walls are seen.
    Slab: covered(Frost, house(Night, Frost, Snow, Snow)),
    Boulder: covered(Pale, house(Dusk, Shade, Snow, Snow)),
    Bastion: covered(Pale, house(Dusk, Pale, Snow, Snow)),
    // The towers, `shapes/towers.txt`. Basalt: the rim of a ring.
    Hoop: covered(Glacier, house(Night, Shade, Shade, Snow)),
    // The shell: the outside of its wall, the inside, its blade and what is hollow under it.
    Sail: covered(Frost, house(Steel, Frost, Pale, Snow)),
    Inner: house(Dusk, Shade, Shade, Steel),
    Tail: covered(Frost, house(Steel, Pale, Glacier, Snow)),
    Hollow: house(Night, Dusk, Dusk, Shade),
    /// The cube of the saucer.
    Facet: house(Shade, Frost, Steel, Frost),
    // The keep: its plate and its blade.
    Plank: house(Night, Dusk, Night, Dusk),
    Blade: house(Shade, Steel, Steel, Frost),
    // The fortress: its steps, and what hangs over them.
    Mesa: house(Dusk, Pale, Steel, Frost),
    Mirror: house(Night, Dusk, Shade, Shade),
    // The tether: the black half of its ball, the pale one, its blocks.
    Husk: house(Night, Shade, Night, Dusk),
    Moon: house(Dusk, Steel, Shade, Pale),
    Block: house(Shade, Steel, Steel, Pale),
    /// The cloth of a squad.
    Coat: figure(tones(Night, Shade, Shade, Shade)),
    /// Its white armour. Like all that is small or lies on the coat it throws no shadow of its own.
    Armour: figure(Material { ghost: true, ..tones(Shade, Glacier, Glacier, Snow) }),
    /// Spear and shield.
    Black: figure(all(Night)),
    /// Legs and neck.
    Boot: figure(Material { ghost: true, ..all(Night) }),
    /// The light on coat, spear and shield.
    Light: figure(Material { ghost: true, ..shines(Owner) }),
    /// The rim of the shield.
    Shield: figure(Material { ghost: true, ..all(Snow) }),
    /// Whatever throws a shadow while he is only light, and the scarf of the fortress.
    Blaze: figure(shines(Owner)),
    // The squads of the five races, `tone` in `art/source/races/squads/figure.json`.
    Hull: figure(tones(Night, Dusk, Dusk, Dusk)),
    /// `plate` there.
    Mail: figure(tones(Dusk, Dusk, Dusk, Shade)),
    Jacket: figure(tones(Dusk, Shade, Shade, Shade)),
    Moor: figure(tones(Dusk, Steel, Dusk, Steel)),
    Stone: figure(tones(Steel, Pale, Pale, Frost)),
    Pearl: figure(tones(Steel, Frost, Steel, Pale)),
    Edge: figure(tones(Glacier, Pale, Glacier, Pale)),
    /// Of three folds of pale cloth the one towards the light, the one between and the one in the shade.
    Crest: fold(Steel, Frost),
    Fold: fold(Steel, Pale),
    Trough: fold(Steel, Steel),
    /// The same of dark cloth, which has two.
    DarkCrest: fold(Steel, Steel),
    DarkFold: fold(Dusk, Dusk),
    /// The inside of a cloak.
    Lining: figure(all(Night)),
    // What lies on the planets of the five races, one tone from every side.
    OfNight: loose(Night),
    OfDusk: loose(Dusk),
    OfShade: loose(Shade),
    OfSteel: loose(Steel),
    OfGlacier: loose(Glacier),
    OfPale: loose(Pale),
    OfFrost: loose(Frost),
    OfSnow: loose(Snow),
    /// Thin crust: now and then it sinks into the glow.
    Melting: Material { sways: true, ..house(Glacier, Glacier, Dusk, Dusk) },
    /// The hottest of the lava. It runs along its river.
    Molten: Material { part: Part::Flow, ..house(Glacier, Glacier, Frost, Frost) },
    /// Glass: black to the left, lit to the right, from wherever one looks.
    Glass: house(Night, Steel, Shade, Steel),
    /// The largest pieces.
    Gleam: house(Night, Pale, Steel, Snow),
    // The parts of a wave that moves.
    WaveNight: wave(Night),
    WaveShade: wave(Shade),
    WaveSteel: wave(Steel),
    WaveSnow: wave(Snow),
    /// Grass and leaves that the wind moves.
    WaveDusk: wave(Dusk),
    WavePale: wave(Pale),
    WaveGlacier: wave(Glacier),
    WaveFrost: wave(Frost),
}

/// The same table for a home: a few places in it hold the ground, the water and the shores of the planet.
pub fn homely(home: Home, blanket: Blanket) -> Vec<Material> {
    let style = home.style();
    if home.ground == Ground::Ice {
        return materials().into_iter().map(|m| m.under(blanket)).collect();
    }
    let house = |pair: [Colour; 2]| pair.map(|tone| home.house(tone));
    let of_here = |m: Material| {
        // snow lies on basalt only, a house of the other races has its own tone
        let m = if m.bare == Some(Shade) { m } else { m.under(Blanket::Nothing) };
        Material {
            walls: house(m.walls),
            top: house(m.top),
            joint: house(m.joint),
            rim: if m.shines { m.rim } else { house(m.rim) },
            ..m
        }
    };
    let own = Stuff::OfNight.place()..=Stuff::WaveFrost.place();
    let mut all: Vec<Material> = (0..)
        .zip(materials())
        .map(|(place, m)| match m.part {
            _ if own.contains(&place) => m,
            Part::Figure => figure_on(home.ground, m),
            _ => of_here(m),
        })
        .collect();
    let mut set = |stuff: Stuff, material: Material| all[usize::from(stuff.place())] = material;
    // flat things that take a cast shadow
    let flat =
        |lit, dark| Material { soft: true, joint: [dark; 2], bare: None, ..tones(Night, dark, dark, lit) };
    // three kinds of what lies on the ground, the floor of a wood, the water
    let ([first, second, third], floor, water) = match home.ground {
        Ground::Ice | Ground::Pearl => ([Frost, Glacier, Pale], Night, Night),
        Ground::Moss => ([Glacier, Shade, Steel], Dusk, Night),
        Ground::Lava => ([Shade, Dusk, Steel], Dusk, Glacier),
        Ground::Sand => ([Snow, Shade, Steel], Dusk, Shade),
        Ground::Moor => ([Frost, Dusk, Glacier], Shade, Dusk),
    };
    set(Stuff::Ice, flat(style.land, style.shade));
    set(Stuff::Clear, flat(first, style.shade));
    set(Stuff::LandCrust, flat(second, second));
    set(Stuff::Thin, flat(third, style.shade));
    set(Stuff::Bare, all_of(floor));
    set(Stuff::Deep, flat(water, water));
    set(Stuff::Plate, Material { joint: [style.net[1]; 2], ..all_of(water) });
    all
}

/// A figure keeps its tones, but on black lava a black one would be gone, and wine is no tone for its armour.
fn figure_on(ground: Ground, m: Material) -> Material {
    let on = |pair: [Colour; 2]| {
        pair.map(|tone| match (ground, tone) {
            (Ground::Lava, Night) => Shade,
            (Ground::Lava, Shade) => Steel,
            (Ground::Lava, Glacier) => Pale,
            _ => tone,
        })
    };
    Material { walls: on(m.walls), top: on(m.top), ..m }
}

/// A top that keeps its tone in the shade.
const fn all_of(colour: Colour) -> Material {
    all(colour)
}
