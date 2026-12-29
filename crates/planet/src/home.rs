//! What a planet is like: its ground, its water, what grows there, its sky. A planet has twelve colours as that of ice
//! has: the four sides, and eight tones from dark to light in the same steps. Ground, buildings, units and interface are
//! painted with these eight, so on another planet all of them change together.

use kit::{PALETTE, Palette};

use crate::Colour::{self, Dusk, Frost, Glacier, Night, Pale, Shade, Snow, Steel};
use crate::build::world::{Race, Races};

/// The home of each race.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Home {
    /// Ice over basalt.
    #[default]
    Ice,
    /// One white skin that flows around black water, in a still light: white shell.
    Pearl,
    /// A wet, mossy highland under cloud, with woods of mushrooms: saucer monument.
    Moss,
    /// Black plates of lava, rivers of heat between them, under red air: stealth keep.
    Lava,
    /// Dunes over layered rock at dusk: desert fortress.
    Sand,
    /// A green moor in the storm, which bends all that grows and drives big waves: tether.
    Moor,
}

/// What the painter asks about a home.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub ice: bool,
    pub palette: Palette,
    /// The ground, in the light and in the shade.
    pub land: Colour,
    pub shade: Colour,
    /// The line around what stands on the ground: a low step, a high one.
    pub contact: [Colour; 2],
    /// The net of tiles from far away: on land, on water.
    pub net: [Colour; 2],
    /// The corners of the tiles from near.
    pub tick: Colour,
    pub sky: Colour,
    /// What the wind drives through the sky.
    pub drift: Colour,
    /// The edge of the air in the sun.
    pub rim: Colour,
    /// The side without sun.
    pub night: Colour,
    /// The ground of a tile where the chosen one can go, while all others are a step darker.
    pub reach: Colour,
    /// The head of a unit that has moved, and the rings around the tile a key means.
    pub done: Colour,
    pub ring: Colour,
}

/// Eight tones from dark to light, in the places of night, dusk, shade, steel, glacier, pale, frost and snow.
fn scale(tones: [u32; 8]) -> Palette {
    let mut palette = PALETTE;
    for (tone, hex) in [Night, Dusk, Shade, Steel, Glacier, Pale, Frost, Snow].into_iter().zip(tones) {
        palette[tone as usize] = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
    }
    palette
}

impl Home {
    pub const ALL: [(&str, Home); 6] = [
        ("ice", Home::Ice),
        ("pearl", Home::Pearl),
        ("moss", Home::Moss),
        ("lava", Home::Lava),
        ("sand", Home::Sand),
        ("moor", Home::Moor),
    ];

    /// Where the sides of these races meet: on the planet of the first one that is not basalt.
    pub fn of(races: Races) -> Home {
        let home = match races.into_iter().find(|race| *race != Race::Basalt) {
            Some(Race::Shell) => Home::Pearl,
            Some(Race::Saucer) => Home::Moss,
            Some(Race::Keep) => Home::Lava,
            Some(Race::Fortress) => Home::Sand,
            Some(Race::Tether) => Home::Moor,
            _ => Home::Ice,
        };
        if home.is_built() { home } else { Home::Ice }
    }

    /// Whether its ground, its water and its woods are drawn. Until then its race plays on ice.
    fn is_built(self) -> bool {
        matches!(self, Home::Ice | Home::Pearl | Home::Moss | Home::Sand | Home::Moor)
    }

    pub fn style(self) -> Style {
        let ice = Style {
            ice: self == Home::Ice,
            palette: PALETTE,
            land: Snow,
            shade: Shade,
            contact: [Glacier, Shade],
            net: [Glacier, Shade],
            tick: Glacier,
            sky: Glacier,
            drift: Glacier,
            rim: Snow,
            night: Shade,
            reach: Snow,
            done: Night,
            ring: Night,
        };
        match self {
            Home::Ice => ice,
            // graphite to white, with a breath of blue
            Home::Pearl => Style {
                palette: scale([
                    0x090b10, 0x1f2331, 0x363d52, 0x5f677a, 0x8d96a6, 0xb4bcc7, 0xdbe0e5, 0xfafcfe,
                ]),
                tick: Frost,
                net: [Pale, Dusk],
                ..ice
            },
            // black green to lichen; the concrete keeps out of it
            Home::Moss => Style {
                palette: scale([
                    0x030f0c, 0x0c2a22, 0x1e4736, 0x4e7155, 0x82988e, 0xb5b9aa, 0xccd39d, 0xf8f9ec,
                ]),
                land: Frost,
                reach: Frost,
                contact: [Steel, Shade],
                net: [Steel, Shade],
                tick: Steel,
                ..ice
            },
            // black over the wine and red of the air, then petrol to cold white; in the place of frost the hottest lava
            Home::Lava => Style {
                palette: scale([
                    0x08080e, 0x3a1927, 0x2f525f, 0x5e8795, 0x853a49, 0xaecccd, 0xdea388, 0xf5fcfb,
                ]),
                land: Night,
                shade: Night,
                contact: [Dusk, Shade],
                net: [Shade, Night],
                tick: Glacier,
                night: Dusk,
                // its ground cannot get darker, so there the others get lighter
                reach: Shade,
                done: Shade,
                ring: Snow,
                ..ice
            },
            // plum over burnt orange to sand
            Home::Sand => Style {
                palette: scale([
                    0x180814, 0x39192b, 0x672d3c, 0x92574c, 0xb88465, 0xd4ae86, 0xeed6ab, 0xfdf7e7,
                ]),
                land: Frost,
                reach: Frost,
                net: [Glacier, Shade],
                drift: Pale,
                ..ice
            },
            // slate for the storm, olive and sage for what grows, cream for the foam
            Home::Moor => Style {
                palette: scale([
                    0x070f14, 0x152832, 0x284749, 0x536b73, 0x848a56, 0xb1b685, 0xdbdcc0, 0xf8f4e8,
                ]),
                land: Pale,
                reach: Pale,
                contact: [Steel, Dusk],
                net: [Steel, Dusk],
                tick: Steel,
                sky: Steel,
                drift: Shade,
                night: Dusk,
                ..ice
            },
        }
    }

    /// The tone of the ground belongs to the ground: a house that has it takes the next one, or it would be lost there.
    pub fn house(self, tone: Colour) -> Colour {
        match (self, tone) {
            (Home::Moss | Home::Lava | Home::Sand | Home::Moor, Frost) => Snow,
            (Home::Moor, Pale) => Frost,
            (Home::Lava, Night) => Dusk,
            (Home::Lava, Dusk) => Shade,
            (Home::Lava, Shade | Glacier) => Steel,
            _ => tone,
        }
    }
}

#[cfg(test)]
mod tests {
    use kit::{Picture, Tone};

    use super::*;

    #[test]
    fn what_stands_on_the_sky_is_read_on_each_planet_by_day_and_by_night() {
        for (name, home) in Home::ALL {
            let style = home.style();
            for sky in [crate::steps::tone(style.sky as u8), Tone::Night] {
                let picture = Picture { palette: style.palette, sky, ..Picture::new(1, 1, sky) };
                let [ink, quiet] = picture.ink();
                assert!(picture.contrast(ink, sky) > 4.5, "{name}: words on {sky:?}");
                assert!(picture.contrast(quiet, sky) > 3., "{name}: quiet words on {sky:?}");
            }
        }
    }
}
