//! Towers: a shaft on low steps with the light of its side, for a high one two of them.

use super::mesh::Maker;
use super::world::World;

/// Every tower on its tile. It rises and falls like all that is built. What hides a tile behind it is found among the
/// faces with `Only::Far`: `Globe::clear_view`.
pub fn towers(_world: &World, _maker: &mut Maker) {}
