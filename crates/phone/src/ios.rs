//! The calls of `crates/phone/phone.h`, for `shell/ios`.
#![allow(unsafe_code)]

use game::{Input, Screen};

use crate::{SONG, TEXT, input, with};

fn hand_over(text: String) -> *const u8 {
    TEXT.with_borrow_mut(|buffer| {
        *buffer = text.into_bytes();
        buffer.as_ptr()
    })
}

#[unsafe(no_mangle)]
extern "C" fn game_text(length: usize) -> *mut u8 {
    TEXT.with_borrow_mut(|buffer| {
        *buffer = vec![0; length];
        buffer.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
extern "C" fn game_text_length() -> usize {
    TEXT.with_borrow(Vec::len)
}

#[unsafe(no_mangle)]
extern "C" fn game_language() {
    crate::language();
}

#[unsafe(no_mangle)]
extern "C" fn game_about() -> *const u8 {
    hand_over(game::about().join("\n"))
}

#[unsafe(no_mangle)]
extern "C" fn game_start() {
    crate::start();
}

#[unsafe(no_mangle)]
extern "C" fn game_start_scene() -> bool {
    crate::start_scene()
}

#[unsafe(no_mangle)]
extern "C" fn game_screen(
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
extern "C" fn game_pointer(kind: i32, id: u32, x: f32, y: f32) {
    crate::pointer(kind, id, x, y);
}

#[unsafe(no_mangle)]
extern "C" fn game_still(on: bool) {
    input(Input::Still(on));
}

#[unsafe(no_mangle)]
extern "C" fn game_away(on: bool) {
    input(Input::Away(on));
}

#[unsafe(no_mangle)]
extern "C" fn game_frame(seconds: f64) -> bool {
    crate::frame(seconds)
}

#[unsafe(no_mangle)]
extern "C" fn game_picture() -> *const u8 {
    crate::SHELL.with_borrow(|shell| shell.as_ref().map_or(std::ptr::null(), |shell| shell.rgba.as_ptr()))
}

#[unsafe(no_mangle)]
extern "C" fn game_picture_width() -> usize {
    with(|shell| shell.game.picture().width)
}

#[unsafe(no_mangle)]
extern "C" fn game_picture_height() -> usize {
    with(|shell| shell.game.picture().height)
}

#[unsafe(no_mangle)]
extern "C" fn game_scale() -> u32 {
    with(|shell| shell.game.scale())
}

#[unsafe(no_mangle)]
extern "C" fn game_next() -> f64 {
    with(|shell| shell.output.next.unwrap_or(-1.0))
}

#[unsafe(no_mangle)]
extern "C" fn game_tap() -> u32 {
    with(|shell| shell.output.tap.take().map_or(0, u32::from))
}

#[unsafe(no_mangle)]
extern "C" fn game_sounds() -> *const u8 {
    hand_over(with(|shell| shell.output.sound_text()))
}

#[unsafe(no_mangle)]
extern "C" fn game_music() -> *const u8 {
    hand_over(with(|shell| shell.output.song_text()))
}

#[unsafe(no_mangle)]
extern "C" fn game_song() -> *const i16 {
    crate::song();
    SONG.with_borrow(|song| song.as_ptr())
}

#[unsafe(no_mangle)]
extern "C" fn game_song_length() -> usize {
    SONG.with_borrow(Vec::len)
}

#[unsafe(no_mangle)]
extern "C" fn game_save() -> *const u8 {
    hand_over(crate::save())
}

#[unsafe(no_mangle)]
extern "C" fn game_link() -> *const u8 {
    hand_over(crate::link())
}

#[unsafe(no_mangle)]
extern "C" fn game_time(seconds: f64) {
    crate::time(seconds);
}

#[unsafe(no_mangle)]
extern "C" fn game_service(kind: i32, player: i32) {
    crate::service(kind, player);
}

#[unsafe(no_mangle)]
extern "C" fn game_asks() -> *const u8 {
    hand_over(crate::asks())
}

#[unsafe(no_mangle)]
extern "C" fn game_achieved() -> *const u8 {
    hand_over(crate::achieved())
}

#[unsafe(no_mangle)]
extern "C" fn game_week() {
    crate::week();
}

#[unsafe(no_mangle)]
extern "C" fn game_join() {
    crate::join();
}

#[unsafe(no_mangle)]
extern "C" fn game_progress() -> *const u8 {
    hand_over(crate::progress())
}

#[unsafe(no_mangle)]
extern "C" fn game_written() {
    crate::written();
}

#[unsafe(no_mangle)]
extern "C" fn game_stranger(is: bool) {
    crate::stranger(is);
}

#[unsafe(no_mangle)]
extern "C" fn game_is_stranger() -> bool {
    with(|shell| shell.game.is_stranger())
}

#[unsafe(no_mangle)]
extern "C" fn game_tester() {
    with(|shell| shell.game.tester());
}

#[unsafe(no_mangle)]
extern "C" fn game_controls() -> *const u8 {
    hand_over(crate::controls())
}

#[unsafe(no_mangle)]
extern "C" fn game_control(line: usize) {
    input(Input::Control(line));
}

#[unsafe(no_mangle)]
extern "C" fn game_said() -> *const u8 {
    hand_over(with(|shell| shell.game.said()))
}
