//! What a win is worth: the score with its three rows, the coins, and what they buy.

use planet::build::world::{Dress, Race};
use planet::{Colours, Home};
use rules::{Level, planets};

use crate::favours;
use crate::match_::{Match, PLAYER, begin};
use crate::play::Play;
use crate::save::Save;
use crate::scenes::Scene;

pub(crate) const SCENES: &[Scene] = &[("match-bought", || {
    let mut shared = crate::map::bought();
    begin(&mut shared, 52, false, false);
    Box::new(Play::scene(shared.save.playing.expect("it has just begun")))
})];

/// A look that coins buy.
#[derive(Debug)]
pub struct Ware {
    /// Saves keep it by this name: it never changes, and no other thing gets it.
    pub name: &'static str,
    /// A race can have several things of a kind.
    pub race: &'static str,
    pub skin: Skin,
    /// Nothing: it comes with the win.
    pub price: u32,
    /// The galaxy whose win puts it up for sale.
    pub after: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Units(Dress),
    Buildings(Race),
    /// The ground, and the colours that are its own.
    Planet(Home),
    /// On whatever ground he has chosen.
    Colours(Colours),
}

/// How a thing stands for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Bought,
    /// Its galaxy is not won.
    Closed,
    /// So many coins are missing.
    Short(u32),
    Open,
}

const fn ware(name: &'static str, race: &'static str, skin: Skin, price: u32, after: &'static str) -> Ware {
    Ware { name, race, skin, price, after }
}

const fn colours(name: &'static str, colours: Colours, price: u32, after: &'static str) -> Ware {
    ware(name, "", Skin::Colours(colours), price, after)
}

/// All there is for sale, race by race, then the colours of the other solar systems.
pub static WARES: [Ware; 29] = [
    ware("keep-units", "keep", Skin::Units(Dress::Keep), 6, "obsidian"),
    ware("keep-buildings", "keep", Skin::Buildings(Race::Keep), 10, "obsidian"),
    ware("keep-planet", "keep", Skin::Planet(Home::LAVA), 4, "obsidian"),
    ware("saucer-units", "saucer", Skin::Units(Dress::Saucer), 6, "galena"),
    ware("saucer-buildings", "saucer", Skin::Buildings(Race::Saucer), 10, "galena"),
    ware("saucer-planet", "saucer", Skin::Planet(Home::MOSS), 4, "galena"),
    ware("tether-units", "tether", Skin::Units(Dress::Tether), 6, "amber"),
    ware("tether-buildings", "tether", Skin::Buildings(Race::Tether), 10, "amber"),
    ware("tether-planet", "tether", Skin::Planet(Home::MOOR), 4, "amber"),
    ware("shell-units", "shell", Skin::Units(Dress::Shell), 6, "flint"),
    ware("shell-buildings", "shell", Skin::Buildings(Race::Shell), 10, "flint"),
    ware("shell-planet", "shell", Skin::Planet(Home::PEARL), 4, "flint"),
    ware("fortress-units", "fortress", Skin::Units(Dress::Fortress), 6, "granite"),
    ware("fortress-buildings", "fortress", Skin::Buildings(Race::Fortress), 10, "granite"),
    ware("fortress-planet", "fortress", Skin::Planet(Home::SAND), 4, "granite"),
    ware("every-units", "every", Skin::Units(Dress::Every), 0, "krateron"),
    ware("every-buildings", "every", Skin::Buildings(Race::Every), 0, "krateron"),
    colours("colours-deep", Colours::Deep, 12, "jet"),
    colours("colours-ash", Colours::Ash, 12, "slate"),
    colours("colours-ink", Colours::Ink, 12, "mica"),
    colours("colours-violet", Colours::Violet, 12, "pyrite"),
    colours("colours-rust", Colours::Rust, 12, "pumice"),
    colours("colours-brass", Colours::Brass, 12, "onyx"),
    colours("colours-copper", Colours::Copper, 18, "salt"),
    colours("colours-rose", Colours::Rose, 18, "chalk"),
    colours("colours-bone", Colours::Bone, 18, "opal"),
    colours("colours-mint", Colours::Mint, 18, "gneiss"),
    colours("colours-ember", Colours::Ember, 24, "clay"),
    colours("colours-garnet", Colours::Garnet, 24, "garnet"),
];

/// So many of one thing, and what they take from 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub count: u32,
    pub less: u32,
}

/// R-STAT-03 and 06.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    pub turns: Row,
    /// What turns fewer than `par` add, on the weekly planet.
    pub more: u32,
    /// Units lost, those gone dark too.
    pub units: Row,
    /// Bases lost.
    pub bases: Row,
}

impl Score {
    pub(crate) fn of(game: &Match, par: Option<u32>) -> Score {
        let tally = game.tally();
        // Turns that were played on do not count.
        let turns = tally.met.unwrap_or(tally.turns);
        let more = match par {
            Some(par) if game.is_try() => par.saturating_sub(turns) * 50 / par,
            _ => 0,
        };
        Score { more, ..Score::new(par, turns, game.state().lost[PLAYER as usize], tally.bases) }
    }

    /// `par`: the good number of turns, twice as many take 50. None: turns take nothing.
    pub fn new(par: Option<u32>, turns: u32, units: u32, bases: u32) -> Score {
        let late = par.map_or(0, |par| turns.saturating_sub(par) * 50 / par);
        Score {
            turns: Row { count: turns, less: late },
            more: 0,
            units: Row { count: units, less: units * 3 },
            bases: Row { count: bases, less: bases * 10 },
        }
    }

    /// 10 to 100, on the weekly planet over 100 too.
    pub fn points(&self) -> u32 {
        (100 + self.more).saturating_sub(self.turns.less + self.units.less + self.bases.less).max(10)
    }
}

impl Save {
    /// R-STAT-04. Counted from the wins, so none is there twice.
    pub fn coins(&self) -> u32 {
        if let Some(coins) = self.tested.coins {
            return coins;
        }
        let first = |planet: &&Level| self.has_won(planet);
        let hard = planets().iter().filter(|planet| self.hard.contains_key(&planet.id)).count();
        planets().iter().filter(first).map(|planet| planet.coins).sum::<u32>()
            + hard as u32
            + self.systems_of_sky()
            + self.coins_kept()
            + self.favour_coins()
    }

    /// R-STAT-05. The coins that can be spent.
    pub fn purse(&self) -> u32 {
        self.coins().saturating_sub(self.bought.values().sum())
    }

    /// As many as there can be: one more for each hard win, and one for each favour.
    pub fn all_coins(&self) -> u32 {
        planets().iter().map(|planet| planet.coins + 1).sum::<u32>() + self.coins_kept() + favours::coins()
    }
}

#[cfg(test)]
mod tests {
    use rules::{Command, galaxies, read_levels};

    use super::*;
    use crate::match_::Tally;

    /// Counted from the map: each solar system brings its coins and what it puts up for sale.
    #[test]
    fn the_coins_of_all_planets_buy_about_two_thirds_of_what_is_sold_with_them() {
        let here = |ware: &&Ware| galaxies().iter().any(|galaxy| galaxy.id == ware.after);
        let earned: u32 = planets().iter().map(|planet| planet.coins + 1).sum();
        let asked: u32 = WARES.iter().filter(here).map(|ware| ware.price).sum();
        let share = 100 * earned / asked;
        assert!((45..=80).contains(&share), "{earned} coins buy {share} % of {asked}");
    }

    /// Blue stands beside the base of red, who cannot feed two units of rank 3.
    const LEVEL: &str = "level 1
        planet 2
        sides red blue
        spread 0
        goal land 60 turns 3
        stock red 4 0
        land 0-20
        red 0-12 14
        blue 13 15-20
        base 14 20
        red rank3 0 1
        blue rank2 13";

    #[test]
    fn turns_units_and_bases_cost() {
        let level = &read_levels(LEVEL).unwrap()[0];
        let mut game = Match::start(level);
        let take = Command::Move { from: 13, to: 14 };
        for command in [Command::Unit(12), Command::End, take, Command::End, Command::End, Command::End] {
            game.send(command).unwrap();
        }
        game.win().unwrap();
        assert_eq!(game.winner(), Some(PLAYER));
        // The base was taken, one unit went dark.
        let tally = Tally { turns: 3, met: None, bases: 1, dark: 1, bought: [1, 0, 0, 0], ore: 0 };
        assert_eq!(game.tally(), &tally);
        let score = Score::of(&game, Some(2));
        let rows = [score.turns, score.units, score.bases].map(|row| (row.count, row.less));
        assert_eq!(rows, [(3, 25), (1, 3), (1, 10)]);
        assert_eq!((score.points(), Score::of(&game, None).points()), (62, 87));
        let long = Score { turns: Row { count: 60, less: 200 }, ..score };
        assert_eq!(long.points(), 10);
    }
}
