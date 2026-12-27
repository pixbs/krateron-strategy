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
    let (height, y, gap, apart) = if big { (24, y - 3, 5, 14) } else { (12, y - 1, 4, 12) };
    let mut right = x;
    for (i, stock) in stocks.iter().enumerate() {
        let broken = stock.broken.filter(|_| stock.now + stock.next < 0);
        let pieces = [
            Piece::sign(broken.unwrap_or(stock.sign)),
            Piece::text(stock.now.to_string()),
            Piece::text(signed(stock.next)).after(gap).tone(Tone::Snow),
        ];
        let row = Row { pieces: &pieces, big, tone: Tone::Night, paint: Paint::default() };
        right += if i == 0 { 0 } else { apart };
        row.draw(picture, right, y, height);
        right += row.width();
    }
    [x, y, right - x, height]
}
