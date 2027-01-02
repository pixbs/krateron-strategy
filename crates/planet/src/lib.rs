//! Draws the planet: a [`Scene`] of meshes goes in, a picture in twelve colours comes out.
//!
//! The steps, one module each: `solid` finds the face that each pixel shows, `shadow` looks from the sun, `look` paints
//! the faces, `steps` works over the whole picture, `lines` draws what is one pixel wide. Rows are counted from below,
//! as heights are; only the finished picture starts at the top.

pub mod build;
mod camera;
mod control;
mod home;
mod lines;
mod look;
mod maths;
mod painter;
mod raster;
mod scene;
mod shadow;
mod sight;
mod solid;
mod steps;
mod turn;
mod veil;

pub use build::Globe;
pub use camera::{Camera, Detail, Frame, Near, View};
pub use control::{Control, between};
pub use home::{Colours, Ground, Home, Style};
pub use maths::Vec3;
pub use painter::{Fresh, Painter};
pub use scene::*;
pub use turn::{apart, part};
pub use veil::Known;
