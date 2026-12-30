//! The whole game without a platform. A shell hands touches and time in and gets a picture,
//! sounds and a text to keep. The web page, the phone apps, the tests and `cargo x look` are all
//! such shells, so what works in one works in all.

mod ball;
mod controls;
#[cfg(test)]
mod crowd;
mod free;
mod guide;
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
mod shown;
pub mod sound;
mod space;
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
pub use words::{about, languages, speak, speak_long};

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
    /// Seconds until the game wants the next frame. None: not before the next input.
    pub next: Option<f64>,
}

pub struct Game {
    shared: Shared,
    place: Box<dyn Place>,
    /// How it was opened. None: a scene.
    at: Option<Go>,
    /// Where the guide was opened, as long as it is.
    waits: Option<(Option<Go>, Box<dyn Place>)>,
    picture: Picture,
    /// Pictures that had a sound.
    heard: usize,
    /// A match has the screen, or the guide that was opened from it.
    in_match: bool,
    song: Song,
}

impl Game {
    /// `saved` is the last text of [`Output::save`]. What cannot be read counts as nothing.
    pub fn new(saved: Option<&str>) -> Self {
        let shared = Shared::new(saved);
        let start = title::start(&shared);
        let place = place::open(start, &shared);
        Self { at: Some(start), ..Self::at(shared, place, start == Go::Left) }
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
        let mut new = Self { shared, place, at: None, waits: None, picture, heard: 0, in_match, song };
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
        match input {
            Input::Control(index) => self.place.press(&mut self.shared, index),
            _ => self.place.input(&mut self.shared, input),
        }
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
        output.song = self.song();
        output.fresh = frame.fresh;
        output.next = if self.shared.stale { Some(0.0) } else { frame.next };
        output
    }

    /// To another place.
    fn lead(&mut self, go: Go) {
        self.shared.last = match go {
            Go::Play { level, .. } => Some(level),
            _ => self.shared.save.playing.as_ref().map(|game| game.level()).or(self.shared.last),
        };
        let waits = self.waits.take().filter(|_| go == Go::Back);
        self.in_match = match go {
            Go::Play { .. } | Go::Left => true,
            Go::Guide(_) => self.in_match,
            _ => self.in_match && waits.is_some(),
        };
        let (at, next) = waits.unwrap_or_else(|| (Some(go), place::open(go, &self.shared)));
        let before = (std::mem::replace(&mut self.at, at), std::mem::replace(&mut self.place, next));
        self.waits = matches!(go, Go::Guide(_)).then_some(before);
        self.shared.stale = true;
    }

    /// The system speaks another language now: [`speak`]. What stands there is opened anew, for it keeps words of the
    /// old one. A match goes on from its last command.
    pub fn speak(&mut self, wanted: &str) {
        if speak(wanted) {
            self.open_anew();
        }
    }

    fn open_anew(&mut self) {
        let again = |at: &mut Option<Go>, place: &mut Box<dyn Place>, shared: &Shared| {
            let go = match at.take() {
                None => return,
                Some(Go::Play { .. } | Go::Left) if shared.save.playing.is_some() => Go::Left,
                Some(Go::Play { .. } | Go::Left | Go::Back) => Go::Map,
                Some(other) => other,
            };
            *place = place::open(go, shared);
            *at = Some(go);
        };
        again(&mut self.at, &mut self.place, &self.shared);
        if let Some((at, place)) = &mut self.waits {
            again(at, place, &self.shared);
        }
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

    #[test]
    fn a_match_goes_on_in_another_language() {
        let mut game = Game::new(None);
        game.lead(Go::Play { level: 31, hard: false });
        game.frame(0.1);
        game.shared.save.playing.as_mut().unwrap().send(Command::End).unwrap();
        game.lead(Go::Guide(None));
        let saved = game.shared.save.to_string();
        game.open_anew();
        assert_eq!((game.at, game.waits.as_ref().unwrap().0), (Some(Go::Guide(None)), Some(Go::Left)));
        game.lead(Go::Back);
        game.frame(0.1);
        assert_eq!((game.at, game.shared.save.to_string()), (Some(Go::Left), saved));

        // It is won and no longer kept: there is nothing to go on with.
        game.shared.save.playing = None;
        game.open_anew();
        assert_eq!(game.at, Some(Go::Map));
    }
}
