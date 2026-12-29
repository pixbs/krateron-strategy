//! What the painter is given: a planet of tiles, meshes made of faces, lines and windows, and the moment.
//! Units are those of the tile kit: a tile is 11.28 from its middle to a corner.

use std::sync::OnceLock;

use crate::{Camera, Detail, Home, Vec3};

/// What a builder paints with: the four tones of basalt, the colour of the side that owns the tile, or the four tones of
/// the five races. The number of a tone is its place in the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Colour {
    Night,
    Shade,
    Glacier,
    Snow,
    Owner,
    Dusk = 8,
    Steel,
    Pale,
    Frost,
}

impl Colour {
    pub const ALL: [Colour; 9] = [
        Colour::Night,
        Colour::Shade,
        Colour::Glacier,
        Colour::Snow,
        Colour::Owner,
        Colour::Dusk,
        Colour::Steel,
        Colour::Pale,
        Colour::Frost,
    ];
}

/// Parts of a building that change with the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Plain,
    /// Before anything black its line turns blue.
    Mast,
    /// Keeps its size in pixels when the planet is far away.
    Box,
    /// The owner's light on a roof that has become too small for a rim; only then it is there.
    Seal,
    /// A figure of a squad: it moves by whole pixels and is lit as one. `mid` of its faces is the place of its feet.
    Figure,
    /// Of a wave that runs over the sea: like a figure it is drawn after all that stands still.
    Wave,
    /// Of hot lava: the hottest runs along it, by the numbers of its faces.
    Flow,
}

/// How a face is painted. Where there are two colours, the first is for the light and the second for the shade.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// A wall that looks left, a wall that looks right.
    pub walls: [Colour; 2],
    pub top: [Colour; 2],
    /// The line between two tops of one height with different numbers.
    pub joint: [Colour; 2],
    /// The line around each top, if `framed`.
    pub rim: [Colour; 2],
    pub framed: bool,
    /// Open ground: a cast shadow keeps its shape on it. Any other top is wholly in light or wholly in shade.
    pub soft: bool,
    /// Takes no part in joints and rims: all that leans, hangs or grows.
    pub loose: bool,
    /// The same colour in light and in shade.
    pub shines: bool,
    /// Now and then a top sinks and takes the colour of a left wall.
    pub sways: bool,
    /// Set upright and on whole pixels; the number of the face tells where it stands in its bundle and what is behind it.
    pub needle: bool,
    /// Its top where nothing covers it. None if the snow in its tones is paint.
    pub bare: Option<Colour>,
    /// Throws no shadow, as needles do.
    pub ghost: bool,
    pub part: Part,
}

/// What lies on open ground and on the tops of buildings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blanket {
    Snow,
    /// In the light and in the shade.
    Tones([Colour; 2]),
    /// The ground and basalt are bare, a house of the five races has the tone of its race.
    Nothing,
}

impl Material {
    pub fn under(self, blanket: Blanket) -> Self {
        let Some(bare) = self.bare else { return self };
        // between two bare tops a line of their tone would be lost
        let (tones, lines) = match blanket {
            Blanket::Snow => return self,
            Blanket::Tones(tones) => (tones, tones),
            // a cast shadow still has to show on the ground
            Blanket::Nothing => ([bare, if self.soft { Colour::Night } else { bare }], [Colour::Night; 2]),
        };
        let pair = |now: [Colour; 2], new| if now[0] == Colour::Snow { new } else { now };
        let walls = self.walls.map(|wall| if wall == Colour::Snow { tones[0] } else { wall });
        let (joint, rim) = (pair(self.joint, lines), pair(self.rim, lines));
        Self { walls, top: pair(self.top, tones), joint, rim, ..self }
    }

    /// Whether the snow that may lie on its top is gone.
    pub fn uncovered(&self) -> bool {
        !self.framed && self.bare == Some(self.top[0])
    }
}

/// In which of the two drawings something is there: the near one or the one from far away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Only {
    #[default]
    Both,
    Near,
    Far,
}

impl Only {
    pub(crate) fn hides(self, near: bool) -> bool {
        self == if near { Only::Far } else { Only::Near }
    }
}

/// Where a top shows the joints around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Joints {
    #[default]
    None,
    All,
    /// Only towards another top that shows them, so that they end open in the snow.
    Inner,
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub at: Vec3,
    /// Above the ground of its tile; the sea lies at -3.
    pub height: f32,
}

/// One flat convex face; its points run counter-clockwise from outside.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// The light at this point counts for the whole face.
    pub mid: Vec3,
    pub normal: Vec3,
    /// Place in [`Planet::materials`].
    pub material: u8,
    pub tile: u16,
    /// Tops of one height with different numbers get a joint between them.
    pub number: u16,
    pub joints: Joints,
    /// Its joints show only before the middle of the tile.
    pub paving: bool,
    pub only: Only,
    /// It belongs to a body without a hole, so it is never seen from behind; four corners lie in one plane.
    pub shut: bool,
    /// What it turns with on a tower, 0 if it stands. Together with the figures it may be drawn again without the rest, in
    /// the last layer only.
    pub group: u8,
    /// Its first point in [`Mesh::points`], and how many follow.
    pub first: u32,
    pub count: u8,
}

/// A line exactly one pixel wide, seen where nothing hides it.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub ends: [Vec3; 2],
    pub colour: Colour,
    /// A side, 1 to 4, whose colour it has instead: a border on land that is not its own.
    pub side: u8,
    /// A second line one pixel underneath.
    pub below: Option<Colour>,
    pub only: Only,
    pub tile: u16,
    /// So far something may stand before it.
    pub hide: f32,
    /// So many pixels a unit must have, or the line is left out.
    pub least: f32,
    /// The way its wall looks: from behind it is left out.
    pub wall: Option<Vec3>,
    /// Night where that wall looks right and shade where it looks left, against the tone of the wall.
    pub turns: bool,
    /// What each of its ends turns with, as for a face.
    pub groups: [u8; 2],
    /// Where it starts and ends on a longer way, for the glow that runs along it.
    pub along: [f32; 2],
    pub glows: bool,
    pub mast: bool,
    pub field: bool,
    /// Moves with its tile by whole pixels.
    pub whole: bool,
    /// A part of the net of wires, whose joints are all drawn.
    pub net: bool,
}

/// One pixel on a wall, only near: white on a dark wall, dark on a blue one.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    pub at: Vec3,
    pub normal: Vec3,
    pub tile: u16,
}

/// What the head of a figure tells about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    Done,
    Fallen,
    /// All snow, while he gets a new rank.
    New,
}

/// The head of a figure of a squad: a disc of whole pixels that always turns to the viewer, with a line for each rank.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// The place of his feet, as `mid` of his faces.
    pub feet: Vec3,
    /// The end of his neck, where the lowest pixel sits.
    pub neck: Vec3,
    pub tile: u16,
    pub rank: u8,
    pub state: State,
    /// So many pixels higher over the neck than usual.
    pub floats: f32,
    /// So many times as large as usual.
    pub wide: f32,
    /// How much of it is in the snow, 0 to 1.
    pub sunk: f32,
    /// The first of the three: no head of the two others covers his, so one of them can always be read.
    pub leads: bool,
}

impl Head {
    /// In units.
    pub(crate) const RADIUS: f32 = 1.12;
    /// In pixels: twelve across, so that a line is never thinner than two. On the whole planet too, where a tile is small
    /// and only the head tells the rank.
    pub(crate) const LEAST: f32 = 5.85;
}

/// Faces one after the other that stand on one tile and are seen from equally far away.
#[derive(Debug)]
pub(crate) struct Run {
    pub tile: usize,
    pub only: Only,
    pub first: usize,
    pub count: usize,
    /// How high they reach above the ground.
    pub tall: f32,
    /// They belong to a figure of a squad.
    pub figure: bool,
    /// They belong to what the wind moves.
    pub wave: bool,
    /// They may be drawn again without the rest: figures, waves and what turns.
    pub moves: bool,
}

/// The runs of a mesh, found when it is first drawn: a picture steps over all it does not show. A copy finds its own, as
/// it may be changed.
#[derive(Debug, Default)]
pub struct Runs(OnceLock<Vec<Run>>);

impl Clone for Runs {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// Once it is drawn it stays as it is.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub points: Vec<Point>,
    pub faces: Vec<Face>,
    pub lines: Vec<Line>,
    pub panes: Vec<Pane>,
    pub heads: Vec<Head>,
    pub runs: Runs,
}

impl Mesh {
    pub(crate) fn runs(&self, materials: &[Material]) -> &[Run] {
        let part = |face: &Face| match materials[usize::from(face.material)].part {
            part @ (Part::Figure | Part::Wave) => part,
            _ => Part::Plain,
        };
        let key = |face: &Face| (face.tile, face.only, part(face), face.group > 0);
        self.runs.0.get_or_init(|| {
            let mut first = 0;
            let run = |faces: &[Face]| {
                let points =
                    faces.iter().flat_map(|f| &self.points[f.first as usize..][..usize::from(f.count)]);
                let tall = points.fold(0_f32, |tall, p| if p.height > tall { p.height } else { tall });
                let Face { tile, only, .. } = faces[0];
                first += faces.len();
                Run {
                    tile: tile.into(),
                    only,
                    first: first - faces.len(),
                    count: faces.len(),
                    tall,
                    figure: part(&faces[0]) == Part::Figure,
                    wave: part(&faces[0]) == Part::Wave,
                    moves: part(&faces[0]) != Part::Plain || faces[0].group > 0,
                }
            };
            self.faces.chunk_by(|a, b| key(a) == key(b)).map(run).collect()
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub up: Vec3,
    /// The middle of its ground: snow or water.
    pub mid: Vec3,
    /// 0 for nobody, else a side, 1 to 4.
    pub owner: u8,
    /// What stands on it is a wood without needles, of another planet than that of ice: a head looks out of that, too.
    pub wood: bool,
}

/// Between two tiles, a line seen from far away.
#[derive(Clone, Copy, Debug)]
pub struct Border {
    pub ends: [Vec3; 2],
    pub tiles: [u16; 2],
    pub sea: bool,
}

#[derive(Clone, Debug)]
pub struct Planet {
    pub home: Home,
    pub radius: f32,
    /// At most 1024: a pixel keeps its tile in ten bits.
    pub tiles: Vec<Tile>,
    pub borders: Vec<Border>,
    /// At most 255. A pixel keeps the number of its material only below 64: whoever asks it for a later one gets 0.
    pub materials: Vec<Material>,
}

#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub planet: &'a Planet,
    /// Ground and buildings; the sea; units and marks. Each is built anew only when it changes.
    pub layers: [&'a Mesh; 3],
    pub camera: &'a Camera,
    pub detail: &'a Detail,
    /// Seconds.
    pub time: f32,
    /// Whether light runs along the lines and the sea sways.
    pub glow: bool,
}
