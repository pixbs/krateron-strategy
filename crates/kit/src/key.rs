//! A key: how it looks, and nothing else. It knows its place, sign, word, price and state. What it does and where it
//! stands is the business of whoever draws it: `places` in the game.

use crate::column::Place;
use crate::plate::cut;
use crate::sprite::{Look, Paint, Sheet, Sprite};
use crate::{Picture, Tone, text};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// The next step.
    Next,
    #[default]
    Ready,
    /// Too dear.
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

/// Where the sign stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Beside,
    /// Above the word: units, bases and things.
    Above,
    /// Beside the word and this price in ore.
    Price(i32),
    /// The same in energy.
    Energy(i32),
    /// The sign above this much ore, which stands for the word.
    Holds(i32),
    /// Beside the word and the ore one gets.
    Gift(i32),
    /// As [`Form::Price`], but with no other price above or below: the group stands in the middle.
    Single(i32),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Key<'a> {
    /// A sign in one tone, by its name in `signs.txt`, or a figure from 0 to 9, which is big where it
    /// stands alone.
    pub sign: &'a str,
    pub word: &'a str,
    pub form: Form,
    pub state: State,
    pub touch: Touch,
}

/// From this height on the signs above a word and beside a price are big.
const TALL: i32 = 48;
/// Capitals and figures.
const LETTERS: i32 = 9;
/// Pixels a pressed key is lower, and the edge that is below one that is not.
const LOW: i32 = 2;

/// What fits on a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fit {
    /// So far from the sign to its word.
    Beside(i32),
    Above,
    /// The sign and the price above the word.
    Stacked,
    /// The sign without its word.
    Alone,
}

impl Key<'_> {
    /// All of it lies in its place but a line of night around it.
    pub fn draw(&self, picture: &mut Picture, [x, y, width, height]: Place) {
        let pressed = self.touch == Touch::Pressed;
        let (face, ink, quiet, loud) = match self.state {
            State::Dear => (Tone::Night, Tone::Glacier, Some(Tone::Shade), Tone::Glacier),
            State::Ready if !pressed => (Tone::Shade, Tone::Snow, None, Tone::Glacier),
            _ => (Tone::Snow, Tone::Night, None, Tone::Shade),
        };
        let high = height - LOW;
        // The planet is seen again where a pressed key stood.
        let down = if pressed { LOW } else { 0 };
        let y = y + down;
        cut(picture, [x - 1, y - 1, width + 2, height + 2 - down], Tone::Night, 3);
        if !pressed {
            let below = if self.state == State::Next { Tone::Glacier } else { Tone::Night };
            cut(picture, [x, y + LOW, width, high], below, 2);
        }
        let edge = if self.touch == Touch::Over { Some(loud) } else { quiet };
        cut(picture, [x, y, width, high], edge.unwrap_or(face), 2);
        cut(picture, [x + 1, y + 1, width - 2, high - 2], face, if edge.is_some() { 2 } else { 1 });
        if self.touch == Touch::Focus {
            cut(picture, [x + 2, y + 2, width - 4, high - 4], ink, 1);
            cut(picture, [x + 3, y + 3, width - 6, high - 6], face, 1);
        }
        self.write(picture, [x, y, width, high], height >= TALL, ink);
    }

    fn fit(&self, width: i32, tall: bool) -> Fit {
        let word = text::width(self.word, false);
        let side = if tall && self.form != Form::Beside { 20 } else { 10 };
        // The sign has to be nearer to its word than both are to an edge.
        let gaps: &[i32] = if self.form == Form::Beside { &[5] } else { &[5, 3] };
        let beside = gaps.iter().copied().find(|gap| side + gap + word + 2 * (gap + 1) <= width);
        match (self.form, beside) {
            (Form::Above | Form::Holds(_), _) | (_, None) if self.word.is_empty() || word + 4 > width => {
                Fit::Alone
            }
            (Form::Above | Form::Holds(_), _) | (Form::Beside, None) => Fit::Above,
            (_, Some(gap)) => Fit::Beside(gap),
            (_, None) => Fit::Stacked,
        }
    }

    fn write(&self, picture: &mut Picture, [x, y, width, height]: Place, tall: bool, ink: Tone) {
        let fit = self.fit(width, tall);
        let big = tall && self.form != Form::Beside && fit != Fit::Stacked;
        let is_figure = self.sign.parse::<u8>().is_ok();
        let big = big || is_figure && fit == Fit::Alone;
        let side = if big { 20 } else { 10 };
        let sheet = match (is_figure, big) {
            (true, true) => Sheet::LettersBig,
            (true, false) => Sheet::Letters,
            (false, true) => Sheet::SignsBig,
            (false, false) => Sheet::Signs,
        };
        let sign = sprite(sheet, self.sign);
        // A letter has room above and below it.
        let under = if is_figure { side / 10 + 1 } else { 0 };
        let paint = Paint { ink: Some(ink), ..Paint::default() };
        let (middle, word) = (x + width / 2, text::width(self.word, false));
        let price = match self.form {
            Form::Price(price) | Form::Single(price) | Form::Holds(price) => Some((price.to_string(), "ore")),
            Form::Gift(ore) => Some((format!("+{ore}"), "ore")),
            Form::Energy(price) => Some((price.to_string(), "energy")),
            _ => None,
        };
        let price = price.as_ref().map(|(number, sign)| (number.as_str(), *sign));
        match fit {
            Fit::Beside(gap) => {
                let room = if price.is_some() { side } else { sign.width };
                let mut left = x + (width - room - gap - word) / 2;
                if let Some(price) = price {
                    if !matches!(self.form, Form::Single(_) | Form::Gift(_)) {
                        // Prices one below the other begin at the same place.
                        left = left.min(x + 9);
                    }
                    let right = left + room + gap;
                    text::line(picture, self.word, right, y + height / 2 - 12, false, ink);
                    self.price(picture, price, right, y + height / 2 + 4, ink);
                } else {
                    text::line(picture, self.word, left + room + gap, y + (height - LETTERS) / 2, false, ink);
                }
                sign.draw(picture, left + (room - sign.width) / 2, y + (height - sign.height) / 2, paint);
            }
            Fit::Above | Fit::Stacked => {
                let gap = if big { 5 } else { 4 };
                let top = y + (height - side - gap - LETTERS) / 2;
                let mut left = middle - sign.width / 2;
                if let (Some(price), Fit::Stacked) = (price, fit) {
                    left = middle - (sign.width + 5 + price_width(price)) / 2;
                    self.price(picture, price, left + sign.width + 5, top + 1, ink);
                }
                sign.draw(picture, left, top + side - sign.height + under, paint);
                match (price, fit) {
                    (Some(price), Fit::Above) => {
                        self.price(picture, price, middle - price_width(price) / 2, top + side + gap, ink);
                    }
                    _ => text::centred(picture, self.word, middle, top + side + gap, false, ink),
                }
            }
            Fit::Alone => {
                sign.draw(picture, middle - sign.width / 2, y + (height - sign.height) / 2, paint);
            }
        }
    }

    fn price(&self, picture: &mut Picture, (number, sign): (&str, &str), x: i32, y: i32, ink: Tone) {
        text::line(picture, number, x, y, false, ink);
        let paint = match sign {
            // Its own ink is the night of the edge.
            "energy" => Paint { ink: Some(ink), ..Paint::default() },
            _ if self.state == State::Dear => Paint { look: Look::Off, ..Paint::default() },
            _ => Paint::default(),
        };
        let sign = sprite(Sheet::Signs, sign);
        sign.draw(picture, x + text::width(number, false) + 3, y - 2, paint);
    }
}

fn price_width((number, sign): (&str, &str)) -> i32 {
    text::width(number, false) + 3 + sprite(Sheet::Signs, sign).width
}

fn sprite(sheet: Sheet, name: &str) -> &'static Sprite {
    sheet.sprite(name).expect("a key names a sign of the file")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The widths are those of `places` in the game on a phone 260 pixels wide, and lying.
    #[test]
    fn the_longest_words_fit_with_their_sign() {
        let fit = |word, form, width, tall| Key { word, form, ..Key::default() }.fit(width, tall);
        assert_eq!(fit("Galaxies", Form::Beside, 80, false), Fit::Beside(5));
        assert_eq!(fit("Again", Form::Beside, 60, false), Fit::Beside(5));
        assert_eq!(fit("End turn", Form::Beside, 70, false), Fit::Above);
        assert_eq!(fit("Easier", Form::Gift(5), 60, false), Fit::Beside(3));
        assert_eq!(fit("Base", Form::Holds(15), 33, false), Fit::Above);
        assert_eq!(fit("Undo", Form::Beside, 34, false), Fit::Above);
        assert_eq!(fit("Rank 2", Form::Above, 44, true), Fit::Above);
        assert_eq!(fit("Rank 2", Form::Above, 33, true), Fit::Alone);
        assert_eq!(fit("High tower", Form::Price(3), 119, true), Fit::Beside(5));
        assert_eq!(fit("Panels", Form::Price(2), 77, true), Fit::Beside(5));
        assert_eq!(fit("Rank up", Form::Price(2), 52, false), Fit::Stacked);
    }
}
