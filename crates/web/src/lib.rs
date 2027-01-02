//! The border to JavaScript: numbers in, numbers out, no generated glue. `shell/web/shell.js` is
//! the other side. Text crosses in a buffer that [`text`] makes room in.
#![allow(unsafe_code)]

use std::cell::RefCell;

use game::{Game, Input, Key, Output, Screen};

struct Shell {
    game: Game,
    output: Output,
    rgba: Vec<u8>,
}

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SONG: RefCell<Vec<i16>> = const { RefCell::new(Vec::new()) };
}

fn with<T: Default>(work: impl FnOnce(&mut Shell) -> T) -> T {
    SHELL.with_borrow_mut(|shell| shell.as_mut().map(work).unwrap_or_default())
}

fn input(input: Input) {
    with(|shell| shell.game.input(input));
}

fn hand_over(text: String) -> *const u8 {
    TEXT.with_borrow_mut(|buffer| {
        *buffer = text.into_bytes();
        buffer.as_ptr()
    })
}

/// Makes room for `length` bytes of text and says where.
#[unsafe(no_mangle)]
pub extern "C" fn text(length: usize) -> *mut u8 {
    TEXT.with_borrow_mut(|buffer| {
        *buffer = vec![0; length];
        buffer.as_mut_ptr()
    })
}

/// Bytes of the text that waits in the buffer.
#[unsafe(no_mangle)]
pub extern "C" fn text_length() -> usize {
    TEXT.with_borrow(Vec::len)
}

/// Makes the song named in the buffer: 16 bit, 32,000 samples a second, left and right in turn, one round long. It takes
/// a moment and touches nothing of the game, so a worker with a program of its own may call it. An unknown name makes
/// none, and gives the room of the last one back.
#[unsafe(no_mangle)]
pub extern "C" fn song() -> *const i16 {
    let name = TEXT.with_borrow(|buffer| String::from_utf8_lossy(buffer).into_owned());
    SONG.with_borrow_mut(|song| {
        *song = music::named(&name).unwrap_or_default();
        song.as_ptr()
    })
}

/// Samples of the song, those of both sides counted.
#[unsafe(no_mangle)]
pub extern "C" fn song_length() -> usize {
    SONG.with_borrow(Vec::len)
}

/// The languages of the system: the game speaks the first in the buffer that it knows, `uk-UA,en`, until the player
/// chooses another one. `only`, before the start: whatever he has chosen.
#[unsafe(no_mangle)]
pub extern "C" fn language(only: bool) {
    let wanted = TEXT.with_borrow(|buffer| String::from_utf8_lossy(buffer).into_owned());
    SHELL.with_borrow_mut(|shell| match shell {
        Some(shell) => shell.game.speak(&wanted),
        None if only => game::speak_only(&wanted),
        None => game::speak(&wanted),
    });
}

/// Three lines about the game: its language, its name and what it is.
#[unsafe(no_mangle)]
pub extern "C" fn about() -> *const u8 {
    hand_over(game::about().join("\n"))
}

/// Starts the game with the saved text in the buffer.
#[unsafe(no_mangle)]
pub extern "C" fn start() {
    let saved = TEXT.with_borrow(|buffer| String::from_utf8_lossy(buffer).into_owned());
    let game = Game::new((!saved.is_empty()).then_some(&saved));
    SHELL.set(Some(Shell { game, output: Output::default(), rgba: Vec::new() }));
}

/// Starts with the scene named in the buffer. False if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn start_scene() -> bool {
    let name = TEXT.with_borrow(|buffer| String::from_utf8_lossy(buffer).into_owned());
    let Some(game) = Game::scene(&name) else { return false };
    SHELL.set(Some(Shell { game, output: Output::default(), rgba: Vec::new() }));
    true
}

thread_local! {
    /// SKETCH: the screens that were left, each as it was.
    static LEFT: RefCell<[Option<Shell>; 5]> = const { RefCell::new([const { None }; 5]) };
    static HERE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// SKETCH: one of the five screens, as it was left or from its start.
#[unsafe(no_mangle)]
pub extern "C" fn sketch(which: usize, anew: bool) {
    Game::switch(2, which == 0);
    let before = SHELL.take();
    LEFT.with_borrow_mut(|left| {
        left[HERE.replace(which)] = before;
        let kept = left[which].take().filter(|_| !anew);
        let new = || Game::sketch(which).map(|game| Shell { game, output: Output::default(), rgba: Vec::new() });
        SHELL.set(kept.or_else(new));
    });
}

/// SKETCH: 0 a free ball, 1 the camera follows a rival.
#[unsafe(no_mangle)]
pub extern "C" fn switch(which: usize, on: bool) {
    Game::switch(which, on);
}

#[unsafe(no_mangle)]
pub extern "C" fn slide(right: f32, down: f32) {
    input(Input::Slide { right, down });
}

#[unsafe(no_mangle)]
pub extern "C" fn screen(
    width: u32,
    height: u32,
    density: f32,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    input(Input::Screen(Screen { width, height, density, covered: [top, right, bottom, left] }));
}

#[unsafe(no_mangle)]
pub extern "C" fn pointer(kind: u32, id: u32, x: f32, y: f32) {
    input(match kind {
        0 => Input::Press { id, x, y },
        1 => Input::Move { id, x, y },
        2 => Input::Release { id, x, y },
        3 => Input::Cancel { id },
        _ => Input::Hover { x, y },
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn wheel(x: f32, y: f32, notches: f32) {
    input(Input::Wheel { x, y, notches });
}

#[unsafe(no_mangle)]
pub extern "C" fn key(number: u32) {
    let keys = [
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::Accept,
        Key::Back,
        Key::Undo,
        Key::Next,
        Key::End,
        Key::Whole,
        Key::Hard,
    ];
    if let Some(key) = keys.get(number as usize) {
        input(Input::Key(*key));
    }
}

/// Enter is let go, or the keyboard has left the picture.
#[unsafe(no_mangle)]
pub extern "C" fn key_up() {
    input(Input::KeyUp);
}

#[unsafe(no_mangle)]
pub extern "C" fn still(on: bool) {
    input(Input::Still(on));
}

#[unsafe(no_mangle)]
pub extern "C" fn away(on: bool) {
    input(Input::Away(on));
}

/// The time before each frame, seconds since 1970.
#[unsafe(no_mangle)]
pub extern "C" fn time(seconds: f64) {
    with(|shell| shell.game.time(seconds));
}

/// Goes on by some seconds. True if there is a new picture.
#[unsafe(no_mangle)]
pub extern "C" fn frame(seconds: f64) -> bool {
    with(|shell| {
        shell.output = shell.game.frame(seconds);
        if shell.output.fresh {
            shell.game.picture().rgba(&mut shell.rgba);
        }
        shell.output.fresh
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn picture() -> *const u8 {
    SHELL.with_borrow(|shell| shell.as_ref().map_or(std::ptr::null(), |shell| shell.rgba.as_ptr()))
}

#[unsafe(no_mangle)]
pub extern "C" fn picture_width() -> usize {
    with(|shell| shell.game.picture().width)
}

#[unsafe(no_mangle)]
pub extern "C" fn picture_height() -> usize {
    with(|shell| shell.game.picture().height)
}

#[unsafe(no_mangle)]
pub extern "C" fn scale() -> u32 {
    with(|shell| shell.game.scale())
}

/// Seconds until the next frame, below 0 if only an input wakes the game.
#[unsafe(no_mangle)]
pub extern "C" fn next() -> f64 {
    with(|shell| shell.output.next.unwrap_or(-1.0))
}

#[unsafe(no_mangle)]
pub extern "C" fn tap() -> u32 {
    with(|shell| shell.output.tap.take().map_or(0, u32::from))
}

/// The sounds to start: `Output::sound_text`.
#[unsafe(no_mangle)]
pub extern "C" fn sounds() -> *const u8 {
    hand_over(with(|shell| shell.output.sound_text()))
}

/// The song that sounds now: `Output::song_text`. Length 0: no music.
#[unsafe(no_mangle)]
pub extern "C" fn music() -> *const u8 {
    hand_over(with(|shell| shell.output.song_text()))
}

/// The text to store. Length 0: nothing new.
#[unsafe(no_mangle)]
pub extern "C" fn save() -> *const u8 {
    hand_over(with(|shell| shell.output.save.take().unwrap_or_default()))
}

/// The address to open after this input: `Game::link`. Length 0: none.
#[unsafe(no_mangle)]
pub extern "C" fn link() -> *const u8 {
    hand_over(with(|shell| shell.game.link().unwrap_or_default().into()))
}

/// What can be pressed, one a line: `Control::line`.
#[unsafe(no_mangle)]
pub extern "C" fn controls() -> *const u8 {
    hand_over(with(|shell| {
        shell.game.controls().iter().map(game::Control::line).collect::<Vec<_>>().join("\n")
    }))
}

/// The control in this line of [`controls`] is pressed.
#[unsafe(no_mangle)]
pub extern "C" fn control(line: usize) {
    input(Input::Control(line));
}

/// What a screen reader says of this moment, one thing a line.
#[unsafe(no_mangle)]
pub extern "C" fn said() -> *const u8 {
    hand_over(with(|shell| shell.game.said()))
}
