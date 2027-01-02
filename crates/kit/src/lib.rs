//! The picture everything is drawn into, and the parts of the interface. Knows nothing of the game:
//! it gets sprites, numbers and states. How the parts look: `docs/interface.md`.

pub mod bar;
pub mod character;
pub mod column;
pub mod key;
pub mod motion;
pub mod packed;
mod picture;
pub mod plate;
mod script;
pub mod shape;
pub mod sprite;
pub mod store;
pub mod text;

pub use picture::{PALETTE, Palette, Picture, Tone};
