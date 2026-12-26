//! From the screen of a device to the size of the picture.

use kit::{Picture, Tone};

/// The picture is at least this wide, so five columns fit side by side.
const NARROWEST: u32 = 260;
/// About so many pixels are drawn on every screen: `docs/interface.md`, "The size of a pixel".
const PIXELS: u32 = 140_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    /// Screen pixels.
    pub width: u32,
    pub height: u32,
    /// Screen pixels for each point of the system: 3 on many phones.
    pub density: f32,
    /// Points the device covers: top, right, bottom, left.
    pub covered: [f32; 4],
}

impl Default for Screen {
    fn default() -> Self {
        Self { width: 390, height: 844, density: 1.0, covered: [0.0; 4] }
    }
}

impl Screen {
    /// Screen pixels for each pixel of the picture, always a whole number.
    pub fn scale(&self) -> u32 {
        let area = u64::from(self.width) * u64::from(self.height) / u64::from(PIXELS);
        (area.isqrt() as u32).min(self.width / NARROWEST).max(1)
    }

    pub(crate) fn picture(&self) -> Picture {
        let scale = self.scale();
        let pixels = |length: u32| length.div_ceil(scale).max(1) as usize;
        Picture::new(pixels(self.width), pixels(self.height), Tone::Glacier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_covers_the_screen_in_whole_pixels() {
        for (width, height, scale) in
            [(780, 1688, 3), (1170, 2532, 4), (1640, 2360, 5), (1440, 900, 3), (1920, 1080, 3)]
        {
            let screen = Screen { width, height, ..Screen::default() };
            assert_eq!(screen.scale(), scale, "{width} x {height}");
            let picture = screen.picture();
            assert!(picture.width as u32 * scale >= width && picture.height as u32 * scale >= height);
        }
    }
}
