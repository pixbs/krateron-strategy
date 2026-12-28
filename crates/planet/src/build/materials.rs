//! All materials in one table with a name for each, in the order in which the original numbers them.

use crate::Colour::{Dusk, Frost, Glacier, Night, Owner, Pale, Shade, Snow, Steel};
use crate::{Colour, Material, Part};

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

const fn figure(material: Material) -> Material {
    Material { part: Part::Figure, ..material }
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
    /// Its place in [`materials`].
    pub fn place(self) -> u8 {
        self as u8 + 1
    }
}

table! {
    /// A basalt column under snow.
    Rock: tones(Night, Shade, Glacier, Snow),
    /// The snow plain, where cast shadows are deep.
    Ice: Material { soft: true, ..tones(Night, Shade, Shade, Snow) },
    /// Plates that the wind blew clear of snow.
    Clear: Material { soft: true, joint: [Snow, Shade], ..tones(Night, Shade, Shade, Glacier) },
    /// Basalt without snow.
    Bare: tones(Night, Shade, Shade, Shade),
    /// The owner's roof inside a rim of snow. From higher up it is a white roof with a seal on it.
    Cap: Material { framed: true, ..shines(Owner) },
    Seal: Material { part: Part::Seal, ..shines(Owner) },
    Glow: shines(Owner),
    Fault: shines(Owner),
    Core: shines(Snow),
    Crack: Material { loose: true, ..tones(Shade, Night, Shade, Shade) },
    Mast: Material { part: Part::Mast, ..loose(Night) },
    Deck: Material { loose: true, ..tones(Night, Night, Snow, Snow) },
    Leaner: Material { loose: true, ..tones(Shade, Shade, Snow, Snow) },
    Cliff: Material { loose: true, ..tones(Night, Shade, Glacier, Snow) },
    /// Open water.
    Deep: Material { soft: true, joint: [Night, Night], ..all(Night) },
    /// A plate that is still under snow; joints run out into it.
    LandCrust: Material { soft: true, ..tones(Night, Shade, Shade, Snow) },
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
    Melt: Material { framed: true, rim: [Snow, Glacier], ..tones(Night, Shade, Night, Shade) },
    /// Pale growth in such a pan.
    Algae: Material { framed: true, rim: [Snow, Glacier], ..tones(Night, Shade, Shade, Glacier) },
    /// The wall of a terrace that is seen edge-on.
    Frost: tones(Shade, Glacier, Glacier, Snow),
    /// The black side of a needle.
    Needle: Material { needle: true, ..loose(Night) },
    /// Its blue side.
    NeedleLit: Material { needle: true, ..loose(Shade) },
    /// Its white tip.
    NeedleCap: Material { needle: true, ..loose(Snow) },
    /// The broken end of the pillar that fell against the cliff.
    Stump: Material { loose: true, ..tones(Shade, Shade, Glacier, Glacier) },
    /// The snow around the owner's roof on a drill, white in the shade too.
    Rim: Material { joint: [Snow, Snow], ..tones(Night, Shade, Snow, Snow) },
    /// The owner's roof on a drill.
    Box: Material { framed: true, rim: [Owner, Owner], part: Part::Box, ..shines(Owner) },
    /// Black columns of a base or a drill seen from far away.
    Reed: Material { loose: true, ..tones(Night, Night, Shade, Snow) },
    /// Blue ones.
    Flute: Material { loose: true, ..tones(Shade, Shade, Shade, Snow) },
    MarkRim: Material { ghost: true, ..loose(Shade) },
    /// These four are the same from every side.
    Steel: loose(Steel),
    Pale: loose(Pale),
    White: loose(Snow),
    Milk: loose(Frost),
    // The houses of the five races, `shapes/races.txt`. First the snow on their flat tops: the only thing on them that
    // gets a line where it stands before other snow.
    Cover: tones(Snow, Snow, Snow, Snow),
    /// Thin: in the shade the house shows.
    Dusting: tones(Pale, Pale, Pale, Snow),
    // What has one tone from every side.
    Ink: loose(Night),
    Slate: loose(Shade),
    Chill: loose(Glacier),
    /// It lies on a house where that is no flat top.
    Snow: loose(Snow),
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
    Slab: house(Night, Frost, Snow, Snow),
    Boulder: house(Dusk, Shade, Snow, Snow),
    Bastion: house(Dusk, Pale, Snow, Snow),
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
}
