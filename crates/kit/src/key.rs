//! A key: how it looks, and nothing else. The next step is a star that stands on its word, all else is a hexagon, as the
//! tiles are. It knows its place, sign, word, price and state. What it does and where it stands is the business of
//! whoever draws it: `places` in the game.

use crate::column::Place;
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, motion, shape, text};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// The one that is asked for: a star beats, a hexagon is white.
    Next,
    #[default]
    Ready,
    /// Too dear, or off.
    Dear,
}

/// What a finger, a pointer or the keyboard does with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Touch {
    #[default]
    None,
    Over,
    Focus,
    Pressed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    /// The main key of a screen, on its word. It has no sign.
    Star,
    /// A hexagon with its sign, the word below it.
    #[default]
    Beside,
    /// A hexagon with its sign alone, in the row of a match.
    Thing,
    /// The same with this much ore below the sign.
    Holds(i32),
    /// A large hexagon with sign, word and this price in ore.
    Price(i32),
    /// The same in energy.
    Energy(i32),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Key<'a> {
    /// A sign in one tone, by its name in `signs.txt`, or a figure from 0 to 9. None: who draws the key puts something
    /// else into its hexagon.
    pub sign: &'a str,
    pub word: &'a str,
    /// So wide the word of a hexagon may be if nothing stands beside it, up to the edge of the screen. A wider one has
    /// two rows. 0: as wide as its place.
    pub room: i32,
    pub form: Form,
    pub state: State,
    pub touch: Touch,
    /// A star that beats in the colour of this side: the turn of a rival goes by faster.
    pub side: Option<u8>,
    /// A star grows with it, from 0 to 1.
    pub done: f64,
    /// The clock by which a star beats.
    pub ms: f64,
    /// Milliseconds since it was let go, for as long as [`motion::SWING`].
    pub freed: Option<f64>,
}

/// Capitals and figures.
const LETTERS: i32 = 9;
const LETTERS_BIG: i32 = 18;
/// What stands below the hexagon of [`Form::Beside`]: a gap, its word, the tails of the letters.
pub const BELOW: i32 = 14;
/// The [`Key::room`] of a hexagon that stands alone beside the star.
pub const ALONE: i32 = 80;
/// From the word of a hexagon to its second row, where it is too wide for one.
pub const SECOND: i32 = 12;
/// From this height of its place on a star is as on a phone, below it is smaller.
const TALL: i32 = 56;
/// From this radius on signs are big.
const LARGE: i32 = 22;

/// Between the word of a star and the key beside it, or the edge of the screen.
const FREE: i32 = 6;

/// How wide a word can be in a hexagon, under its sign and over its price.
pub const fn inside(radius: i32) -> i32 {
    2 * radius * 5 / 6
}

impl Key<'_> {
    /// The place decides the size: a hexagon is as high as it, a star stands at its lower edge.
    pub fn draw(&self, picture: &mut Picture, place: Place) {
        self.appear(picture, place, f64::INFINITY);
    }

    /// The same, `ms` after it came or its meaning changed: a hexagon flaps over, a star grows out of its word.
    pub fn appear(&self, picture: &mut Picture, place: Place, ms: f64) {
        if ms < 0.0 {
            return;
        }
        let [x, y, width, height] = place;
        let x = x + width / 2;
        match self.form {
            Form::Star => self.star(picture, place, (ms / motion::FLAP).min(1.0)),
            Form::Beside => {
                let high = height - BELOW;
                // 4 stay free to the edge of the screen: a key whose word is too long for that moves in.
                let edge = 2 * x.min(picture.width as i32 - x) - 8;
                let (first, second) = text::whole(self.word, width.max(self.room.min(edge)));
                let widest = text::width(first, false).max(second.map_or(0, |row| text::width(row, false)));
                let half = 4 + (widest + 1) / 2;
                let x = x.min(picture.width as i32 - half).max(half);
                let around = [x - high / 2, y, high, high];
                motion::flap(picture, around, ms, |picture| {
                    self.hexagon(picture, [x, y + high / 2], high / 2)
                });
                let ink = picture.ink()[usize::from(self.state == State::Dear)];
                for (row, word) in (0..).zip([Some(first), second].into_iter().flatten()) {
                    name(picture, word, [x, y + high + 3 + row * SECOND], false, ink);
                }
            }
            _ => {
                let around = [x - height / 2, y, height, height];
                let middle = [x, y + height / 2];
                motion::flap(picture, around, ms, |picture| self.hexagon(picture, middle, height / 2));
            }
        }
    }

    /// How far it is pressed: 1 under a finger, then it swings back.
    fn pressed(&self) -> f64 {
        match self.freed {
            _ if self.touch == Touch::Pressed => 1.0,
            Some(ms) => motion::swing(ms),
            None => 0.0,
        }
    }

    /// The word never moves, the star grows upwards.
    fn star(&self, picture: &mut Picture, [x, y, width, height]: Place, there: f64) {
        let (low, tall) = (y + height, height >= TALL);
        let big = tall && text::width(self.word, true) + 2 * FREE <= width;
        // A long word lying: the star goes aside with it, away from the edge.
        let most = picture.width as i32 - FREE - (text::width(self.word, big) + 1) / 2;
        let x = (x + width / 2).min(most);
        let slot = low - if tall { LETTERS_BIG } else { LETTERS };
        let word = if tall && !big { slot + 5 } else { slot };
        let ink = picture.ink()[0];
        name(picture, self.word, [x, word], big, ink);
        let next = self.state == State::Next;
        let radius = match self.side {
            _ if next => 17.0 + motion::beat(self.ms),
            Some(_) => 14.0 + motion::beat(self.ms),
            None => 14.0 + 3.0 * self.done,
        };
        let touched = if self.touch == Touch::None { 0.0 } else { 2.0 };
        let radius = radius * if tall { 1.0 } else { 0.8 } + touched + self.pressed();
        let y = slot - 4 - radius.round() as i32;
        if next {
            let behind = picture.ink()[1];
            shape::star(picture, [x, y], radius * 0.6 * there, true, behind);
        }
        let tone = self.side.map_or(Tone::Snow, Tone::side);
        shape::star(picture, [x, y], radius * there, false, tone);
    }

    fn hexagon(&self, picture: &mut Picture, [x, y]: [i32; 2], radius: i32) {
        let dark = picture.is_dark();
        let (face, ink) = match self.state {
            State::Next => (Tone::Snow, Tone::Night),
            State::Ready => (Tone::Shade, Tone::Snow),
            State::Dear => (Tone::Night, picture.quiet(Tone::Night)),
        };
        let border = match self.touch {
            Touch::None if !dark => Tone::Night,
            Touch::None if self.state == State::Dear => Tone::Shade,
            Touch::None => picture.quiet(picture.sky),
            _ if self.state == State::Next => Tone::Shade,
            _ => Tone::Snow,
        };
        let smaller = (f64::from(radius) * 0.1 * self.pressed()).round() as i32;
        shape::hexagon(picture, [x, y], radius - smaller, [face, border]);

        let price = match self.form {
            Form::Price(ore) => (ore.to_string(), "ore"),
            Form::Energy(energy) => (energy.to_string(), "energy"),
            Form::Holds(ore) => {
                self.sign(picture, [x, y - 6], false, ink);
                return text::centred(picture, &ore.to_string(), x, y + 2, false, ink);
            }
            _ => return self.sign(picture, [x, y], radius >= LARGE, ink),
        };
        // A long name takes a line more.
        let (first, second) = text::whole(self.word, inside(radius));
        let up = if second.is_some() { 8 } else { 0 };
        self.sign(picture, [x, y - 14 - up], false, ink);
        text::centred(picture, first, x, y - 4 - up, false, ink);
        text::centred(picture, second.unwrap_or_default(), x, y - 1, false, ink);
        self.price(picture, (&price.0, price.1), [x, y + 10 + up / 4], ink);
    }

    /// Before, next and speed are no sprites: their corners lie equally far from the middle.
    fn sign(&self, picture: &mut Picture, [x, y]: [i32; 2], big: bool, ink: Tone) {
        if self.sign.is_empty() {
            return;
        }
        if let "before" | "play" | "fast-1" = self.sign {
            return shape::triangle(picture, [x, y], if big { 11 } else { 7 }, self.sign != "before", ink);
        }
        if self.sign.parse::<u8>().is_ok() {
            let high = if big { LETTERS_BIG } else { LETTERS };
            return text::centred(picture, self.sign, x, y - high / 2, big, ink);
        }
        let sign = sprite(if big { Sheet::SignsBig } else { Sheet::Signs }, self.sign);
        sign.draw(
            picture,
            x - sign.width / 2,
            y - sign.height / 2,
            Paint { ink: Some(ink), ..Paint::default() },
        );
    }

    /// Its middle at `x`.
    fn price(&self, picture: &mut Picture, (number, sign): (&str, &str), [x, y]: [i32; 2], ink: Tone) {
        let paint = match sign {
            // Its own ink is the night of the edge.
            "energy" => Paint { ink: Some(ink), ..Paint::default() },
            _ if self.state == State::Dear => Paint { look: Look::Off, ..Paint::default() },
            _ => Paint::default(),
        };
        let (sign, wide) = (sprite(Sheet::Signs, sign), text::width(number, false) + 3);
        let left = x - (wide + sign.width) / 2;
        text::line(picture, number, left, y, false, ink);
        sign.draw(picture, left + wide, y - 2, paint);
    }
}

/// The word on the sky, with a line of the sky around it where it lies over something else. Dark letters turn white
/// over the dark parts of a planet.
fn name(picture: &mut Picture, word: &str, [x, y]: [i32; 2], big: bool, ink: Tone) {
    let wide = text::width(word, big);
    let under = (y..y + text::line_height(big))
        .flat_map(|row| (x - wide / 2..x + wide / 2).map(move |column| [column, row]))
        .filter_map(|[column, row]| picture.at(column, row));
    let lost = under.filter(|tone| [Tone::Night, Tone::Dusk].contains(tone)).count() as i32;
    let turns = !picture.is_dark() && 5 * lost > wide * text::line_height(big);
    let (ink, edge) = if turns { (Tone::Snow, Tone::Night) } else { (ink, picture.sky) };
    for (u, v) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        text::centred(picture, word, x + u, y + v, big, edge);
    }
    text::centred(picture, word, x, y, big, ink);
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("a key names a sign of the file")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In a word that moves nobody reads, and nobody hits a key that jumps.
    #[test]
    fn a_star_grows_upwards_and_its_word_stays() {
        let drawn = |key: Key| {
            let mut picture = Picture::new(140, 80, Tone::Glacier);
            Key { word: "End turn", form: Form::Star, ..key }.draw(&mut picture, [0, 10, 140, 62]);
            let word = picture.tones.split_off(140 * 53);
            let top = picture.tones.iter().position(|tone| *tone == Tone::Snow).unwrap() / 140;
            (word, top)
        };
        let (word, top) = drawn(Key::default());
        for key in [
            Key { done: 1.0, ..Key::default() },
            Key { state: State::Next, ..Key::default() },
            Key { touch: Touch::Pressed, ..Key::default() },
        ] {
            let (same, higher) = drawn(key);
            assert!(same == word && higher < top, "{key:?}");
        }
    }
}
