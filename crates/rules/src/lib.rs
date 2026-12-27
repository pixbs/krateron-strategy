//! The rules of `docs/rules.md`. Pure: no screen, no clock, no random but the state's own.
//! The ids in the comments, such as R-CAP-03, are the ids there.

mod act;
mod ask;
mod base;
mod board;
mod level;
mod make;
mod random;
mod skill;
mod state;
mod text;
mod turn;

pub use act::{Command, Event, Refusal, apply};
pub use ask::{Forecast, Useful, forecast, legal, needs, price, reach, useful};
pub use board::neighbours;
pub use level::{Level, Logic, Rival, campaign, read_levels, start};
pub use make::{FREE, Free};
pub use random::Random;
pub use skill::{HARVEST, Skill, skill_price};
pub use state::{
    Cover, Goal, Purchase, Rank, Realm, STEPS, Side, State, Store, Tile, TileId, Unit, living, realm, realms,
};
pub use text::Mistake;
pub use turn::{DRILL_EATS, DRILL_GIVES, drill_gives, income};
