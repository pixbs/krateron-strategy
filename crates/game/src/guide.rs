//! The guide: a page for each thing that was met, to look up at any time.

use kit::column::{self, Column};
use kit::sprite::Sheet;
use kit::{Picture, Tone, text};

use crate::place::{Frame, Go, Place, Shared};
use crate::play::hud::Zones;
use crate::scenes::Scene;
use crate::{Control, Input, Key, Sound};

/// Only its head so far, and the column back.
#[derive(Default)]
pub(crate) struct Guide {
    /// The finger that is down on the column.
    held: Option<u32>,
    go: Option<Go>,
}

/// How high the column back stands: a little lower than the one that leads on.
fn high(zones: &Zones) -> i32 {
    column::up(zones.big, zones.bottom) - 5
}

fn back(zones: &Zones) -> column::Place {
    column::place(&Picture::new(0, zones.height as usize, Tone::Glacier), 0, high(zones))
}

impl Guide {
    fn back(&mut self, shared: &mut Shared) {
        shared.output.sounds.push(Sound::Tap);
        self.go = Some(Go::Back);
    }
}

impl Place for Guide {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let on = |x, y| {
            let ([left, top, width, height], (x, y)) = (back(&zones), zones.pixel(x, y));
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        match input {
            Input::Press { id, x, y } if self.held.is_none() && on(x, y) => self.held = Some(id),
            Input::Release { id, x, y } => {
                if self.held.take_if(|finger| *finger == id).is_some() && on(x, y) {
                    self.back(shared);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|finger| *finger == id);
            }
            Input::Key(Key::Back | Key::Accept) => self.back(shared),
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, _seconds: f64, picture: &mut Picture) -> Frame {
        if shared.stale {
            let zones = Zones::new(&shared.screen);
            // Lying, one column stands to the left of the page and two to the right.
            let (middle, y) =
                if zones.upright { (zones.width / 2, zones.top + 4) } else { ((zones.width - 52) / 2, 4) };
            picture.tones.fill(Tone::Glacier);
            text::centred(picture, "Guide", middle, y, true, Tone::Night);
            let plain = Sheet::Tiles.sprite("plain").expect("the file has a plain tile");
            let pressed = if self.held.is_some() { column::PRESSED } else { 0 };
            Column { sign: Sheet::SignsBig.sprite("back"), ..Column::new(plain, zones.big) }.draw(
                picture,
                0,
                high(&zones) + pressed,
            );
        }
        Frame { fresh: shared.stale, next: None, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        vec![Control { name: "Back".into(), place: back(&Zones::new(&shared.screen)), on: true }]
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, _shared: &Shared) -> Vec<String> {
        vec!["Guide".into()]
    }
}

pub(crate) const SCENES: &[Scene] = &[("guide", || Box::new(Guide::default()))];
