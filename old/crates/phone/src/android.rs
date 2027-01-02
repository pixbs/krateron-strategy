//! The calls of `shell/android/src/main/kotlin/co/dimm/krateron/Game.kt`, through JNI.
#![allow(unsafe_code)]

use std::ffi::c_void;

use game::{Input, Key, Screen};

use crate::{SONG, TEXT, input, with};

/// `JNIEnv *`: a pointer to the table of functions of the Java machine.
type Env = *const *const *const c_void;
type Object = *mut c_void;
type NewDirectByteBuffer = extern "system" fn(Env, *mut c_void, i64) -> Object;
/// Its place in the table, from the JNI specification.
const NEW_DIRECT_BYTE_BUFFER: usize = 229;

/// Lets Kotlin read and write the bytes of these values in place. It is done with them before the next call.
fn lend<T>(env: Env, values: &mut [T]) -> Object {
    // SAFETY: the machine hands in `env`, and its table has this function at this place.
    let lend = unsafe {
        std::mem::transmute::<*const c_void, NewDirectByteBuffer>(*(*env).add(NEW_DIRECT_BYTE_BUFFER))
    };
    lend(env, values.as_mut_ptr().cast(), size_of_val(values) as i64)
}

fn lend_text(env: Env, text: Vec<u8>) -> Object {
    TEXT.with_borrow_mut(|buffer| {
        *buffer = text;
        lend(env, buffer)
    })
}

/// Makes room for `length` bytes of text.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_text(env: Env, _: Object, length: i32) -> Object {
    lend_text(env, vec![0; length as usize])
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_language(_: Env, _: Object) {
    crate::language();
}

/// Three lines about the game: its language, its name and what it is.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_about(env: Env, _: Object) -> Object {
    lend_text(env, game::about().join("\n").into_bytes())
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_start(_: Env, _: Object) {
    crate::start();
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_startScene(_: Env, _: Object) -> bool {
    crate::start_scene()
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_screen(
    _: Env,
    _: Object,
    width: i32,
    height: i32,
    density: f32,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    let (width, height) = (width as u32, height as u32);
    input(Input::Screen(Screen { width, height, density, covered: [top, right, bottom, left] }));
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_pointer(_: Env, _: Object, kind: i32, id: i32, x: f32, y: f32) {
    crate::pointer(kind, id as u32, x, y);
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_back(_: Env, _: Object) -> bool {
    let goes = with(|shell| shell.game.goes_back());
    input(Input::Key(Key::Back));
    goes
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_still(_: Env, _: Object, on: bool) {
    input(Input::Still(on));
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_away(_: Env, _: Object, on: bool) {
    input(Input::Away(on));
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_frame(_: Env, _: Object, seconds: f64) -> bool {
    crate::frame(seconds)
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_picture(env: Env, _: Object) -> Object {
    crate::SHELL.with_borrow_mut(|shell| match shell {
        Some(shell) => lend(env, &mut shell.rgba),
        None => std::ptr::null_mut(),
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_pictureWidth(_: Env, _: Object) -> i32 {
    with(|shell| shell.game.picture().width as i32)
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_pictureHeight(_: Env, _: Object) -> i32 {
    with(|shell| shell.game.picture().height as i32)
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_scale(_: Env, _: Object) -> i32 {
    with(|shell| shell.game.scale() as i32)
}

/// Seconds until the next frame, below 0 if only an input wakes the game.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_next(_: Env, _: Object) -> f64 {
    with(|shell| shell.output.next.unwrap_or(-1.0))
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_tap(_: Env, _: Object) -> i32 {
    with(|shell| shell.output.tap.take().map_or(0, i32::from))
}

/// The sounds to start: `Output::sound_text`.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_sounds(env: Env, _: Object) -> Object {
    lend_text(env, with(|shell| shell.output.sound_text()).into_bytes())
}

/// The song that sounds now: `Output::song_text`.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_music(env: Env, _: Object) -> Object {
    lend_text(env, with(|shell| shell.output.song_text()).into_bytes())
}

/// Makes the song named in the text: 16 bit in the order of the machine, 32,000 samples a second, left and right in turn,
/// one round long. It takes a moment and touches nothing of the game: another thread may call it, with a text of its own.
/// The samples are that thread's, until it asks for another song or ends. An unknown name makes none and frees them.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_song(env: Env, _: Object) -> Object {
    crate::song();
    SONG.with_borrow_mut(|song| lend(env, song))
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_save(env: Env, _: Object) -> Object {
    lend_text(env, crate::save().into_bytes())
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_link(env: Env, _: Object) -> Object {
    lend_text(env, crate::link().into_bytes())
}

/// The time before each frame, seconds since 1970.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_time(_: Env, _: Object, seconds: f64) {
    crate::time(seconds);
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_service(_: Env, _: Object, kind: i32, player: i32) {
    crate::service(kind, player);
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_asks(env: Env, _: Object) -> Object {
    lend_text(env, crate::asks().into_bytes())
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_achieved(env: Env, _: Object) -> Object {
    lend_text(env, crate::achieved().into_bytes())
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_week(_: Env, _: Object) {
    crate::week();
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_join(_: Env, _: Object) {
    crate::join();
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_progress(env: Env, _: Object) -> Object {
    lend_text(env, crate::progress().into_bytes())
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_written(_: Env, _: Object) {
    crate::written();
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_stranger(_: Env, _: Object, is: bool) {
    crate::stranger(is);
}

#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_controls(env: Env, _: Object) -> Object {
    lend_text(env, crate::controls().into_bytes())
}

/// The control in this line is pressed.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_control(_: Env, _: Object, line: i32) {
    input(Input::Control(line as usize));
}

/// What a screen reader says of this moment, one thing a line.
#[unsafe(no_mangle)]
extern "system" fn Java_co_dimm_krateron_Game_said(env: Env, _: Object) -> Object {
    lend_text(env, with(|shell| shell.game.said()).into_bytes())
}
