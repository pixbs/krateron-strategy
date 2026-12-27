//! Every screen in every state has a name, so it can be looked at without playing up to it:
//! `cargo x look <name>`, and `?scene=<name>` on every preview. Each module lists its own; the
//! names are those of the pictures in `docs/interface`.

use kit::sprite::{Look, Paint, Sheet};
use kit::{Picture, Tone, text};

use crate::place::{Place, Still};
use crate::{levels, play, title};

/// A name, and what stands there.
pub(crate) type Scene = (&'static str, fn() -> Box<dyn Place>);

const PARTS: &[Scene] = &[("palette", || Box::new(Still(palette))), ("letters", || Box::new(Still(letters)))];

fn all() -> impl Iterator<Item = &'static Scene> {
    let modules = [
        PARTS,
        title::SCENES,
        levels::SCENES,
        play::hud::SCENES,
        play::hand::SCENES,
        play::motion::SCENES,
        play::rival::SCENES,
        play::lost::SCENES,
        play::pause::SCENES,
        play::ending::SCENES,
        play::teach::SCENES,
    ];
    modules.into_iter().flatten()
}

/// The names of all scenes.
pub fn scenes() -> Vec<&'static str> {
    all().map(|(name, _)| *name).collect()
}

pub(crate) fn open(name: &str) -> Option<Box<dyn Place>> {
    all().find(|(known, _)| *known == name).map(|(_, open)| open())
}

fn palette(picture: &mut Picture) {
    let (width, height) = (picture.width as i32 / 8, picture.height as i32 / 4);
    for (i, tone) in Tone::ALL.into_iter().enumerate() {
        picture.fill(i as i32 * width, height, width - 1, height, tone);
    }
}

fn letters(picture: &mut Picture) {
    let middle = picture.width as i32 / 2;
    text::centred(picture, "Huasca", middle, 8, true, Tone::Night);
    let mut y = 34;
    let (first, second) = text::broken("Hold 60% of the land. Three turns.", 150, false);
    for line in [Some(first), second].into_iter().flatten() {
        text::centred(picture, line, middle, y, false, Tone::Night);
        y += text::line_height(false);
    }
    for (sheet, gap) in [(Sheet::Letters, 1), (Sheet::LettersBig, 2), (Sheet::Signs, 4), (Sheet::SignsBig, 6)]
    {
        y = rows(picture, sheet, gap, y) + 8;
    }
    looks(picture, y);
}

/// All sprites of a sheet side by side, in as many rows as the picture asks for. Gives the next free row.
fn rows(picture: &mut Picture, sheet: Sheet, gap: i32, mut y: i32) -> i32 {
    let tallest = sheet.sprites().iter().map(|sprite| sprite.height).max().unwrap_or(0);
    let mut x = 4;
    for sprite in sheet.sprites() {
        if x + sprite.width > picture.width as i32 - 4 {
            (x, y) = (4, y + tallest + 2);
        }
        sprite.draw(picture, x, y, Paint::default());
        x += sprite.width + gap;
    }
    y + tallest
}

/// Two signs in every look, each on the ground it is made for, then in the colours of the four sides.
fn looks(picture: &mut Picture, y: i32) {
    let mut x = 4;
    let mut put = |name, ground, paint| {
        let Some(sign) = Sheet::Signs.sprite(name) else { return };
        picture.fill(x, y, sign.width + 4, 16, ground);
        sign.draw(picture, x + 2, y + (16 - sign.height) / 2, paint);
        x += sign.width + if name == "ore" { 5 } else { 10 };
    };
    for (look, ground) in [
        (Look::Plain, Tone::Snow),
        (Look::Dark, Tone::Night),
        (Look::Out, Tone::Snow),
        (Look::Off, Tone::Glacier),
        (Look::OffOnNight, Tone::Night),
    ] {
        for name in ["ore", "rank-2"] {
            put(name, ground, Paint { look, ..Paint::default() });
        }
    }
    for side in 0..4 {
        put("lamp", Tone::Snow, Paint { side, ..Paint::default() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_draws_on_every_screen() {
        for name in scenes() {
            for (width, height, density) in
                [(1170, 2532, 3.0), (1640, 2360, 2.0), (1440, 900, 1.0), (640, 360, 1.0)]
            {
                let mut game = crate::Game::scene(name).unwrap();
                game.input(crate::Input::Screen(crate::Screen { width, height, density, covered: [0.0; 4] }));
                assert!(game.frame(0.0).fresh, "{name} at {width} x {height}");
            }
        }
    }
}
