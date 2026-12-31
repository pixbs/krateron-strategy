//! The whole game without a platform. A shell hands touches and time in and gets a picture,
//! sounds and a text to keep. The web page, the phone apps, the tests and `cargo x look` are all
//! such shells, so what works in one works in all.

mod achievements;
mod anew;
mod ball;
mod controls;
#[cfg(test)]
mod crowd;
mod free;
mod guide;
mod languages;
mod map;
pub mod match_;
mod music;
mod near;
mod place;
mod play;
pub mod save;
mod scenes;
mod score;
mod screen;
mod settings;
mod shown;
pub mod sound;
mod space;
mod store;
mod story;
mod title;
mod trails;
mod words;

pub use controls::Control;
pub use kit::{Picture, Tone};
pub use music::Song;
pub use play::stage::{FirstView, first_view};
pub use scenes::scenes;
pub use score::Score;
pub use screen::Screen;
pub use sound::Sound;
pub use story::name;
pub use words::proof::{Proof, prove};
pub use words::{about, languages, speak, speak_long, speak_only};

use kit::character::Who;
use kit::text::BREAK;
use place::{Go, Place, Shared};
use rules::Level;

/// What a shell tells the game. Places are screen pixels from the upper left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Screen(Screen),
    /// A finger or the mouse button goes down, moves, goes up. `id` tells fingers apart.
    Press {
        id: u32,
        x: f32,
        y: f32,
    },
    Move {
        id: u32,
        x: f32,
        y: f32,
    },
    Release {
        id: u32,
        x: f32,
        y: f32,
    },
    /// The system took the finger away.
    Cancel {
        id: u32,
    },
    /// The mouse rests here without a button.
    Hover {
        x: f32,
        y: f32,
    },
    /// Notches of a wheel, up is nearer.
    Wheel {
        x: f32,
        y: f32,
        notches: f32,
    },
    Key(Key),
    /// The key of [`Key::Accept`] is let go, or the keyboard has left the game.
    KeyUp,
    /// The control with this place in [`Game::controls`] is pressed, by its name and not by a finger.
    Control(usize),
    /// The system asks for less motion.
    Still(bool),
    /// The game is covered or in the background: nothing is drawn until it is back.
    Away(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    /// Enter: a tap on what has the focus.
    Accept,
    /// Escape or the back gesture of a phone.
    Back,
    Undo,
    /// To the next thing that can be tapped.
    Next,
    /// Space: end the turn.
    End,
    /// M: out to the whole planet, and back.
    Whole,
    /// H: a planet played hard.
    Hard,
}

/// What a shell shows, plays and keeps after a [`Game::frame`].
#[derive(Clone, Debug, Default)]
pub struct Output {
    /// The picture changed since the last frame.
    pub fresh: bool,
    /// Sounds to start now.
    pub sounds: Vec<Sound>,
    /// Sounds of a rival, half as loud.
    pub soft: Vec<Sound>,
    /// How much higher or lower in percent the sounds of a touch are this time.
    pub pitch: i8,
    /// Who is about to speak: their voice is to be loaded.
    pub speaker: Option<Who>,
    /// The note of a letter that appeared, beside the other sounds.
    pub voice: Option<Sound>,
    /// The song that sounds now, in every frame. None: no music.
    pub song: Option<Song>,
    /// Strength of a tap of the phone's motor, 1 to 3.
    pub tap: Option<u8>,
    /// Text to store in place of the last one.
    pub save: Option<String>,
    /// All that was achieved, for the stores: once after the start, then when it has changed. One a line with how far it
    /// is, `planets21 14`, then `score 1312`. What is not in it has not begun.
    pub achieved: Option<String>,
    /// Seconds until the game wants the next frame. None: not before the next input.
    pub next: Option<f64>,
}

/// So many seconds a shell counts for a picture at most. A longer wait would hardly go by.
const COUNTS: f64 = 0.1;

pub struct Game {
    shared: Shared,
    place: Box<dyn Place>,
    /// Where the store, the guide, the settings, the list of languages or the new start were opened, as long as they are: the last one on top.
    waits: Vec<Box<dyn Place>>,
    picture: Picture,
    /// Pictures that had a sound.
    heard: usize,
    /// A match has the screen, or what was opened from it.
    in_match: bool,
    song: Song,
    /// The last text of [`Output::achieved`]. None: nobody has looked yet.
    achieved: Option<String>,
}

impl Game {
    /// `saved` is the last text of [`Output::save`]. What cannot be read counts as nothing.
    pub fn new(saved: Option<&str>) -> Self {
        let mut shared = Shared::new(saved);
        words::kept(shared.save.settings.language);
        shared.save.speaks(words::spoken());
        let start = title::start(&shared);
        let place = place::open(start, &shared);
        Self::at(shared, place, start == Go::Left)
    }

    /// One screen in one state, as `cargo x look` and `?scene=` show it.
    pub fn scene(name: &str) -> Option<Self> {
        Some(Self::at(Shared::new(None), scenes::open(name)?, true))
    }

    /// A match of this level from its start, whether or not the game leads to it.
    pub fn level(level: &Level, hard: bool) -> Self {
        let mut shared = Shared::new(None);
        shared.levels.push(level.clone());
        match_::begin(&mut shared, level.id, hard, false);
        let place = place::open(Go::Left, &shared);
        Self::at(shared, place, true)
    }

    /// `in_match`: a match has the screen as soon as there is one.
    fn at(shared: Shared, place: Box<dyn Place>, in_match: bool) -> Self {
        let picture = shared.screen.picture();
        let song = Song::default();
        let mut new =
            Self { shared, place, waits: Vec::new(), picture, heard: 0, in_match, song, achieved: None };
        new.listen();
        new
    }

    /// Which song belongs here. A match that is won is no longer kept: its song stays until the place is left.
    fn listen(&mut self) {
        if !self.in_match {
            self.song = Song::Orbit;
        } else if let Some(game) = &self.shared.save.playing {
            self.song = Song::of(game.opponent());
        }
    }

    fn song(&self) -> Option<Song> {
        self.shared.save.settings.music.then_some(self.song)
    }

    pub fn input(&mut self, input: Input) {
        match input {
            Input::Screen(screen) => {
                self.picture = screen.picture();
                self.shared.screen = screen;
            }
            Input::Still(calm) => {
                self.shared.calm = calm;
            }
            Input::Away(away) => self.shared.away = away,
            _ => {}
        }
        self.shared.quiet = 0.0;
        self.shared.settle();
        self.shared.stale = true;
        let before = words::spoken();
        match input {
            Input::Control(index) => self.place.press(&mut self.shared, index),
            _ => self.place.input(&mut self.shared, input),
        }
        self.reword(before);
    }

    /// `seconds` since the last frame.
    pub fn frame(&mut self, seconds: f64) -> Output {
        if self.shared.away {
            return Output { song: self.song(), ..Output::default() };
        }
        self.shared.quiet += seconds;
        self.shared.settle();
        let frame = self.place.frame(&mut self.shared, seconds, &mut self.picture);
        self.shared.stale = false;
        // Before the next place is open: a match begins with its first frame.
        self.listen();
        if let Some(go) = frame.go {
            self.lead(go);
        }
        let mut output = std::mem::take(&mut self.shared.output);
        output.settle(self.shared.save.settings.sound);
        if !output.sounds.is_empty() || !output.soft.is_empty() {
            output.vary(self.heard);
            self.heard += 1;
        }
        if output.save.is_some() || self.achieved.is_none() {
            let now = self.shared.save.achieved();
            let is_new = !now.is_empty() && self.achieved.as_ref() != Some(&now);
            output.achieved = is_new.then(|| now.clone());
            self.achieved = Some(now);
        }
        output.song = self.song();
        output.fresh = frame.fresh;
        output.next = if self.shared.stale { Some(0.0) } else { frame.next.map(|next| next.min(COUNTS)) };
        output
    }

    /// To another place.
    fn lead(&mut self, go: Go) {
        self.shared.last = match go {
            Go::Play { level, .. } => Some(level),
            _ => self.shared.save.playing.as_ref().map(|game| game.level()).or(self.shared.last),
        };
        let over =
            matches!(go, Go::Store | Go::Guide(_) | Go::Settings | Go::Languages | Go::Anew | Go::Unhear);
        let waits = self.waits.pop_if(|_| go == Go::Back);
        self.in_match = match go {
            Go::Play { .. } | Go::Left => true,
            _ if over => self.in_match,
            _ => self.in_match && waits.is_some(),
        };
        let next = waits.unwrap_or_else(|| place::open(go, &self.shared));
        let before = std::mem::replace(&mut self.place, next);
        if over {
            self.waits.push(before);
        } else if go != Go::Back {
            self.waits.clear();
        }
        self.shared.stale = true;
    }

    /// The system speaks another language now: [`speak`]. What the player has chosen wins over it.
    pub fn speak(&mut self, wanted: &str) {
        let before = words::spoken();
        speak(wanted);
        words::kept(self.shared.save.settings.language);
        self.reword(before);
    }

    /// After the language may have changed: what holds words of the one before takes new ones. A talk that stands there,
    /// or was the last thing that happened, is said once more.
    fn reword(&mut self, before: &str) {
        if words::spoken() == before {
            return;
        }
        let again = self.shared.save.speaks(words::spoken());
        for place in [&mut self.place].into_iter().chain(&mut self.waits) {
            place.reword(&self.shared, again);
        }
        self.shared.output.save = Some(self.shared.save.to_string());
        self.shared.stale = true;
    }

    pub fn picture(&self) -> &Picture {
        &self.picture
    }

    /// Screen pixels for each pixel of the picture, always a whole number.
    pub fn scale(&self) -> u32 {
        self.shared.screen.scale()
    }

    pub fn controls(&self) -> Vec<Control> {
        let whole = |control: Control| Control { name: control.name.replace(BREAK, ""), ..control };
        self.place.controls(&self.shared).into_iter().map(whole).collect()
    }

    /// An address to open in the browser of the system, once: the last input was a tap on its key. A shell may ask right
    /// after the input: a web browser opens nothing later.
    pub fn link(&mut self) -> Option<&'static str> {
        self.shared.link.take()
    }

    /// Whether [`Key::Back`] does something here. If not, the back gesture of a phone leaves the app.
    pub fn goes_back(&self) -> bool {
        self.place.goes_back()
    }

    /// What a screen reader says of this moment, one thing a line: first what has the focus of the keys. A line
    /// that is another one than before is news.
    pub fn said(&self) -> String {
        self.place.said(&self.shared).join("\n").replace(BREAK, "")
    }
}

#[cfg(test)]
mod tests {
    use rules::Command;

    use super::*;
    use crate::words::word;

    fn settle(game: &mut Game) {
        (0..40).for_each(|_| drop(game.frame(0.1)));
    }

    fn names(game: &Game) -> Vec<String> {
        game.controls().into_iter().map(|control| control.name).collect()
    }

    fn tap(game: &mut Game, name: &str) {
        let at = names(game).iter().position(|one| one == name);
        game.input(Input::Control(at.unwrap_or_else(|| panic!("no {name} in {:?}", names(game)))));
        settle(game);
    }

    /// The star, whatever its word is.
    fn star(game: &mut Game) {
        let last = names(game).pop().unwrap();
        tap(game, &last);
    }

    /// From the match through both screens to another language, and back.
    fn turn_to(game: &mut Game, language: &str) {
        for key in [word!("said.pause"), word!("key.settings"), word!("key.language"), language] {
            tap(game, key);
        }
        star(game);
        star(game);
        star(game);
    }

    /// The first start, in this language: the first talk of the first planet.
    fn first(language: &str) -> (Game, String) {
        speak(language);
        let mut game = Game::new(None);
        settle(&mut game);
        let said = talk(&game).expect("the ring speaks first");
        (game, said)
    }

    fn talk(game: &Game) -> Option<String> {
        let skips = names(game).iter().any(|name| name == word!("said.skip"));
        skips.then(|| game.said().lines().last().unwrap_or_default().to_owned())
    }

    fn state(game: &Game) -> (String, Vec<Command>) {
        let playing = game.shared.save.playing.as_ref().unwrap();
        (playing.state().to_string(), playing.kept().to_vec())
    }

    #[test]
    fn with_less_motion_the_first_start_goes_on_as_quickly() {
        speak("en");
        let mut game = Game::new(None);
        game.input(Input::Still(true));
        // As the shells do it.
        let (mut time, mut next) = (0.0, Some(0.0_f64));
        while let Some(wait) = next.filter(|_| time < 2.0) {
            time += wait.max(1.0 / 60.0);
            next = game.frame(wait.clamp(1.0 / 60.0, COUNTS)).next;
        }
        assert!(talk(&game).is_some(), "{:?}", names(&game));
    }

    #[test]
    fn no_talk_is_lost_by_another_language() {
        let german = first("de").1;
        // It stands there, on its second page.
        let (mut game, english) = first("en");
        tap(&mut game, word!("said.go-on"));
        tap(&mut game, word!("said.go-on"));
        turn_to(&mut game, "Deutsch");
        assert_ne!(german, english);
        assert_eq!(talk(&game).as_ref(), Some(&german));

        // It was skipped just now, in this start of the game or in the one before.
        for again in [false, true] {
            let (mut game, _) = first("en");
            tap(&mut game, word!("said.skip"));
            assert_eq!(talk(&game), None);
            if again {
                game = Game::new(Some(&game.shared.save.to_string()));
                settle(&mut game);
                assert_eq!(talk(&game), None);
            }
            turn_to(&mut game, "Deutsch");
            assert_eq!(talk(&game).as_ref(), Some(&german));
            // Heard in German, and the same language chosen once more: that is enough.
            tap(&mut game, word!("said.skip"));
            turn_to(&mut game, "Deutsch");
            assert_eq!(talk(&game), None);
        }
    }

    #[test]
    fn after_a_command_another_language_says_nothing_again_and_changes_nothing() {
        let (mut game, _) = first("en");
        tap(&mut game, word!("said.skip"));
        let speaks = |game: &Game| names(game).iter().any(|name| name == word!("said.go-on"));
        // Until a turn begins in which nobody has anything to say.
        game.input(Input::Key(Key::End));
        settle(&mut game);
        while speaks(&game) {
            while speaks(&game) {
                tap(&mut game, word!("said.go-on"));
            }
            game.input(Input::Key(Key::End));
            settle(&mut game);
        }
        let before = (state(&game), game.shared.save.heard.clone());
        turn_to(&mut game, "Українська");
        assert!(!speaks(&game), "{}", game.said());
        assert_eq!((state(&game), game.shared.save.heard.clone()), before);
    }

    #[test]
    fn the_pause_opens_at_any_moment_of_a_match() {
        for scene in ["talk", "talk-two", "talk-dark", "unit", "base", "lesson"] {
            speak("en");
            let mut game = Game::scene(scene).unwrap();
            game.frame(0.02);
            game.frame(0.02);
            tap(&mut game, word!("said.pause"));
            assert!(names(&game).contains(&word!("key.settings").to_owned()), "{scene}");
        }
    }

    #[test]
    fn the_choice_is_kept_and_wins_over_the_system() {
        let (mut game, _) = first("fr-CA");
        turn_to(&mut game, "日本語");
        assert_eq!(about()[0], "ja");
        // The system comes with its own again: the app is back in front.
        game.speak("fr");
        assert_eq!(about()[0], "ja");
        let kept = game.shared.save.to_string();
        speak("fr");
        let mut game = Game::new(Some(&kept));
        assert_eq!(about()[0], "ja");
        settle(&mut game);
        tap(&mut game, word!("said.pause"));
        tap(&mut game, word!("key.settings"));
        tap(&mut game, word!("key.language"));
        let first = names(&game).swap_remove(0);
        assert!(first.ends_with("Français"), "{first}");
        tap(&mut game, &first);
        assert_eq!(about()[0], "fr");
        let kept = game.shared.save.to_string();
        speak("de");
        Game::new(Some(&kept));
        assert_eq!(about()[0], "de");
    }

    #[test]
    fn an_old_save_has_the_language_of_the_system_and_one_to_look_at_wins_over_all() {
        speak("pl");
        Game::new(Some("sound on\nmusic on\nmotion system\nrival 1\nmap 2\n"));
        assert_eq!(about()[0], "pl");
        speak_only("uk");
        let mut game = Game::new(Some("language de\n"));
        assert_eq!(about()[0], "uk");
        settle(&mut game);
        turn_to(&mut game, "Deutsch");
        assert_eq!((about()[0], game.shared.save.settings.language), ("de", Some("de")));
    }

    #[test]
    fn the_map_speaks_the_new_language_and_its_pause_stays() {
        speak("en");
        let mut game = Game::new(None);
        game.lead(Go::Map);
        settle(&mut game);
        let before = game.said();
        tap(&mut game, word!("said.pause"));
        tap(&mut game, word!("key.settings"));
        tap(&mut game, word!("key.language"));
        tap(&mut game, "Italiano");
        star(&mut game);
        assert!(names(&game).contains(&word!("pause.privacy").to_owned()));
        star(&mut game);
        assert!(names(&game).contains(&word!("key.guide").to_owned()));
        star(&mut game);
        let all = game.said();
        let words = |said: &str| said.lines().nth(1).map(String::from);
        assert!(words(&all).is_some() && words(&all) != words(&before), "{all}");
    }
}
