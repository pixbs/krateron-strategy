//! Which song plays where: `docs/play.md`, "Music".

use planet::build::world::Race;

use crate::Output;

/// One song. A shell plays the file with its name, in a loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Song {
    /// Outside of a match.
    #[default]
    Orbit,
    Thaw,
    Cloak,
    Routine,
    Hold,
    Even,
    Welcome,
}

impl Song {
    /// Against a first rival of this race.
    pub(crate) fn of(race: Race) -> Self {
        match race {
            Race::Basalt => Self::Thaw,
            Race::Keep => Self::Cloak,
            Race::Saucer => Self::Routine,
            Race::Tether => Self::Hold,
            Race::Shell => Self::Even,
            Race::Fortress => Self::Welcome,
        }
    }

    /// The name of its file, without the ending.
    pub fn name(self) -> &'static str {
        match self {
            Self::Orbit => "orbit",
            Self::Thaw => "thaw",
            Self::Cloak => "cloak",
            Self::Routine => "routine",
            Self::Hold => "hold",
            Self::Even => "even",
            Self::Welcome => "welcome",
        }
    }

    /// From its start to where it starts again, without the second more at both ends of the file.
    pub fn seconds(self) -> u32 {
        if self == Self::Orbit { 126 } else { 144 }
    }
}

impl Output {
    /// For a border: the name of the song and its length in seconds, `thaw 144`. Empty: no music.
    pub fn song_text(&self) -> String {
        self.song.map(|song| format!("{} {}", song.name(), song.seconds())).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use rules::{Free, galaxies, planets};

    use super::Song;
    use crate::match_::find;
    use crate::place::{Go, Shared, open};
    use crate::{Game, Input, Key, Output, Screen};

    /// Without a picture, for it takes longer than all the rest.
    fn song(game: Game) -> String {
        Output { song: game.song(), ..Output::default() }.song_text()
    }

    /// Presses the control whose name begins like this, and goes on until nothing moves on.
    fn press(game: &mut Game, name: &str, songs: &mut Vec<String>) {
        let at = game.controls().iter().position(|control| control.name.starts_with(name));
        game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name}"))));
        go_on(game, songs);
    }

    fn go_on(game: &mut Game, songs: &mut Vec<String>) {
        for _ in 0..30 {
            songs.push(game.frame(0.1).song_text());
        }
        songs.dedup();
    }

    #[test]
    fn each_galaxy_and_each_free_planet_has_the_song_of_its_first_rival() {
        let songs = [
            ("tuff", "thaw 144"),
            ("obsidian", "cloak 144"),
            ("galena", "routine 144"),
            ("amber", "hold 144"),
            ("flint", "even 144"),
            ("granite", "welcome 144"),
        ];
        assert_eq!(galaxies().len(), songs.len());
        for (galaxy, (id, name)) in galaxies().iter().zip(songs) {
            assert_eq!(galaxy.id, id);
            for planet in &galaxy.planets {
                let level = find(planets(), *planet).unwrap();
                for hard in [false, true] {
                    assert_eq!(song(Game::level(level, hard)), name, "{}, hard: {hard}", level.id);
                }
            }
        }
        for planet in 0..10 {
            let level = Free { size: 5, rivals: 3, sharp: 1, planet }.level();
            let race = crate::free::scenery(&level).looks[level.rivals[0].side as usize].buildings;
            assert_eq!(song(Game::level(&level, false)), format!("{} 144", Song::of(race).name()));
        }
        let mut alone = planets()[0].clone();
        alone.rivals.clear();
        assert_eq!(song(Game::level(&alone, false)), "thaw 144");
    }

    #[test]
    fn title_map_free_play_and_guide_have_orbit_and_music_off_has_none() {
        for name in ["title", "map", "space-galaxies", "pause-map", "free", "guide"] {
            assert_eq!(song(Game::scene(name).unwrap()), "orbit 126", "{name}");
        }
        assert_eq!(song(Game::new(None)), "orbit 126");
        assert_eq!(song(Game::new(Some("music off"))), "");
        assert_eq!(song(Game::new(Some("sound off\nmusic on"))), "orbit 126");
        assert_eq!(song(Game::new(Some("sound off"))), "", "a save from before the key");
    }

    #[test]
    fn a_song_changes_only_with_the_place_and_stays_in_the_background() {
        let shared = Shared::new(None);
        let mut game = Game::at(shared, open(Go::Title, &Shared::new(None)), false);
        game.input(Input::Screen(Screen { width: 780, height: 1688, ..Screen::default() }));
        let mut songs = Vec::new();
        go_on(&mut game, &mut songs);
        assert_eq!(songs, ["orbit 126", "thaw 144"], "the first start leads to the first planet");
        game.input(Input::Key(Key::Back));
        press(&mut game, "Guide", &mut songs);
        game.input(Input::Away(true));
        songs.push(game.frame(0.1).song_text());
        game.input(Input::Away(false));
        press(&mut game, "Back", &mut songs);
        assert_eq!(songs, ["orbit 126", "thaw 144"], "the pause and its guide");
        press(&mut game, "Settings", &mut songs);
        press(&mut game, "Music on", &mut songs);
        press(&mut game, "Music off", &mut songs);
        press(&mut game, "Back", &mut songs);
        press(&mut game, "Map", &mut songs);
        assert_eq!(songs, ["orbit 126", "thaw 144", "", "thaw 144", "orbit 126"]);
    }

    #[test]
    fn the_end_keeps_the_song_until_the_map_is_there() {
        let mut game = Game::scene("goal").unwrap();
        game.input(Input::Screen(Screen { width: 780, height: 1688, ..Screen::default() }));
        let mut songs = Vec::new();
        go_on(&mut game, &mut songs);
        press(&mut game, "Win", &mut songs);
        assert!(game.shared.save.playing.is_none(), "the match is won and over");
        press(&mut game, "Map", &mut songs);
        assert_eq!(songs, ["thaw 144", "orbit 126"]);
    }
}
