//! What the parts share: places, numbers with their signs, and the tiles of the skills.

use crate::plate::framed;
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

pub const WIDTH: i32 = 52;

/// From the front corner of a top to its back corner.
const DEEP: i32 = 34;

/// Left, top, width, height in pixels of the picture.
pub type Place = [i32; 4];

/// Where a finger hits a part: at least 44 points of the system each way, around its middle.
/// `points`: how many of them a pixel of the picture is.
pub fn finger([x, y, width, height]: Place, points: f32) -> Place {
    let least = (44.0 / points).ceil() as i32;
    let (wide, high) = (width.max(least), height.max(least));
    [x - (wide - width) / 2, y - (high - height) / 2, wide, high]
}

/// A number with its sign, for what is added or missing.
pub fn signed(number: i32) -> String {
    format!("{}{}", if number < 0 { '-' } else { '+' }, number.abs())
}

/// A word, a number or a sign on a tag.
#[derive(Clone, Debug)]
pub struct Piece {
    what: What,
    gap: Option<i32>,
    tone: Option<Tone>,
}

#[derive(Clone, Debug)]
enum What {
    Text(String),
    Sign(&'static Sprite),
}

impl Piece {
    /// In letters as large as the part has them.
    pub fn text(text: impl Into<String>) -> Self {
        Self { what: What::Text(text.into()), gap: None, tone: None }
    }

    pub fn sign(sign: &'static Sprite) -> Self {
        Self { what: What::Sign(sign), gap: None, tone: None }
    }

    /// So many pixels to the piece before it, instead of the usual.
    pub fn after(self, gap: i32) -> Self {
        Self { gap: Some(gap), ..self }
    }

    pub(crate) fn tone(self, tone: Tone) -> Self {
        Self { tone: Some(tone), ..self }
    }

    fn width(&self, big: bool) -> i32 {
        match &self.what {
            What::Text(text) => text::width(text, big),
            What::Sign(sign) => sign.width,
        }
    }
}

/// Pieces side by side, each in the middle of the height.
pub(crate) struct Row<'a> {
    pub pieces: &'a [Piece],
    pub big: bool,
    pub tone: Tone,
    pub paint: Paint,
}

impl Row<'_> {
    fn gap(&self, index: usize) -> i32 {
        let usual = if self.big { 4 } else { 3 };
        if index == 0 { 0 } else { self.pieces[index].gap.unwrap_or(usual) }
    }

    pub fn width(&self) -> i32 {
        self.pieces.iter().enumerate().map(|(i, piece)| self.gap(i) + piece.width(self.big)).sum()
    }

    pub fn draw(&self, picture: &mut Picture, mut x: i32, y: i32, height: i32) {
        for (i, piece) in self.pieces.iter().enumerate() {
            x += self.gap(i);
            match &piece.what {
                What::Text(text) => {
                    let y = y + (height - if self.big { 18 } else { 9 }).div_euclid(2);
                    text::line(picture, text, x, y, self.big, piece.tone.unwrap_or(self.tone));
                }
                What::Sign(sign) => {
                    sign.draw(picture, x, y + (height - sign.height).div_euclid(2), self.paint);
                }
            }
            x += piece.width(self.big);
        }
    }
}

/// The plate of a tag.
pub(crate) fn plate(picture: &mut Picture, place: Place, off: bool) {
    framed(picture, place, if off { Tone::Glacier } else { Tone::Snow }, Tone::Night);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Ready,
    /// Nothing can be done with it.
    Dark,
}

/// The top of a tile with a front of 3, as the tree of the skills has it.
#[derive(Clone, Debug)]
pub struct Top {
    /// What it carries, drawn together with its ice: a sprite of the tiles, the units or the figures.
    pub stands: &'static Sprite,
    /// A big sign that lies on the ice.
    pub sign: Option<&'static Sprite>,
    pub state: State,
    /// The ring in the colour of the player: it is chosen.
    pub ring: bool,
}

impl Top {
    pub fn new(stands: &'static Sprite) -> Self {
        Self { stands, sign: None, state: State::Ready, ring: false }
    }

    /// `front` is the row of its front corner.
    pub fn draw(&self, picture: &mut Picture, x: i32, front: i32) {
        let y = front - self.stands.height + 2;
        self.stands.draw(picture, x, y, Paint::default());
        for i in 0..WIDTH {
            if let Some(tone) = self.stands.tone(i, self.stands.height - 1, Paint::default()) {
                picture.fill(x + i, front + 2, 1, 3, tone);
            }
        }
        if self.state == State::Dark {
            self.stands.draw(picture, x, y, Paint { look: Look::Dark, ..Paint::default() });
            // Its strips begin in a fold under the ice: so the pictures of the skills have it.
            for i in 0..WIDTH {
                let up = (26 - (i - 26).abs()) / 3;
                if let Some(tone) = tile("side-dark").tone(i, 0, Paint::default()) {
                    picture.fill(x + i, front + 2 - up, 1, 3 + up, tone);
                }
            }
        }
        if self.ring {
            rings(picture, x, front, Tone::side(0), &[2, 3]);
        }
        if let Some(sign) = self.sign {
            let ink = Paint { ink: Some(Tone::Night), ..Paint::default() };
            sign.draw(picture, x + 26 - (sign.width + 1) / 2, front - 17 - sign.height / 2, ink);
        }
    }
}

fn tile(name: &str) -> &'static Sprite {
    Sheet::Tiles.sprite(name).expect("the file has this tile")
}

/// Rings on the ice, each so many pixels from its edge.
fn rings(picture: &mut Picture, x: i32, front: i32, tone: Tone, from_edge: &[i32]) {
    for &inward in from_edge {
        let shift = (inward * 7 + 5) / 10;
        for i in 0..WIDTH {
            let aside = if i < 26 { 25 - i } else { i - 26 };
            if aside >= 26 - inward {
                continue;
            }
            let (top, low) = (front - DEEP + aside / 3 + shift, front - 1 - aside / 3 - shift);
            picture.set(x + i, top, tone);
            picture.set(x + i, low, tone);
            if aside == 25 - inward {
                picture.fill(x + i, top, 1, low - top, tone);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_has_room_on_a_phone_but_a_large_part_stays_as_it_is() {
        assert_eq!(finger([236, 66, 14, 18], 1.5), [228, 60, 30, 30]);
        assert_eq!(finger([0, 400, 52, 108], 1.5), [0, 400, 52, 108]);
    }
}
