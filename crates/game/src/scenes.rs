//! Every screen in every state has a name, so it can be looked at without playing up to it:
//! `cargo x look <name>`, and `?scene=<name>` on every preview. Each module lists its own; the
//! names are those of the pictures in `docs/interface`.

use kit::{Picture, Tone};

use crate::place::{Place, Still};
use crate::{levels, play, title};

/// A name, and what stands there.
pub(crate) type Scene = (&'static str, fn() -> Box<dyn Place>);

const PARTS: &[Scene] = &[("palette", || Box::new(Still(palette)))];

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
