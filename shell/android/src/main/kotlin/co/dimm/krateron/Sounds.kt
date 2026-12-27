package co.dimm.krateron

import android.content.Context
import android.media.AudioAttributes
import android.media.SoundPool

/** The files of shell/sounds, ready to play by name. */
class Sounds(context: Context) {
    private val pool = SoundPool.Builder()
        .setMaxStreams(2)
        .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).build())
        .build()
    private val loaded = context.assets.list("").orEmpty().filter { it.endsWith(".wav") }
        .associate { name -> name.removeSuffix(".wav") to context.assets.openFd(name).use { pool.load(it, 1) } }

    /** Lines of the game: a name, and "half" behind it if it is half as loud. */
    fun play(lines: List<String>) {
        for (line in lines) {
            val volume = if (line.endsWith(" half")) 0.5f else 1f
            loaded[line.substringBefore(' ')]?.let { pool.play(it, volume, volume, 1, 0, 1f) }
        }
    }

    fun release() = pool.release()
}
