//! What there is, and what the next turn brings.

use crate::column::{Piece, Place, Row, signed};
use crate::sprite::{Paint, Sprite};
use crate::{Picture, Tone};

#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub sign: &'static Sprite,
    /// Stands there instead when the next turn ends below nothing.
    pub broken: Option<&'static Sprite>,
    pub now: i32,
    pub next: i32,
}

/// From `x` to the right, `y` is the top of small signs. Gives its place.
pub fn store(picture: &mut Picture, x: i32, y: i32, big: bool, stocks: &[Stock]) -> Place {
    toned(picture, [x, y], big, [Tone::Night, Tone::Shade], stocks)
}

/// The same on the night of a rival's turn.
pub fn at_night(picture: &mut Picture, x: i32, y: i32, big: bool, stocks: &[Stock]) -> Place {
    toned(picture, [x, y], big, [Tone::Snow, Tone::Glacier], stocks)
}

/// `tones`: of what there is, and of what the next turn brings.
fn toned(picture: &mut Picture, [x, y]: [i32; 2], big: bool, tones: [Tone; 2], stocks: &[Stock]) -> Place {
    let (height, y) = if big { (24, y - 3) } else { (12, y - 1) };
    let mut right = x;
    for (i, stock) in stocks.iter().enumerate() {
        let broken = stock.broken.filter(|_| stock.now + stock.next < 0);
        let mut pieces = vec![Piece::sign(broken.unwrap_or(stock.sign)), Piece::text(stock.now.to_string())];
        if stock.next != 0 {
            pieces.push(Piece::text(signed(stock.next)).after(2).tone(tones[1]));
        }
        let row = Row { pieces: &pieces, big: false, tone: tones[0], paint: Paint::default() };
        right += if i == 0 { 0 } else { 10 };
        row.draw(picture, right, y, height);
        right += row.width();
    }
    [x, y, right - x, height]
}
