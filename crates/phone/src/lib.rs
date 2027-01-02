//! The border to the phone apps: numbers in, numbers out, no generated glue. What both phones need
//! stands here, the calls of one system in a file of its own. All calls come from one thread, but for a song:
//! another thread may ask for one, with a text of its own.

mod android;
mod ios;

use std::cell::RefCell;
use std::time::Instant;

use game::{Game, Input, Output, Player, Service};

struct Shell {
    game: Game,
    output: Output,
    rgba: Vec<u8>,
}

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
    /// Text crosses here, in both directions.
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SONG: RefCell<Vec<i16>> = const { RefCell::new(Vec::new()) };
}

fn with<T: Default>(work: impl FnOnce(&mut Shell) -> T) -> T {
    SHELL.with_borrow_mut(|shell| shell.as_mut().map(work).unwrap_or_default())
}

fn input(input: Input) {
    with(|shell| shell.game.input(input));
}

fn text() -> String {
    TEXT.with_borrow(|buffer| String::from_utf8_lossy(buffer).into_owned())
}

/// Makes the song named in the buffer. An unknown name makes none, and gives the room of the last one back.
fn song() {
    SONG.set(music::named(&text()).unwrap_or_default());
}

fn begin(game: Game) {
    SHELL.set(Some(Shell { game, output: Output::default(), rgba: Vec::new() }));
}

/// The languages of the system: the game speaks the first in the buffer that it knows, `uk-UA,en`, until the player
/// chooses another one.
fn language() {
    SHELL.with_borrow_mut(|shell| match shell {
        Some(shell) => shell.game.speak(&text()),
        None => game::speak(&text()),
    });
}

/// Starts the game with the saved text in the buffer.
fn start() {
    let saved = text();
    begin(Game::new((!saved.is_empty()).then_some(&saved)));
}

/// Starts with the scene named in the buffer. False if there is none.
fn start_scene() -> bool {
    Game::scene(&text()).map(begin).is_some()
}

fn pointer(kind: i32, id: u32, x: f32, y: f32) {
    input(match kind {
        0 => Input::Press { id, x, y },
        1 => Input::Move { id, x, y },
        2 => Input::Release { id, x, y },
        _ => Input::Cancel { id },
    });
}

/// Goes on by some seconds. True if there is a new picture.
fn frame(seconds: f64) -> bool {
    with(|shell| {
        let start = Instant::now();
        shell.output = shell.game.frame(seconds);
        if shell.output.fresh {
            shell.game.picture().rgba(&mut shell.rgba);
            shell.game.took(start.elapsed().as_secs_f64());
        }
        shell.output.fresh
    })
}

/// The address to open: `Game::link`. Empty: none.
fn link() -> String {
    with(|shell| shell.game.link().unwrap_or_default().into())
}

/// What the device has: 0 nothing, 1 Game Center, 2 Play Games. Who is signed in there: 0 nobody, 1 whose progress this is,
/// 2 somebody else.
fn service(kind: i32, player: i32) {
    let player = match player {
        1 => Player::Own,
        2 => Player::Other,
        _ => Player::Nobody,
    };
    input(Input::Service(match kind {
        1 => Some((Service::GameCenter, player)),
        2 => Some((Service::PlayGames, player)),
        _ => None,
    }));
}

/// What to do with it: `Game::asks`. Empty: nothing.
fn asks() -> String {
    with(|shell| shell.game.asks().unwrap_or_default())
}

/// All that was achieved: `Output::achieved`. Empty: nothing new.
fn achieved() -> String {
    with(|shell| shell.output.achieved.take().unwrap_or_default())
}

/// The time before each frame, seconds since 1970.
fn time(seconds: f64) {
    with(|shell| shell.game.time(seconds));
}

/// Shows the weekly planet: `Game::week`.
fn week() {
    with(|shell| shell.game.week());
}

/// Joins the save from outside that lies in the buffer: `Game::join`.
fn join() {
    with(|shell| shell.game.join(&text()));
}

/// `Game::progress`: the seconds, the line about it, then the text. Empty: nothing to write.
fn progress() -> String {
    let told = |game::Progress { seconds, about, text }| format!("{seconds}\n{about}\n{text}");
    with(|shell| shell.game.progress().map(told).unwrap_or_default())
}

/// `Game::written`.
fn written() {
    with(|shell| shell.game.written());
}

/// `Game::stranger`.
fn stranger(is: bool) {
    with(|shell| shell.game.stranger(is));
}

/// What can be pressed, one a line: `Control::line`.
fn controls() -> String {
    with(|shell| shell.game.controls().iter().map(game::Control::line).collect::<Vec<_>>().join("\n"))
}

/// The text to store. Empty: nothing new.
fn save() -> String {
    with(|shell| shell.output.save.take().unwrap_or_default())
}
