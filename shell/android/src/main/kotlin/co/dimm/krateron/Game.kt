package co.dimm.krateron

import java.nio.ByteBuffer

/** The game in Rust. The other side is crates/phone/src/android.rs. A buffer is valid until the next call. */
object Game {
    init {
        System.loadLibrary("phone")
    }

    /** Room for [length] bytes of text, for [language], [start], [startScene] and [join]. */
    external fun text(length: Int): ByteBuffer

    /** The languages of the system are written, `uk-UA,en`: the game speaks the first that it knows, until the player
     *  chooses another one. */
    external fun language()

    /** Three lines about the game: its language, its name and what it is. */
    external fun about(): ByteBuffer
    external fun start()
    external fun startScene(): Boolean

    /** Pixels, and what the device covers in points. */
    external fun screen(width: Int, height: Int, density: Float, top: Float, right: Float, bottom: Float, left: Float)

    /** Kind: 0 press, 1 move, 2 release, 3 cancel. */
    external fun pointer(kind: Int, id: Int, x: Float, y: Float)

    /** False if the game has no use for it. */
    external fun back(): Boolean
    external fun still(on: Boolean)
    external fun away(on: Boolean)

    /** True if there is a new picture. */
    external fun frame(seconds: Double): Boolean
    external fun picture(): ByteBuffer
    external fun pictureWidth(): Int
    external fun pictureHeight(): Int
    external fun scale(): Int

    /** Seconds until the next frame, below 0 if only an input wakes the game. */
    external fun next(): Double
    external fun tap(): Int
    external fun sounds(): ByteBuffer

    /** The song that sounds now, its name and its length in seconds: `thaw 144`. Empty: no music. */
    external fun music(): ByteBuffer

    /** Makes the song whose name was written: 16 bit, 32,000 samples a second, left and right in turn, one round long.
     *  It takes a moment. Another thread may call it, with a text of its own. The samples last as long as that thread. */
    external fun song(): ByteBuffer
    external fun save(): ByteBuffer

    /** The address to open in the browser of the system. Empty: none. */
    external fun link(): ByteBuffer

    /** The time before each frame, seconds since 1970. */
    external fun time(seconds: Double)

    /** What the device has for achievements and leaderboards, as soon as it is known and when it changes. Kind: 0 nothing,
     *  as at the start, 1 Game Center, 2 Play Games. Player: 0 nobody is signed in, 1 whose progress this is, 2 somebody
     *  else. */
    external fun service(kind: Int, player: Int)

    /** What to do with it, one a line, after the start and after each frame. Empty: nothing, as always in a scene. First how
     *  the switch stands: `never` before the first tap, `on` or `off`, and again when it changes. Only `on` lets the app
     *  connect. `anew`: the game was started anew, what the app keeps about the player goes. `achievements` and
     *  `leaderboards`: open them, `leaderboard-week`: that of the weekly planet. `week 114 1804402800`: a try on it has
     *  ended, its score, and the second since 1970 in which that stops counting. It comes once, whatever the switch says. */
    external fun asks(): ByteBuffer

    /** All that was achieved, after each frame, or it is lost. One a line with how far it is, `planets21 14`, then
     *  `score 1312`. Sent twice it changes nothing. Empty: nothing new. */
    external fun achieved(): ByteBuffer

    /** Shows the weekly planet, wherever the game is: somebody came from outside for it. A match waits, none begins. Who
     *  is not connected is asked first: `on` follows only after a yes. */
    external fun week()

    /** One progress on all devices of a player. Outside lies one text that all of them share. Always in this order: read
     *  it, [join], then [progress], write that, [written]. In a scene nothing is joined or written.
     *
     *  Joins the save from outside whose text was written, at any moment. Nobody loses anything, a match sees nothing. */
    external fun join()

    /** What has to lie outside, once each time it has changed: the seconds played, a line about it for people,
     *  `9 of 21 planets`, and from the third line on the text. Empty: it lies there already, or there is nothing yet. */
    external fun progress(): ByteBuffer

    /** The last [progress] lies outside now. Only for what was really written: from then on a new start holds for all
     *  devices. The frame after it, and after a [join], has a [save]. */
    external fun written()

    /** Whether what lies outside belongs to somebody else, after each start and when it changes. Then nothing is joined
     *  or written until the game was started anew, `anew` in [asks]: from there on it is theirs. */
    external fun stranger(yes: Boolean)

    /** What can be pressed, one a line: left, top, width, height, 0 off, 1 on or 2 a link, the language of the name, name.
     *  [control] presses the one in this line. */
    external fun controls(): ByteBuffer
    external fun control(line: Int)

    /** What a screen reader says of this moment, one thing a line. */
    external fun said(): ByteBuffer

    fun write(text: String) {
        val bytes = text.toByteArray()
        text(bytes.size).put(bytes)
    }

    fun read(text: ByteBuffer): String = Charsets.UTF_8.decode(text).toString()
}
