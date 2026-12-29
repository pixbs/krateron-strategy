use kit::{Picture, Tone};

use crate::lines::Canvas;
use crate::look::{self, Look, Plane};
use crate::shadow::ShadowMap;
use crate::sight::Sight;
use crate::solid::Solids;
use crate::steps::{self, Field, Sky};
use crate::{Scene, Style};

/// What is new in a scene since the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fresh {
    All,
    /// Figures of squads moved, and `time` and `glow`. The ground and its shadows stay.
    Figures,
    /// Nothing but `time` and `glow`. Light runs and plates sink, but what is solid and its shadows stay, and they are half
    /// of the work.
    Glow,
}

/// Keeps its buffers from picture to picture.
#[derive(Default)]
pub struct Painter {
    solids: Solids,
    sun: ShadowMap,
    faces: [Vec<Look>; 3],
    planes: Vec<Plane>,
    looks: Field<Look>,
    tones: Field<u8>,
    inked: Field<u8>,
    colours: Field<u8>,
    sky: Sky,
    /// The pixels of what stands upright and the tile of each, the nearest last.
    stood: Vec<(usize, u16)>,
}

impl Painter {
    pub fn draw(&mut self, scene: &Scene) -> Picture {
        self.draw_timed(scene, Fresh::All, |_| ())
    }

    /// The last scene again, a little later.
    pub fn draw_again(&mut self, scene: &Scene, fresh: Fresh) -> Picture {
        self.draw_timed(scene, fresh, |_| ())
    }

    /// The same; calls `done` with the name of each step after it.
    pub fn draw_timed(&mut self, scene: &Scene, fresh: Fresh, mut done: impl FnMut(&'static str)) -> Picture {
        let sight = Sight::new(scene);
        if fresh != Fresh::Glow {
            let again = fresh == Fresh::Figures;
            self.solids.draw(&sight, again);
            done("solids");
            self.sun.draw(&sight, again);
            done("shadow");
        }
        look::paint(&sight, &self.sun, &self.solids, &mut self.faces, &mut self.planes, &mut self.looks);
        done("look");
        steps::tones(&sight, &self.looks, &mut self.tones);
        done("tones");
        steps::ink(&sight, &self.looks, &self.tones, &mut self.inked);
        done("ink");
        steps::finish(&sight, &self.looks, &self.inked, &mut self.sky, &mut self.colours);
        done("finish");

        self.stood.clear();
        let mut canvas = Canvas {
            near: &self.solids.near,
            looks: &self.looks,
            inked: &self.inked,
            out: &mut self.colours,
            stood: &mut self.stood,
        };
        if !scene.camera.near || scene.detail.changing() {
            canvas.net(&sight);
        }
        for mesh in scene.layers {
            canvas.lines(&sight, &mesh.lines);
        }
        for mesh in scene.layers {
            canvas.panes(&sight, &mesh.panes);
        }
        for mesh in scene.layers {
            canvas.heads(&sight, &mesh.heads);
        }
        done("lines");
        self.colours.picture(&scene.planet.home.style())
    }

    /// The tile whose ground or building the last picture shows at a pixel, counted from the upper left; none for the sky.
    pub fn pick(&self, x: i32, y: i32) -> Option<u16> {
        let y = self.looks.height - 1 - y;
        let look = self.looks.holds(x, y).then(|| self.looks.cells[self.looks.at(x, y)])?;
        (look.is != 0).then_some(look.tile() as u16)
    }

    /// The tile of the unit whose body the last picture shows at a pixel.
    pub fn body(&self, x: i32, y: i32) -> Option<u16> {
        let y = self.looks.height - 1 - y;
        let at = self.looks.holds(x, y).then(|| self.looks.at(x, y))?;
        let look = self.looks.cells[at];
        if look.is_figure() {
            return Some(look.tile() as u16);
        }
        self.stood.iter().rev().find(|(stood, _)| *stood == at).map(|(_, tile)| *tile)
    }
}

impl Field<u8> {
    fn picture(&self, style: &Style) -> Picture {
        let (width, height) = (self.width as usize, self.height as usize);
        let sky = steps::tone(style.sky as u8);
        let mut picture = Picture { palette: style.palette, sky, ..Picture::new(width, height, Tone::Night) };
        for (y, row) in picture.tones.chunks_exact_mut(width).enumerate() {
            let from = self.at(0, self.height - 1 - y as i32);
            for (tone, colour) in row.iter_mut().zip(&self.cells[from..from + width]) {
                *tone = steps::tone(*colour);
            }
        }
        picture
    }
}
