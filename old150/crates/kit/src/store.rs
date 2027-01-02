//! What there is, and what the next turn brings.

use crate::Picture;
use crate::column::{Piece, Place, Row, signed};
use crate::sprite::{Paint, Sprite};

#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub sign: &'static Sprite,
    /// Stands there instead when the next turn ends below nothing.
    pub broken: Option<&'static Sprite>,
    pub now: i32,
    pub next: i32,
}

/// On the sky from `x` to the right, `y` is the top of small signs. Gives its place.
pub fn store(picture: &mut Picture, x: i32, y: i32, big: bool, stocks: &[Stock]) -> Place {
    let [ink, quiet] = picture.ink();
    let (height, y) = if big { (24, y - 3) } else { (12, y - 1) };
    let mut right = x;
    for (i, stock) in stocks.iter().enumerate() {
        let broken = stock.broken.filter(|_| stock.now + stock.next < 0);
        let mut pieces = vec![Piece::sign(broken.unwrap_or(stock.sign)), Piece::text(stock.now.to_string())];
        if stock.next != 0 {
            pieces.push(Piece::text(signed(stock.next)).after(2).tone(quiet));
        }
        let row = Row { pieces: &pieces, big: false, tone: ink, paint: Paint::default() };
        right += if i == 0 { 0 } else { 10 };
        row.draw(picture, right, y, height);
        right += row.width();
    }
    [x, y, right - x, height]
}
