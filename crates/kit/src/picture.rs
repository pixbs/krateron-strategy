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
    /// Left, top, width and height of a part that shows another planet, and the colours that count there.
    pub window: Option<([i32; 4], Palette)>,
}

impl Picture {
    pub fn new(width: usize, height: usize, tone: Tone) -> Self {
        Self {
            width,
            height,
            tones: vec![tone; width * height],
            palette: PALETTE,
            sky: Tone::Glacier,
            window: None,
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
        let Some((_, palette)) = &self.window else { return };
        for (i, tone) in self.tones.iter().enumerate().filter(|(i, _)| self.in_window(*i)) {
            out[4 * i..4 * i + 3].copy_from_slice(&palette[*tone as usize]);
        }
    }

    /// Whether the pixel with this index lies in the window.
    pub fn in_window(&self, index: usize) -> bool {
        let (x, y) = ((index % self.width) as i32, (index / self.width) as i32);
        self.window.is_some_and(|([left, top, width, height], _)| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    }

    /// Nothing but this sky, in the colours of ice.
    pub fn clear(&mut self, sky: Tone) {
        self.tones.fill(sky);
        (self.palette, self.sky, self.window) = (PALETTE, sky, None);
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
        let other = [[1, 2, 3]; 12];
        // It hangs over the right edge.
        picture.window = Some(([2, 1, 5, 1], other));
        let mut after = Vec::new();
        picture.rgba(&mut after);
        assert_eq!((&after[..20], &after[20..]), (&before[..20], &[1, 2, 3, 255][..]));
        picture.clear(Tone::Snow);
        picture.rgba(&mut after);
        assert_eq!(after, before);
    }
}
