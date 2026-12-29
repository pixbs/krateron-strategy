//! One small picture in twelve colours. Planet and interface share it, so they share its pixels.

/// The four tones of basalt, the four sides, and four tones for buildings of the five races and bare ice: `art/basalt/STYLE.md`,
/// section 4. There is no other colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Tone {
    Night,
    Shade,
    Glacier,
    Snow,
    Red,
    Yellow,
    Green,
    Blue,
    Dusk,
    Steel,
    Pale,
    Frost,
}

impl Tone {
    pub const ALL: [Tone; 12] = [
        Tone::Night,
        Tone::Shade,
        Tone::Glacier,
        Tone::Snow,
        Tone::Red,
        Tone::Yellow,
        Tone::Green,
        Tone::Blue,
        Tone::Dusk,
        Tone::Steel,
        Tone::Pale,
        Tone::Frost,
    ];

    /// The colour of a side: 0 red, 1 yellow, 2 green, 3 blue.
    pub fn side(side: u8) -> Tone {
        Tone::ALL[4 + usize::from(side & 3)]
    }
}

/// Red, green, blue of each [`Tone`].
pub type Palette = [[u8; 3]; 12];

/// That of the planet of ice, and of all that is on no planet. The others have eight tones of their own in the same steps
/// from dark to light; the four sides never change.
pub const PALETTE: Palette = [
    [0x0c, 0x0a, 0x1e],
    [0x36, 0x3a, 0x82],
    [0x5f, 0x98, 0xa8],
    [0xef, 0xf9, 0xf7],
    [0xff, 0x3b, 0x3b],
    [0xff, 0xc2, 0x2e],
    [0x35, 0xcf, 0x6e],
    [0x1f, 0x7d, 0xff],
    [0x21, 0x1f, 0x50],
    [0x4a, 0x68, 0x96],
    [0x8f, 0xba, 0xc4],
    [0xc3, 0xdc, 0xdf],
];

/// Tones row by row, from the upper left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub tones: Vec<Tone>,
    pub palette: Palette,
    /// What stands free stands on this.
    pub sky: Tone,
}

impl Picture {
    pub fn new(width: usize, height: usize, tone: Tone) -> Self {
        Self { width, height, tones: vec![tone; width * height], palette: PALETTE, sky: Tone::Glacier }
    }

    /// None outside the picture.
    pub fn at(&self, x: i32, y: i32) -> Option<Tone> {
        self.index(x, y).map(|i| self.tones[i])
    }

    /// Does nothing outside the picture.
    pub fn set(&mut self, x: i32, y: i32, tone: Tone) {
        if let Some(i) = self.index(x, y) {
            self.tones[i] = tone;
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, width: i32, height: i32, tone: Tone) {
        for row in y..y + height {
            for column in x..x + width {
                self.set(column, row, tone);
            }
        }
    }

    /// Red, green, blue, alpha for each pixel, as canvases and textures want them.
    pub fn rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        out.extend(self.tones.iter().flat_map(|tone| {
            let [r, g, b] = self.palette[*tone as usize];
            [r, g, b, 255]
        }));
    }

    /// Letters that stand on the sky, and quieter ones: light where the sky is dark.
    pub fn ink(&self) -> [Tone; 2] {
        let [r, g, b] = self.palette[self.sky as usize].map(u32::from);
        if 2 * r + 7 * g + b < 1150 { [Tone::Snow, Tone::Pale] } else { [Tone::Night, Tone::Shade] }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.width && y < self.height).then_some(y * self.width + x)
    }
}
