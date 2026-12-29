package co.dimm.krateron

import android.content.Context
import android.media.AudioAttributes
import android.media.SoundPool
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** The files of shell/sounds, ready to play by name. */
class Sounds(context: Context) {
    val music = Music(context)
    private val assets = context.assets
    private val pool = pool(3)
    private val loaded = assets.list("").orEmpty().filter { it.endsWith(".wav") && !it.startsWith("voice-") }
        .map { it.removeSuffix(".wav") }.associateWith { load(pool, it) }

    /** Who speaks has streams of their own: a letter never ends a sound of the match. */
    private val speech = pool(8)
    private val notes = mutableMapOf<String, Int>()

    private fun pool(most: Int) = SoundPool.Builder()
        .setMaxStreams(most)
        .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).build())
        .build()

    private fun load(pool: SoundPool, name: String) = assets.openFd("$name.wav").use { pool.load(it, 1) }

    /** Milliseconds. The bytes a second are a number of 4 bytes, from byte 28 on. */
    private fun time(name: String) = assets.openFd("$name.wav").use {
        val head = ByteArray(32)
        it.createInputStream().read(head)
        it.length * 1000 / ByteBuffer.wrap(head).order(ByteOrder.LITTLE_ENDIAN).getInt(28)
    }

    /** Lines of the game: a name, behind it "half" if it is half as loud, "load" if it is for later,
     *  and a number if it is higher or lower: 103 is 3 percent higher. */
    fun play(lines: List<String>) {
        for (line in lines) {
            val name = line.substringBefore(' ')
            val volume = if (" half" in line) 0.5f else 1f
            val rate = (line.substringAfterLast(' ').toIntOrNull() ?: 100) / 100f
            when {
                line.endsWith(" load") -> notes.getOrPut(name) { load(speech, name) }
                name.startsWith("voice-") -> notes[name]?.let { speech.play(it, 1f, 1f, 1, 0, 1f) }
                else -> loaded[name]?.let { pool.play(it, volume, volume, 1, 0, rate) }
            }
            if (name == "win" || name == "loss") music.stepBack(time(name))
        }
    }

    fun release() {
        music.release()
        pool.release()
        speech.release()
    }
}
