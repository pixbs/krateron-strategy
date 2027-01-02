// The game in Rust, for shell/ios. Written by hand; the other side is src/ios.rs.
// All calls come from the main thread, but for a song. A pointer is valid until the next call.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#pragma clang assume_nonnull begin

/// Makes room for `length` bytes of text, for `game_start`, `game_start_scene` and `game_join`.
uint8_t *game_text(size_t length);
/// Bytes of the text that waits, after a call that gives text.
size_t game_text_length(void);

/// The languages of the system, before the start: "uk-UA,en". The game speaks the first that it knows, until the player
/// chooses another one.
void game_language(void);
/// Three lines about the game: the language it speaks now, its name and what it is.
const uint8_t *game_about(void);
/// Starts the game with the saved text.
void game_start(void);
/// Starts with the scene of this name. False if there is none.
bool game_start_scene(void);

/// Pixels, and what the device covers in points.
void game_screen(uint32_t width, uint32_t height, float density, float top, float right, float bottom, float left);
/// Kind: 0 press, 1 move, 2 release, 3 cancel. Places in pixels.
void game_pointer(int32_t kind, uint32_t id, float x, float y);
void game_still(bool on);
void game_away(bool on);

/// Goes on by some seconds. True if there is a new picture.
bool game_frame(double seconds);
/// Four bytes for each pixel: red, green, blue, 255.
const uint8_t *game_picture(void);
size_t game_picture_width(void);
size_t game_picture_height(void);
/// Screen pixels for each pixel of the picture.
uint32_t game_scale(void);

/// Seconds until the next frame, below 0 if only an input wakes the game.
double game_next(void);
/// Strength of a tap of the motor, 1 to 3. 0: none.
uint32_t game_tap(void);
/// The sounds to start, one a line: a name, and "half" behind it if it is half as loud.
const uint8_t *game_sounds(void);
/// The song that sounds now, its name and its length in seconds: "thaw 144". Length 0: no music.
const uint8_t *game_music(void);
/// Makes the song whose name lies in `game_text`: 16 bit, 32,000 samples a second, left and right in turn, one round
/// long. It takes a moment and touches nothing of the game: another thread may call it, with a `game_text` of its own.
/// The samples are that thread's, until it asks for another song or ends. An unknown name makes none and frees them.
const int16_t *game_song(void);
/// Samples of the song, those of both sides counted.
size_t game_song_length(void);
/// The text to store. Length 0: nothing new.
const uint8_t *game_save(void);

/// The address to open in the browser of the system. Length 0: none.
const uint8_t *game_link(void);

/// The time before each frame, seconds since 1970.
void game_time(double seconds);
/// What the device has for achievements and leaderboards, as soon as it is known and when it changes. Kind: 0 nothing, as
/// at the start, 1 Game Center, 2 Play Games. Player: 0 nobody is signed in, 1 whose progress this is, 2 somebody else.
void game_service(int32_t kind, int32_t player);
/// What to do with it, one a line, after the start and after each frame. Length 0: nothing, as always in a scene.
/// First how the switch stands: "never" before the first tap, "on" or "off", and again when it changes. Only "on" lets the
/// app connect. "anew": the game was started anew, what the app keeps about the player goes. "achievements" and
/// "leaderboards": open them, "leaderboard-week": that of the weekly planet. "week 114 1804402800": a try on it has ended, its
/// score, and the second since 1970 in which that stops counting. It comes once, whatever the switch says.
const uint8_t *game_asks(void);
/// All that was achieved, after each frame, or it is lost. One a line with how far it is, "planets21 14", then
/// "score 1312". Sent twice it changes nothing. Length 0: nothing new.
const uint8_t *game_achieved(void);
/// Shows the weekly planet, wherever the game is: somebody came from outside for it. A match waits as it is, none begins.
/// Who is not connected is asked first what the first tap on a key says: "on" follows only after a yes.
void game_week(void);

/// One progress on all devices of a player. Outside lies one text that all of them share. Always in this order: read it,
/// `game_join`, then `game_progress`, write that, `game_written`. In a scene nothing is joined or written.
/// Joins the save from outside whose text lies in `game_text`, at any moment. Nobody loses anything, a match sees nothing.
void game_join(void);
/// What has to lie outside, once each time it has changed: the seconds played, a line about it for people, "9 of 21
/// planets", and from the third line on the text. Length 0: it lies there already, or there is nothing yet.
const uint8_t *game_progress(void);
/// The last `game_progress` lies outside now. Only for what was really written: from then on a new start holds for all
/// devices. The frame after it, and after a `game_join`, has a `game_save`.
void game_written(void);
/// Whether what lies outside belongs to somebody else, after each start and when it changes. Then nothing is joined or
/// written until the game was started anew, "anew" in `game_asks`: from there on it is theirs.
void game_stranger(bool is);
/// Whether that still holds. False again as soon as the game was started anew.
bool game_is_stranger(void);

/// A tester plays: the app came from TestFlight. After a start, at any moment. Never called in any other case, for then
/// the game is the one everybody gets. In a scene it does nothing.
void game_tester(void);

/// What can be pressed, one a line: left, top, width, height in pixels of the picture, 0 off, 1 on or 2 a link,
/// the language of the name, name.
const uint8_t *game_controls(void);
/// The control in this line is pressed.
void game_control(size_t line);
/// What a screen reader says of this moment, one thing a line.
const uint8_t *game_said(void);

#pragma clang assume_nonnull end
