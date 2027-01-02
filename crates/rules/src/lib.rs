//! The rules of `docs/rules.md`. Pure: no screen, no clock, no random but the state's own.
//! The ids in the comments, such as R-CAP-03, are the ids there.

mod act;
mod ask;
mod base;
mod board;
mod fog;
mod level;
mod make;
mod midway;
mod random;
mod skill;
pub mod sky;
mod state;
mod text;
mod tie;
mod turn;

pub use act::*;
pub use ask::*;
pub use board::*;
pub use fog::*;
pub use level::*;
pub use make::*;
pub use midway::*;
pub use random::*;
pub use skill::*;
pub use state::*;
pub use text::*;
pub use tie::*;
pub use turn::*;
