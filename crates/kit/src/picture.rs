//! One small picture in twelve colours. Planet and interface share it, so they share its pixels.

/// The four tones of basalt, the four sides, and four tones for buildings and units of the five races and bare
/// ice: `art/basalt/STYLE.md`, section 4. There is no other colour.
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

/// From this contrast on small letters are read.
const READ: f32 = 3.2;

/// Tones row by row, from the upper left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub tones: Vec<Tone>,
    pub palette: Palette,
    /// What stands free stands on this.
    pub sky: Tone,
    /// The colours of other planets that are seen in it too, and which of them each pixel has, from 1 on. 0 is its own.
    /// Nothing of both where there is no other.
    pub windows: Vec<Palette>,
    pub of: Vec<u8>,
}

impl Picture {
    pub fn new(width: usize, height: usize, tone: Tone) -> Self {
        Self {
            width,
            height,
            tones: vec![tone; width * height],
            palette: PALETTE,
            sky: Tone::Glacier,
            windows: Vec::new(),
            of: Vec::new(),
        }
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
        for (i, (tone, of)) in self.tones.iter().zip(&self.of).enumerate().filter(|(_, (_, of))| **of > 0) {
            out[4 * i..4 * i + 3].copy_from_slice(&self.windows[usize::from(*of) - 1][*tone as usize]);
        }
    }

    /// From now on another planet is seen here: its colours count for what `is_seen` of this place, which is left, top,
    /// width and height. It is asked from the upper left of the place.
    pub fn open(
        &mut self,
        [left, top, width, height]: [i32; 4],
        palette: Palette,
        is_seen: impl Fn(i32, i32) -> bool,
    ) {
        self.of.resize(self.tones.len(), 0);
        let of = match self.windows.iter().position(|one| *one == palette) {
            Some(at) => at,
            None => {
                self.windows.push(palette);
                self.windows.len() - 1
            }
        };
        for (x, y) in
            (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|(x, y)| is_seen(*x, *y))
        {
            if let Some(i) = self.index(left + x, top + y) {
                self.of[i] = of as u8 + 1;
            }
        }
    }

    /// The colours in it, its own first, and which of them a pixel has.
    pub fn palettes(&self) -> impl Iterator<Item = &Palette> {
        [&self.palette].into_iter().chain(&self.windows)
    }

    pub fn palette_of(&self, index: usize) -> u8 {
        self.of.get(index).copied().unwrap_or(0)
    }

    /// Nothing but this sky, in the colours of ice.
    pub fn clear(&mut self, sky: Tone) {
        self.tones.fill(sky);
        (self.palette, self.sky) = (PALETTE, sky);
        self.windows.clear();
        self.of.clear();
    }

    /// Whether light letters are read better on the sky than dark ones.
    pub fn is_dark(&self) -> bool {
        self.contrast(Tone::Snow, self.sky) > self.contrast(Tone::Night, self.sky)
    }

    /// Letters that stand on the sky, and quieter ones: light where the sky is dark.
    pub fn ink(&self) -> [Tone; 2] {
        if self.is_dark() { [Tone::Snow, self.quiet(self.sky)] } else { [Tone::Night, Tone::Shade] }
    }

    /// Quieter than snow, and still read on this dark ground: glacier, unless a planet has a dark one.
    pub fn quiet(&self, ground: Tone) -> Tone {
        let read = |tone: &Tone| self.contrast(*tone, ground) > READ;
        [Tone::Glacier, Tone::Pale, Tone::Frost].into_iter().find(read).unwrap_or(Tone::Snow)
    }

    /// From 1 for the same to about 20 for black and white.
    pub fn contrast(&self, a: Tone, b: Tone) -> f32 {
        let light = |tone: Tone| {
            let [r, g, b] = self.palette[tone as usize].map(|v| (f32::from(v) / 255.).powf(2.2));
            0.2 * r + 0.7 * g + 0.1 * b + 0.05
        };
        light(a).max(light(b)) / light(a).min(light(b))
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.width && y < self.height).then_some(y * self.width + x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_has_its_own_colours_and_the_rest_keeps_them() {
        let mut picture = Picture::new(3, 2, Tone::Snow);
        let mut before = Vec::new();
        picture.rgba(&mut before);
        // The first hangs over the right edge, of the second only the left pixel is seen.
        picture.open([2, 1, 5, 1], [[1, 2, 3]; 12], |_, _| true);
        picture.open([0, 1, 2, 1], [[4, 5, 6]; 12], |x, _| x == 0);
        let mut after = Vec::new();
        picture.rgba(&mut after);
        assert_eq!(after[..12], before[..12]);
        assert_eq!(after[12..], [&[4, 5, 6, 255], &before[16..20], &[1, 2, 3, 255]].concat());
        assert_eq!((3..6).map(|i| picture.palette_of(i)).collect::<Vec<_>>(), [2, 0, 1]);
        picture.clear(Tone::Snow);
        picture.rgba(&mut after);
        assert_eq!(after, before);
    }
}
