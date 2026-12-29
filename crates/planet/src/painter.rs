use std::collections::HashSet;

use kit::{Picture, Tone};

use crate::Scene;
use crate::lines::Canvas;
use crate::look::{self, Look, Plane};
use crate::shadow::ShadowMap;
use crate::sight::Sight;
use crate::solid::Solids;
use crate::steps::{self, Field};

/// What is new in a scene since the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fresh {
    All,
    /// Figures of squads moved or what turns on a tower, and `time` and `glow`. The ground and its shadows stay.
    Figures,
    /// Nothing but `time` and `glow`. Light runs and plates sink, but what is solid and its shadows stay, and they are half
    /// of the work.
    Glow,
}

/// Units: what is no higher counts as ground.
const GROUND: f32 = 0.6;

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
        steps::finish(&sight, &self.looks, &self.inked, &mut self.colours);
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
        self.colours.picture()
    }

    /// The pixel of the picture, counted from the upper left, among those of the steps.
    fn place(&self, x: i32, y: i32) -> Option<usize> {
        let y = self.looks.height - 1 - y;
        self.looks.holds(x, y).then(|| self.looks.at(x, y))
    }

    /// Every tile that is not lit goes one step darker as a whole, with all that stands on it. The colours of the sides
    /// stay, so that each squad is still seen.
    pub fn darken(&self, picture: &mut Picture, lit: &[bool]) {
        for (y, row) in picture.tones.chunks_exact_mut(picture.width).enumerate() {
            let from = self.looks.at(0, self.looks.height - 1 - y as i32);
            for (tone, look) in row.iter_mut().zip(&self.looks.cells[from..]) {
                if look.is != 0 && !lit[look.tile()] {
                    *tone = match *tone {
                        Tone::Snow | Tone::Frost => Tone::Steel,
                        Tone::Pale | Tone::Glacier | Tone::Steel => Tone::Shade,
                        Tone::Shade => Tone::Dusk,
                        Tone::Dusk => Tone::Night,
                        other => other,
                    };
                }
            }
        }
    }

    /// Another sky, as large as the picture, where the last one showed nothing else.
    pub fn behind(&self, picture: &mut Picture, sky: &Picture) {
        let rows = picture.tones.chunks_exact_mut(picture.width).zip(sky.tones.chunks_exact(sky.width));
        for (y, (row, sky)) in rows.enumerate() {
            let from = self.looks.at(0, self.looks.height - 1 - y as i32);
            for ((tone, sky), look) in row.iter_mut().zip(sky).zip(&self.looks.cells[from..]) {
                if look.is == 0 && *tone == Tone::Glacier {
                    *tone = *sky;
                }
            }
        }
    }

    /// The ground of a tile takes a tone where `on` says so, from 0 at its border to 1 in its middle. `corners` and
    /// `mid` are places in the picture.
    pub fn colour(
        &self,
        picture: &mut Picture,
        tile: usize,
        (corners, mid): (&[[f32; 2]], [f32; 2]),
        tone: Tone,
        on: impl Fn(f32) -> bool,
    ) {
        let stood: HashSet<usize> = self.stood.iter().map(|(at, _)| *at).collect();
        // What lies beside a figure stays, or a red head would be lost on a red line.
        let figure = |x: i32, y: i32| {
            self.place(x, y).is_some_and(|at| self.looks.cells[at].is_figure() || stood.contains(&at))
        };
        let beside = |x: i32, y: i32| (-1..=1).any(|a| (-1..=1).any(|b| figure(x + a, y + b)));
        let sides = || corners.iter().zip(corners.iter().cycle().skip(1));
        let over = |a: &[f32; 2], b: &[f32; 2], p: [f32; 2]| {
            (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
        };
        let span = |k: usize, most: usize| {
            let (low, high) =
                corners.iter().fold((f32::MAX, f32::MIN), |(low, high), c| (low.min(c[k]), high.max(c[k])));
            (low.max(0.) as i32)..(high.ceil().max(0.) as i32).min(most as i32)
        };
        for (x, y) in span(1, picture.height).flat_map(|y| span(0, picture.width).map(move |x| (x, y))) {
            let Some(look) = self.place(x, y).map(|at| self.looks.cells[at]) else { continue };
            let i = y as usize * picture.width + x as usize;
            let ground = look.is != 0 && look.tile() == tile && look.high().abs() < GROUND;
            if !ground || picture.tones[i] == Tone::Night {
                continue;
            }
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let deep = sides().map(|(a, b)| over(a, b, p) / over(a, b, mid)).fold(f32::MAX, f32::min);
            if on(deep) && !beside(x, y) {
                picture.tones[i] = tone;
            }
        }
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
    fn picture(&self) -> Picture {
        let (width, height) = (self.width as usize, self.height as usize);
        let mut picture = Picture::new(width, height, Tone::Night);
        for (y, row) in picture.tones.chunks_exact_mut(width).enumerate() {
            let from = self.at(0, self.height - 1 - y as i32);
            for (tone, colour) in row.iter_mut().zip(&self.cells[from..from + width]) {
                *tone = steps::tone(*colour);
            }
        }
        picture
    }
}
