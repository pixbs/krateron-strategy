//! What a planet is like: its ground and its colours, chosen apart. The ground is what lies and grows there, its water
//! and its sky. The colours are twelve, as those of ice are: the four sides, and eight tones from dark to light in the same
//! steps. Ground, buildings, units and interface are painted with these eight, so in other colours all of them change
//! together.

use kit::{PALETTE, Palette};

use crate::Colour::{self, Dusk, Frost, Glacier, Night, Pale, Shade, Snow, Steel};
use crate::build::world::{Look, Race};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ground {
    /// Ice over basalt.
    #[default]
    Ice,
    /// One skin that flows around still water.
    Pearl,
    /// A wet, mossy highland under cloud, with woods of mushrooms.
    Moss,
    /// Black plates of lava, rivers of heat between them.
    Lava,
    /// Dunes over layered rock.
    Sand,
    /// A moor in the storm, which bends all that grows and drives big waves.
    Moor,
}

impl Ground {
    pub const ALL: [(&str, Ground); 6] = [
        ("ice", Ground::Ice),
        ("pearl", Ground::Pearl),
        ("moss", Ground::Moss),
        ("lava", Ground::Lava),
        ("sand", Ground::Sand),
        ("moor", Ground::Moor),
    ];

    pub fn named(word: &str) -> Option<Ground> {
        Self::ALL.iter().find(|(name, _)| *name == word).map(|(_, ground)| *ground)
    }
}

/// The eight tones that belong to no side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Colours {
    #[default]
    Ice,
    /// Graphite to white, with a breath of blue.
    Pearl,
    /// Black green to lichen; the concrete keeps out of it.
    Moss,
    /// Black over the wine and red of the air, then petrol to cold white; in the place of frost the hottest lava.
    Lava,
    /// Plum over burnt orange to sand.
    Sand,
    /// Slate for the storm, olive and sage for what grows, cream for the foam.
    Moor,
}

impl Colours {
    pub const ALL: [(&str, Colours); 6] = [
        ("ice", Colours::Ice),
        ("pearl", Colours::Pearl),
        ("moss", Colours::Moss),
        ("lava", Colours::Lava),
        ("sand", Colours::Sand),
        ("moor", Colours::Moor),
    ];

    pub fn named(word: &str) -> Option<Colours> {
        Self::ALL.iter().find(|(name, _)| *name == word).map(|(_, colours)| *colours)
    }

    pub fn palette(self) -> Palette {
        scale(match self {
            Colours::Ice => return PALETTE,
            Colours::Pearl => {
                [0x090b10, 0x1f2331, 0x363d52, 0x5f677a, 0x8d96a6, 0xb4bcc7, 0xdbe0e5, 0xfafcfe]
            }
            Colours::Moss => [0x030f0c, 0x0c2a22, 0x1e4736, 0x4e7155, 0x82988e, 0xb5b9aa, 0xccd39d, 0xf8f9ec],
            Colours::Lava => [0x08080e, 0x3a1927, 0x2f525f, 0x5e8795, 0x853a49, 0xaecccd, 0xdea388, 0xf5fcfb],
            Colours::Sand => [0x180814, 0x39192b, 0x672d3c, 0x92574c, 0xb88465, 0xd4ae86, 0xeed6ab, 0xfdf7e7],
            Colours::Moor => [0x070f14, 0x152832, 0x284749, 0x536b73, 0x848a56, 0xb1b685, 0xdbdcc0, 0xf8f4e8],
        })
    }
}

/// A ground in its colours. The home of each race has those that are its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Home {
    pub ground: Ground,
    pub colours: Colours,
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

/// The names the game says until #883 is done.
#[allow(non_upper_case_globals)]
impl Home {
    pub const Ice: Home = Home::ICE;
    pub const Pearl: Home = Home::PEARL;
    pub const Moss: Home = Home::MOSS;
    pub const Lava: Home = Home::LAVA;
    pub const Sand: Home = Home::SAND;
    pub const Moor: Home = Home::MOOR;
}

/// Pairs in which words or a side are hard to see. No level names them.
const UNREAD: [(Ground, Colours); 6] = [
    // on olive
    (Ground::Ice, Colours::Moor),
    (Ground::Pearl, Colours::Moor),
    (Ground::Moss, Colours::Moor),
    (Ground::Lava, Colours::Moor),
    (Ground::Sand, Colours::Moor),
    // on petrol
    (Ground::Moor, Colours::Lava),
];

impl Home {
    pub const ICE: Home = Home { ground: Ground::Ice, colours: Colours::Ice };
    /// Of the white shell.
    pub const PEARL: Home = Home { ground: Ground::Pearl, colours: Colours::Pearl };
    /// Of the saucer monument.
    pub const MOSS: Home = Home { ground: Ground::Moss, colours: Colours::Moss };
    /// Of the stealth keep.
    pub const LAVA: Home = Home { ground: Ground::Lava, colours: Colours::Lava };
    /// Of the desert fortress.
    pub const SAND: Home = Home { ground: Ground::Sand, colours: Colours::Sand };
    /// Of the tether.
    pub const MOOR: Home = Home { ground: Ground::Moor, colours: Colours::Moor };

    /// In the order of `Ground::ALL`.
    pub const ALL: [(&str, Home); 6] = [
        ("ice", Home::ICE),
        ("pearl", Home::PEARL),
        ("moss", Home::MOSS),
        ("lava", Home::LAVA),
        ("sand", Home::SAND),
        ("moor", Home::MOOR),
    ];

    /// Where one plays against these rivals: on the planet of the first one that is not basalt.
    pub fn of(rivals: &[Look]) -> Home {
        match rivals.iter().map(|rival| rival.buildings).find(|race| *race != Race::Basalt) {
            Some(Race::Shell) => Home::PEARL,
            Some(Race::Saucer) => Home::MOSS,
            Some(Race::Keep) => Home::LAVA,
            Some(Race::Fortress) => Home::SAND,
            Some(Race::Tether) => Home::MOOR,
            _ => Home::ICE,
        }
    }

    /// The same with the ground and the colours that a level names.
    pub fn told(self, ground: Option<&str>, colours: Option<&str>) -> Result<Home, String> {
        let home = Home {
            ground: match ground {
                Some(word) => Ground::named(word).ok_or(format!("there is no ground `{word}`"))?,
                None => self.ground,
            },
            colours: match colours {
                Some(word) => Colours::named(word).ok_or(format!("there are no colours `{word}`"))?,
                None => self.colours,
            },
        };
        if home.is_unread() {
            return Err(format!("words or sides are hard to see on `{}`", home.name()));
        }
        Ok(home)
    }

    pub fn is_unread(self) -> bool {
        UNREAD.contains(&(self.ground, self.colours))
    }

    /// `moss`, or `moss/sand` where the colours are not its own.
    pub fn named(word: &str) -> Option<Home> {
        let (ground, colours) = word.split_once('/').unwrap_or((word, word));
        let own = Self::ALL[Ground::named(ground)? as usize].1;
        Some(Home { colours: Colours::named(colours).unwrap_or(own.colours), ..own })
    }

    pub fn name(self) -> String {
        let (name, own) = Self::ALL[self.ground as usize];
        match Colours::ALL[self.colours as usize].0 {
            _ if self == own => name.into(),
            colours => format!("{name}/{colours}"),
        }
    }

    pub fn style(self) -> Style {
        let ice = Style {
            ice: self.ground == Ground::Ice,
            palette: self.colours.palette(),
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
        match self.ground {
            Ground::Ice => ice,
            Ground::Pearl => Style { tick: Frost, net: [Pale, Dusk], ..ice },
            Ground::Moss => Style {
                land: Frost,
                reach: Frost,
                contact: [Steel, Shade],
                net: [Steel, Shade],
                tick: Steel,
                ..ice
            },
            Ground::Lava => Style {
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
            Ground::Sand => Style { land: Frost, reach: Frost, net: [Glacier, Shade], drift: Pale, ..ice },
            Ground::Moor => Style {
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
        match (self.ground, tone) {
            (Ground::Moss | Ground::Lava | Ground::Sand | Ground::Moor, Frost) => Snow,
            (Ground::Moor, Pale) => Frost,
            (Ground::Lava, Night) => Dusk,
            (Ground::Lava, Dusk) => Shade,
            (Ground::Lava, Shade | Glacier) => Steel,
            _ => tone,
        }
    }
}

#[cfg(test)]
mod tests {
    use kit::{Picture, Tone};

    use super::*;

    /// A colour where equal steps look equal: OKLab.
    fn seen(rgb: [u8; 3]) -> [f64; 3] {
        let [r, g, b] = rgb.map(|v| {
            let v = f64::from(v) / 255.;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        });
        let l = (0.412_221_5 * r + 0.536_332_5 * g + 0.051_446 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_397 * b).cbrt();
        let s = (0.088_302_5 * r + 0.281_718_8 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_3 * l + 0.793_617_8 * m - 0.004_072 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904 * l + 0.782_771_8 * m - 0.808_675_8 * s,
        ]
    }

    fn apart(one: [u8; 3], two: [u8; 3]) -> f64 {
        let (one, two) = (seen(one), seen(two));
        (0..3).map(|k| (one[k] - two[k]).powi(2)).sum::<f64>().sqrt()
    }

    /// What is hard to see on this planet.
    fn faults(home: Home) -> Vec<String> {
        let style = home.style();
        let mut faults = Vec::new();
        for sky in [crate::steps::tone(style.sky as u8), Tone::Night] {
            let picture = Picture { palette: style.palette, sky, ..Picture::new(1, 1, sky) };
            let [ink, quiet] = picture.ink();
            for (words, tone, least) in [("words", ink, 4.5), ("quiet words", quiet, 3.)] {
                let contrast = picture.contrast(tone, sky);
                if contrast <= least {
                    faults.push(format!("{words} on {sky:?}: {contrast:.1}"));
                }
            }
        }
        for ground in [style.land, style.shade, style.night] {
            for side in 0..4 {
                let side = Tone::side(side);
                let apart = apart(style.palette[side as usize], style.palette[ground as usize]);
                // yellow on the sand of the desert fortress has .11
                if apart < 0.1 {
                    faults.push(format!("{side:?} on {ground:?}: {apart:.2}"));
                }
            }
        }
        faults
    }

    #[test]
    fn words_and_sides_are_seen_on_each_ground_in_all_colours_but_those_of_the_list() {
        for (_, ground) in Ground::ALL {
            for (_, colours) in Colours::ALL {
                let home = Home { ground, colours };
                let faults = faults(home);
                assert_eq!(home.is_unread(), !faults.is_empty(), "{}: {faults:?}", home.name());
            }
        }
    }

    #[test]
    fn a_planet_is_found_by_its_name_and_by_the_words_of_a_level() {
        for (at, (name, home)) in Home::ALL.into_iter().enumerate() {
            assert_eq!((Ground::ALL[at].1, Colours::ALL[at].1), (home.ground, home.colours));
            assert_eq!((home.name().as_str(), Home::named(name)), (name, Some(home)));
        }
        let mixed = Home { ground: Ground::Moss, colours: Colours::Sand };
        assert_eq!((mixed.name().as_str(), Home::named("moss/sand")), ("moss/sand", Some(mixed)));
        assert_eq!([Home::named("moss/cheese"), Home::named("cheese/moss")], [Some(Home::MOSS), None]);
        assert_eq!(Home::LAVA.told(None, None), Ok(Home::LAVA));
        assert_eq!(Home::ICE.told(Some("moss"), Some("sand")), Ok(mixed));
        assert_eq!(Home::MOSS.told(None, Some("sand")), Ok(mixed));
        assert!(
            Home::ICE.told(Some("cheese"), None).is_err() && Home::ICE.told(None, Some("cheese")).is_err()
        );
    }
}
