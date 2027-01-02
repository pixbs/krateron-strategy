//! The whole game without a platform. A shell hands touches and time in and gets a picture,
//! sounds and a text to keep. The web page, the phone apps, the tests and `cargo x look` are all
//! such shells, so what works in one works in all.

mod achievements;
mod anew;
mod ball;
mod controls;
#[cfg(test)]
mod crowd;
mod favours;
mod free;
mod guide;
mod join;
mod languages;
mod logbook;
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
mod speed;
mod store;
mod story;
mod tabs;
mod test;
mod title;
mod trails;
mod unwritten;
pub mod week;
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
pub use unwritten::take_whole_map;
pub use words::proof::{Proof, prove};
pub use words::{about, lacks, languages, pack, speak, speak_long, speak_only};

use kit::character::Who;
use kit::text::BREAK;
use place::{Go, News, Place, Shared};
use rules::Level;
use save::Save;
use words::word;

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
    /// Two fingers on a trackpad: the planet goes along by so many points.
    Slide {
        right: f32,
        down: f32,
    },
    Key(Key),
    /// The key of [`Key::Accept`] is let go, or the keyboard has left the game.
    KeyUp,
    /// The control with this place in [`Game::controls`] is pressed, by its name and not by a finger.
    Control(usize),
    /// What the device has for achievements and leaderboards, and who is signed in there. None, as at the start: nothing.
    Service(Option<(Service, Player)>),
    /// The system asks for less motion.
    Still(bool),
    /// The game is covered or in the background: nothing is drawn until it is back.
    Away(bool),
}

/// Where achievements and leaderboards are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    GameCenter,
    PlayGames,
}

/// Who is signed in there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    Nobody,
    /// Whose progress this is.
    Own,
    Other,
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

/// What has to lie outside, where the other devices of the player find it: [`Game::progress`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// For [`Game::join`], on any device.
    pub text: String,
    /// Seconds played, and a line about it, `9 of 21 planets`.
    pub seconds: u32,
    pub about: String,
}

/// So many seconds a shell counts for a picture at most. A longer wait would hardly go by.
const COUNTS: f64 = 0.1;
/// Seconds from one frame to the next that count as played at most: nobody thinks longer.
const THINKS: f64 = 60.;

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
    /// What lies outside, and what was handed out last to lie there, both as `Save::progress`.
    there: Option<String>,
    given: Option<String>,
    /// The save has changed since somebody asked for it.
    is_new: bool,
    /// It says itself what the device has, and asks nothing of the shell.
    is_scene: bool,
}

impl Game {
    /// `saved` is the last text of [`Output::save`]. What cannot be read counts as nothing.
    pub fn new(saved: Option<&str>) -> Self {
        let mut shared = Shared::new(saved);
        words::kept(shared.save.settings.language);
        shared.save.speaks(words::spoken());
        shared.asks.push(match shared.save.settings.service {
            None => "never".into(),
            Some(true) => "on".into(),
            Some(false) => "off".into(),
        });
        let start = title::start(&shared);
        let place = place::open(start, &shared);
        Self::at(shared, place, start == Go::Left)
    }

    /// One screen in one state, as `cargo x look` and `?scene=` show it.
    pub fn scene(name: &str) -> Option<Self> {
        Some(Self { is_scene: true, ..Self::at(Shared::new(None), scenes::open(name)?, true) })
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
        let mut new = Self {
            shared,
            place,
            waits: Vec::new(),
            picture,
            heard: 0,
            in_match,
            song,
            achieved: None,
            there: None,
            given: None,
            is_new: true,
            is_scene: false,
        };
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
        if let Input::Service(service) = input {
            // Nobody has touched anything.
            if let Some(own) = &mut self.shared.own {
                own.service = service;
            } else if !self.is_scene {
                self.shared.service = service;
                self.shared.stale = true;
            }
            return;
        }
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
        if let Some(there) = self.shared.comes.take() {
            self.join(&there);
        }
        let mut output = std::mem::take(&mut self.shared.output);
        if let Some(own) = &mut self.shared.own {
            output.save = own.unsaved.take();
        }
        output.settle(self.shared.save.settings.sound);
        if !output.sounds.is_empty() || !output.soft.is_empty() {
            output.vary(self.heard);
            self.heard += 1;
        }
        self.is_new |= output.save.is_some();
        let counts = !self.is_scene && self.shared.own.is_none();
        if counts && (output.save.is_some() || self.achieved.is_none()) {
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
        let go = match go {
            // The day is over or the clock was changed while the screen went there.
            Go::Try if !self.shared.go_on_trying() => Go::Week,
            Go::Map if self.shared.shows_week() => Go::All,
            Go::Left => {
                self.shared.save.bring(false);
                go
            }
            Go::Week => {
                self.shared.set_free(None);
                go
            }
            _ => go,
        };
        self.shared.last = match go {
            Go::Play { level, .. } => Some(level),
            _ => self.shared.save.playing.as_ref().map(|game| game.level()).or(self.shared.last),
        };
        let over = matches!(
            go,
            Go::Store
                | Go::Favours
                | Go::Logbook
                | Go::Guide(_)
                | Go::Settings
                | Go::Languages
                | Go::Anew
                | Go::Unhear
                | Go::GiveUp
                | Go::Connect(_)
                | Go::Test
                | Go::Speed
        );
        let waits = self.waits.pop_if(|_| go == Go::Back);
        self.in_match = match go {
            Go::Play { .. } | Go::Left | Go::Try => true,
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

    /// The words of a language have come, made by [`pack`], or only its name: then there was no net. Asked for by
    /// [`lacks`].
    pub fn bring(&mut self, pack: String) {
        let before = words::spoken();
        if let Some(came) = words::bring(pack) {
            self.place.brought(&mut self.shared, came);
            self.shared.stale = true;
        }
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

    /// What the shell has to do with [`Service`], one a line, each once. After the start the first line says how the switch
    /// stands: `never` before the first tap, `on` or `off`. Only `on` lets it connect. Then the same when it changes,
    /// `anew` when the game was started anew: what the shell keeps about the player goes. `achievements` and
    /// `leaderboards` open them, `leaderboard-week` that of the weekly planet. `week 114 1804402800`: a try on it has ended,
    /// its score, and the second since 1970 in which that stops counting. It comes whatever the switch says.
    pub fn asks(&mut self) -> Option<String> {
        let mut asks = std::mem::take(&mut self.shared.asks);
        if let Some(own) = &mut self.shared.own {
            asks = std::mem::take(&mut own.asks);
        }
        (!self.is_scene && !asks.is_empty()).then(|| asks.join("\n"))
    }

    /// The time before each frame, seconds since 1970: the game cannot count on by itself, a shell cuts a pause short.
    pub fn time(&mut self, seconds: f64) {
        if !self.is_scene {
            let is_first = self.shared.now == 0.;
            let gone = seconds - std::mem::replace(&mut self.shared.now, seconds);
            if is_first {
                // One that was left goes on at once, but not after its week.
                self.shared.end_week();
            } else {
                self.shared.save.played += gone.clamp(0., THINKS);
            }
        }
    }

    /// The save that lies outside, at any moment: this one and that one become one. Nobody loses anything by it, and a
    /// match does not see it.
    pub fn join(&mut self, text: &str) {
        if let Some(own) = &mut self.shared.own {
            own.there = Some(text.into());
            return;
        }
        if self.is_scene || self.shared.stranger {
            return;
        }
        let shared = &mut self.shared;
        let there = Save::read(text, &[]);
        (self.there, self.given) = (Some(there.progress()), None);
        let before = News::count(&shared.save).0;
        shared.save.meet(there);
        shared.save.reach();
        if News::count(&shared.save).0 > before {
            shared.news = Some(if before == 0 { News::First } else { News::More });
        }
        self.changed();
    }

    /// What has to lie outside, once each time it has changed. None: it lies there, or there is nothing yet.
    pub fn progress(&mut self) -> Option<Progress> {
        let counts = !self.is_scene && !self.shared.stranger && self.shared.own.is_none();
        if !counts || !std::mem::take(&mut self.is_new) {
            return None;
        }
        let save = &self.shared.save;
        let now = save.progress();
        if [&self.there, &self.given].into_iter().flatten().any(|text| *text == now) {
            return None;
        }
        // What was handed out before the game was started anew may lie there.
        if self.there.is_none() && self.given.is_none() && now == Save::read("", &[]).progress() {
            return None;
        }
        self.given = Some(now);
        let (won, all) = News::count(save);
        let about = word!("progress.line", won = won, all = all);
        Some(Progress { text: save.sent(), seconds: save.seconds(), about })
    }

    /// What [`Game::progress`] gave last lies outside now.
    pub fn written(&mut self) {
        if self.shared.own.is_some() {
            return;
        }
        if let Some(given) = self.given.take().filter(|_| !self.shared.stranger) {
            self.there = Some(given);
            if !self.shared.save.outside {
                self.shared.save.outside = true;
                self.changed();
            }
        }
    }

    /// Whether what lies outside belongs to somebody else. Then nothing is joined or handed out until the game was
    /// started anew: from there on it is his.
    pub fn stranger(&mut self, is: bool) {
        if let Some(own) = &mut self.shared.own {
            own.stranger = is;
        } else if !self.is_scene && self.shared.stranger != is {
            self.shared.stranger = is;
            (self.there, self.given) = (None, None);
            self.changed();
        }
    }

    /// Whether that still holds.
    pub fn is_stranger(&self) -> bool {
        self.shared.own.as_ref().map_or(self.shared.stranger, |own| own.stranger)
    }

    /// Something outside has changed what the game knows of itself.
    fn changed(&mut self) {
        self.is_new = true;
        self.shared.came += 1;
        self.shared.stale = true;
        self.shared.output.save = Some(self.shared.save.to_string());
    }

    /// A tester plays, not a player: the shell knows that this copy came from TestFlight. No other shell ever says it.
    pub fn tester(&mut self) {
        if !self.is_scene {
            self.shared.tester = true;
            self.shared.stale = true;
        }
    }

    /// Seconds the shell needed for the last [`Game::frame`] that gave a picture: the game has no clock.
    pub fn took(&mut self, seconds: f64) {
        self.shared.took = Some(seconds);
    }

    /// Shows the weekly planet, wherever the game is. A match waits as it is, and none begins. Who is not connected is
    /// asked first: a yes gives `on`.
    pub fn week(&mut self) {
        if !self.is_scene {
            self.lead(Go::Week);
            if self.shared.service.is_some() && self.shared.save.settings.service != Some(true) {
                self.lead(Go::Connect(None));
            }
        }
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

    /// On the map, in its pause, the first galaxy won.
    fn paused(saved: &str, player: Player) -> Game {
        speak("en");
        let mut game = Game::new(Some(saved));
        game.input(Input::Service(Some((Service::GameCenter, player))));
        game.lead(Go::Map);
        settle(&mut game);
        tap(&mut game, word!("said.pause"));
        game
    }

    #[test]
    fn a_tap_asks_once_for_exactly_this_and_changes_nothing_else() {
        let mut game = paused("best 31 90\nbest 32 90\nbest 33 90\n", Player::Nobody);
        assert_eq!((game.asks().as_deref(), game.asks()), (Some("never"), None));
        let before = game.shared.save.to_string();
        tap(&mut game, "Achievements");
        assert_eq!((game.asks().as_deref(), game.asks()), (Some("on\nachievements"), None));
        let on = before.replace("service never", "service on");
        assert!(on != before && game.shared.save.to_string() == on);
        // Signed in by now.
        game.input(Input::Service(Some((Service::GameCenter, Player::Own))));
        settle(&mut game);
        let (before, picture) = (names(&game), game.picture().tones.clone());
        for (name, asked) in [("Leaderboards", "leaderboards"), ("Achievements", "achievements")] {
            tap(&mut game, name);
            assert_eq!((game.asks().as_deref(), game.asks()), (Some(asked), None));
        }
        assert_eq!(game.shared.save.to_string(), on);
        assert!(names(&game) == before && game.picture().tones.len() == picture.len());
        // Somebody else: nothing is opened.
        game.input(Input::Service(Some((Service::GameCenter, Player::Other))));
        settle(&mut game);
        assert!(game.said().ends_with("Somebody else is signed in\nThis progress is not theirs."));
        tap(&mut game, "Achievements");
        assert_eq!(game.asks(), None);
        // The device has nothing.
        game.input(Input::Service(None));
        settle(&mut game);
        assert_eq!(names(&game), ["Settings", "Guide", "Logbook", "Map"]);
    }

    #[test]
    fn before_a_yes_one_reads_what_goes_to_whom_and_the_policy_is_one_tap_away() {
        let read = |game: &mut Game, whom: &str| {
            let said = game.said();
            for part in
                [whom, "when you play", "achievements", "Others see your name", "end it in the settings"]
            {
                assert!(said.contains(part), "no {part}: {said}");
            }
            tap(game, "Privacy policy");
            assert_eq!((game.link(), game.asks()), (Some(settings::PRIVACY), None));
        };
        let mut game = paused("best 31 90\n", Player::Nobody);
        drop(game.asks());
        read(&mut game, "Apple");
        // Where the plate has no room the keys ask.
        let screen = game.shared.screen;
        game.input(Input::Screen(Screen { width: 1170, height: 1490, density: 2.0, covered: [0.0; 4] }));
        settle(&mut game);
        assert!(!game.said().contains("Apple"));
        tap(&mut game, "Achievements");
        read(&mut game, "Apple");
        tap(&mut game, "Back");
        game.input(Input::Screen(screen));
        settle(&mut game);
        // The switch asks too, each time.
        tap(&mut game, "Settings");
        tap(&mut game, "Game Center off");
        read(&mut game, "Apple");
        tap(&mut game, "Back");
        assert!(names(&game).contains(&"Game Center off".into()));
        tap(&mut game, "Game Center off");
        tap(&mut game, "Connect");
        assert_eq!(game.asks().as_deref(), Some("on"));
        assert!(names(&game).contains(&"Game Center on".into()));
        // From outside: asked unless it is on, and in either case the weekly planet stands there after it.
        for (saved, key, asks) in [("never", "Connect", Some("on")), ("off", "Back", None), ("on", "", None)]
        {
            let mut game = Game::new(Some(&format!("best 31 90\nservice {saved}\n")));
            game.input(Input::Service(Some((Service::PlayGames, Player::Nobody))));
            game.week();
            settle(&mut game);
            drop(game.asks());
            if !key.is_empty() {
                read(&mut game, "Google");
                tap(&mut game, key);
            }
            assert_eq!(game.asks().as_deref(), asks);
            assert!(game.said().contains("Weekly planet"), "{saved}: {}", game.said());
        }
    }

    #[test]
    fn switched_off_the_shell_hears_it_before_anything_else() {
        let mut game = paused("best 31 90\nservice on\n", Player::Own);
        assert_eq!(game.asks().as_deref(), Some("on"));
        tap(&mut game, "Settings");
        tap(&mut game, "Game Center on");
        assert_eq!(game.asks().as_deref(), Some("off"));
        let mut game = Game::new(Some(&game.shared.save.to_string()));
        assert_eq!(game.asks().as_deref(), Some("off"));
        settle(&mut game);
        assert_eq!(game.asks(), None);
        game.shared.anew();
        assert_eq!((game.asks().as_deref(), game.shared.save.settings.service), (Some("anew"), Some(false)));
    }

    #[test]
    fn a_scene_asks_nothing_and_the_ring_tells_only_once_and_only_if_nobody_has_tapped() {
        speak("en");
        let mut scene = Game::scene("feats-first").unwrap();
        scene.input(Input::Screen(Screen::default()));
        scene.input(Input::Service(None));
        settle(&mut scene);
        tap(&mut scene, "Achievements");
        assert_eq!(scene.asks(), None);
        let won = |saved: &str, service, id: u32| {
            let mut shared = Shared::new(Some(saved));
            shared.service = service;
            let mut level = match_::find(&shared.levels, id).unwrap().clone();
            level.first.winner = Some(match_::PLAYER);
            shared.save.playing = Some(match_::Match::start(&level));
            let before = shared.save.heard.contains("service");
            play::ending::Ending::of(&mut shared).unwrap();
            (before, shared.save.heard.contains("service"))
        };
        let center = Some((Service::GameCenter, Player::Nobody));
        assert_eq!(won("best 31 90\nbest 32 90\n", center, 33), (false, true));
        assert_eq!(won("best 31 90\nbest 32 90\n", None, 33), (false, false));
        assert_eq!(won("service off\nbest 31 90\nbest 32 90\n", center, 33), (false, false));
        assert_eq!(won("best 31 90\n", center, 32), (false, false));
    }
}
