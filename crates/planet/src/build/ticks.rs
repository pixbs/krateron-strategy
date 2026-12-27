//! Short lines where white tiles meet, so that one sees where a tile ends.

use super::mesh::Maker;
use super::world::World;

/// The ticks at the corners of all tiles. They are part of the land: nothing that rises or falls takes them along.
pub fn ticks(_world: &World, _maker: &mut Maker) {}
