//! Columns and their tags: the parts everything stands on. A height is that of the front corner of
//! the top above the lower edge, so whoever draws a column says how far it is up.

use crate::plate::framed;
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

pub const WIDTH: i32 = 52;
/// What a pressed column adds to its height, and one under the pointer or with the focus.
pub const PRESSED: i32 = -4;
pub const OVER: i32 = 2;

/// From the front corner of a top to its back corner.
const DEEP: i32 = 34;
const TAG: i32 = 46;

fn price_height(big: bool) -> i32 {
    if big { 24 } else { 15 }
}

fn change_height(big: bool) -> i32 {
    if big { 13 } else { 12 }
}

/// How high a column stands that can do nothing. `covered`: pixels the device covers below.
pub fn down(big: bool, covered: i32) -> i32 {
    covered + 3 + price_height(big) + change_height(big) + 3
}

/// How high a column stands that can do something.
pub fn up(big: bool, covered: i32) -> i32 {
    down(big, covered) + 14
}

/// Left, top, width, height in pixels of the picture.
pub type Place = [i32; 4];

/// Where a finger hits a part: at least 44 points of the system each way, around its middle.
/// `points`: how many of them a pixel of the picture is.
pub fn finger([x, y, width, height]: Place, points: f32) -> Place {
    let least = (44.0 / points).ceil() as i32;
    let (wide, high) = (width.max(least), height.max(least));
    [x - (wide - width) / 2, y - (high - height) / 2, wide, high]
}

/// Where a finger hits a column that rests at this height: from 8 above its top to the lower edge.
pub fn place(picture: &Picture, x: i32, height: i32) -> Place {
    let high = height + DEEP + 8;
    [x, picture.height as i32 - high, WIDTH, high]
}

/// The part of [`place`] that is the front with its tag, for a tag with a tap of its own.
pub fn front(picture: &Picture, x: i32, height: i32) -> Place {
    [x, picture.height as i32 - height, WIDTH, height]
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
    Small(String),
    Sign(&'static Sprite),
}

impl Piece {
    /// In letters as large as the part has them.
    pub fn text(text: impl Into<String>) -> Self {
        Self { what: What::Text(text.into()), gap: None, tone: None }
    }

    /// In small letters everywhere.
    pub fn small(text: impl Into<String>) -> Self {
        Self { what: What::Small(text.into()), gap: None, tone: None }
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
            What::Small(text) => text::width(text, false),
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
            let mut write = |text: &str, big: bool| {
                let y = y + (height - if big { 18 } else { 9 }).div_euclid(2);
                text::line(picture, text, x, y, big, piece.tone.unwrap_or(self.tone));
            };
            match &piece.what {
                What::Text(text) => write(text, self.big),
                What::Small(text) => write(text, false),
                What::Sign(sign) => {
                    sign.draw(picture, x, y + (height - sign.height).div_euclid(2), self.paint);
                }
            }
            x += piece.width(self.big);
        }
    }

    fn centred(&self, picture: &mut Picture, middle: i32, y: i32, height: i32) {
        self.draw(picture, middle - (self.width() + 1) / 2, y, height);
    }
}

/// The plate of a tag.
pub(crate) fn plate(picture: &mut Picture, place: Place, off: bool) {
    framed(picture, place, if off { Tone::Glacier } else { Tone::Snow }, Tone::Night);
}

/// What stands on the front of a column.
#[derive(Clone, Debug, Default)]
pub struct Tag {
    /// On ice.
    pub price: Vec<Piece>,
    /// What it changes a turn, on night. Empty: this plate is not there.
    pub change: Vec<Piece>,
}

impl Tag {
    fn draw(&self, picture: &mut Picture, middle: i32, y: i32, big: bool, off: bool, side: u8) {
        let (x, high) = (middle - TAG / 2, price_height(big));
        plate(picture, [x, y, TAG, high], off);
        let (tone, look) = if off { (Tone::Shade, Look::Off) } else { (Tone::Night, Look::Plain) };
        let paint = Paint { side, look, ink: None };
        Row { pieces: &self.price, big, tone, paint }.centred(picture, middle, y, high);
        if self.change.is_empty() {
            return;
        }
        picture.fill(x, y + high, TAG, change_height(big), Tone::Night);
        let (tone, look) = if off { (Tone::Shade, Look::OffOnNight) } else { (Tone::Snow, Look::Plain) };
        let row = Row { pieces: &self.change, big: false, tone, paint: Paint { side, look, ink: None } };
        row.centred(picture, middle, y + high - 1, change_height(big));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Ready,
    /// Nothing can be done with it.
    Dark,
    /// What stands on it is no more.
    Lost,
    /// It can be pressed, but not paid: only its tag is off.
    Waits,
}

#[derive(Clone, Debug)]
pub struct Column {
    /// What it carries, drawn together with its top: a sprite of the tiles or the units.
    pub stands: &'static Sprite,
    /// A big sign that lies on the ice.
    pub sign: Option<&'static Sprite>,
    pub state: State,
    /// Two rings of night.
    pub chosen: bool,
    /// The ring in the colour of the side: tap here.
    pub ring: bool,
    /// How far light has climbed in the front, from the lower edge.
    pub light: i32,
    pub side: u8,
    pub tag: Option<Tag>,
    /// How far the tag has sunk.
    pub sunk: i32,
    /// Whether the screen has big letters.
    pub big: bool,
}

impl Column {
    pub fn new(stands: &'static Sprite, big: bool) -> Self {
        Self {
            stands,
            sign: None,
            state: State::Ready,
            chosen: false,
            ring: false,
            light: 0,
            side: 0,
            tag: None,
            sunk: 0,
            big,
        }
    }

    pub fn draw(&self, picture: &mut Picture, x: i32, height: i32) {
        let floor = picture.height as i32;
        let front = floor - height;
        sky(picture, self.stands, x, front - self.stands.height + 2);
        self.stand(picture, x, front, floor, false);
        if let Some(tag) = &self.tag {
            let off = matches!(self.state, State::Dark | State::Waits);
            tag.draw(picture, x + 26, front + 3 + self.sunk, self.big, off, self.side);
        }
    }

    /// Only the top with a front of 3, as the skills have it. `front` is the row of its front corner.
    /// Without the tag, and with a slimmer ring.
    pub fn top(&self, picture: &mut Picture, x: i32, front: i32) {
        self.stand(picture, x, front, front + 5, true);
    }

    /// All but the tag, its front down to the row `floor`. `slim`: as [`Column::top`] has it.
    fn stand(&self, picture: &mut Picture, x: i32, front: i32, floor: i32, slim: bool) {
        let side = Paint { side: self.side, ..Paint::default() };
        let y = front - self.stands.height + 2;
        self.stands.draw(picture, x, y, side);
        for i in 0..WIDTH {
            if let Some(tone) = self.stands.tone(i, self.stands.height - 1, side) {
                picture.fill(x + i, front + 2, 1, floor - front - 2, tone);
            }
        }
        match self.state {
            State::Ready | State::Waits => {}
            State::Dark if slim => {
                self.stands.draw(picture, x, y, Paint { look: Look::Dark, ..side });
                // Its strips begin in a fold under the ice: so the pictures of the skills have it.
                for i in 0..WIDTH {
                    let up = (26 - (i - 26).abs()) / 3;
                    if let Some(tone) = tile("side-dark").tone(i, 0, side) {
                        picture.fill(x + i, front + 2 - up, 1, 3 + up, tone);
                    }
                }
            }
            State::Dark => self.fade(picture, x, front, floor, Look::Dark, "side-dark"),
            State::Lost => self.fade(picture, x, front, floor, Look::Out, "plain"),
        }
        let light = Tone::side(self.side);
        let top = (front + 1).max(floor - self.light);
        picture.fill(x + 25, top, 2, floor - top, light);
        if self.chosen {
            rings(picture, x, front, Tone::Night, &[3, 5]);
        }
        if self.ring {
            rings(picture, x, front, light, if slim { &[2, 3] } else { &[3, 4, 5] });
        }
        if let Some(sign) = self.sign {
            // What is lost lies there in shade, as all that stands on such a column.
            let tone = if self.state == State::Lost { Tone::Shade } else { Tone::Night };
            let ink = Paint { ink: Some(tone), ..Paint::default() };
            sign.draw(picture, x + 26 - (sign.width + 1) / 2, front - 17 - sign.height / 2, ink);
        }
    }

    /// The other tones for all that stands on it, and below the ice the side of another tile.
    fn fade(&self, picture: &mut Picture, x: i32, front: i32, floor: i32, look: Look, side: &str) {
        self.stands.draw(picture, x, front - self.stands.height + 2, Paint { look, ..Paint::default() });
        let (plain, below) = (tile("plain"), tile(side));
        for i in 0..WIDTH {
            let ice = |y: &i32| plain.tone(i, *y, Paint::default()) == Some(Tone::Snow);
            let low = (0..plain.height - 1).rev().find(ice).unwrap_or(0);
            if let Some(tone) = below.tone(i, below.height - 1, Paint::default()) {
                let y = front - plain.height + 3 + low;
                picture.fill(x + i, y, 1, floor - y, tone);
            }
        }
    }
}

fn tile(name: &str) -> &'static Sprite {
    Sheet::Tiles.sprite(name).expect("the file has this tile")
}

/// A line of sky around what stands on a column, so that it never melts into the planet behind it.
fn sky(picture: &mut Picture, sprite: &Sprite, x: i32, y: i32) {
    for row in 0..sprite.height {
        for column in 0..sprite.width {
            if sprite.tone(column, row, Paint::default()).is_none() {
                continue;
            }
            for (across, along) in [(column, row - 1), (column - 1, row), (column + 1, row)] {
                if across > 0 && across < sprite.width - 1 {
                    picture.set(x + across, y + along, Tone::Glacier);
                }
            }
        }
    }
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

/// A column among many, without anything on it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slim {
    pub width: i32,
    pub closed: bool,
    /// How far light has climbed in the front, from the lower edge.
    pub light: i32,
    pub side: u8,
}

impl Slim {
    /// `height` is that of the back of its top. Gives its place.
    pub fn draw(&self, picture: &mut Picture, x: i32, height: i32) -> Place {
        let (wide, floor) = (self.width, picture.height as i32);
        let y = floor - height;
        let front = y + 2 * ((wide - 1) / 6) + ((3 * wide + 5) / 10).max(3);
        let (top, right) = if self.closed { (Tone::Shade, Tone::Night) } else { (Tone::Snow, Tone::Shade) };
        for i in 0..wide {
            let aside = (2 * i + 1 - wide).abs() / 6;
            let low = front - aside;
            picture.fill(x + i, y + aside, 1, low - y - aside, top);
            let side = if 2 * i < wide { Tone::Night } else { right };
            picture.fill(x + i, low, 1, floor - low, side);
        }
        if self.closed {
            picture.fill(x + wide - 1, front, 1, floor - front, Tone::Shade);
        }
        let light = (front + 2).max(floor - self.light);
        picture.fill(x + wide / 2 - 1, light, 2, floor - light, Tone::side(self.side));
        [x, y, wide, height]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_has_room_on_a_phone_but_a_large_part_stays_as_it_is() {
        assert_eq!(finger([236, 66, 14, 18], 1.5), [228, 60, 30, 30]);
        assert_eq!(finger([0, 400, 52, 108], 1.5), [0, 400, 52, 108]);
        let picture = Picture::new(260, 563, Tone::Glacier);
        for place in [place(&picture, 208, down(true, 23)), front(&picture, 208, down(true, 23))] {
            assert_eq!(finger(place, 1.0), place);
        }
    }
}
