package co.dimm.krateron

import java.nio.ByteBuffer

/** The game in Rust. The other side is crates/phone/src/android.rs. A buffer is valid until the next call. */
object Game {
    init {
        System.loadLibrary("phone")
    }

    /** Room for [length] bytes of text, for [start] and [startScene]. */
    external fun text(length: Int): ByteBuffer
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
    external fun save(): ByteBuffer

    /** What can be pressed, one a line: left, top, width, height, on, name. [control] presses the one in this line. */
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
