package co.dimm.krateron

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioPlaybackConfiguration
import android.media.AudioTrack
import android.media.VolumeShaper
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import kotlin.concurrent.thread

/** How loud, and how much of that is left while a win or a loss sounds. */
private const val LOUD = 0.6f
private const val LEAST = 1f / 7

/** Milliseconds: from one song to the next, to silence, a step back, and back again. */
private const val OVER = 1500L
private const val OFF = 50L
private const val BACK = 100L
private const val AGAIN = 800L

private fun curve(from: Float, to: Float, time: Long) = VolumeShaper.Configuration.Builder()
    .setInterpolatorType(VolumeShaper.Configuration.INTERPOLATOR_TYPE_LINEAR)
    .setCurve(floatArrayOf(0f, 1f), floatArrayOf(from, to))
    .setDuration(time)
    .build()

/** Samples a second of a song. */
private const val RATE = 32_000

/** The one song that the game names, in a loop. The game makes it when it is named. */
class Music(context: Context) {
    /** The system plays and fades the track by itself: nothing here runs for it. */
    private class Song(val text: String, val track: AudioTrack) {
        private val strength = track.createVolumeShaper(curve(0f, 1f, OVER))
        private val step = track.createVolumeShaper(curve(1f, LEAST, BACK))

        fun come() = strength.apply(VolumeShaper.Operation.PLAY)

        // Each goes on from the strength of this moment.
        fun go(time: Long) = strength.replace(curve(1f, 0f, time), VolumeShaper.Operation.PLAY, true)
        fun stepBack() = step.replace(curve(1f, LEAST, BACK), VolumeShaper.Operation.PLAY, true)
        fun stepForth() = step.replace(curve(LEAST, 1f, AGAIN), VolumeShaper.Operation.PLAY, true)
    }

    private val manager = context.getSystemService(AudioManager::class.java)
    private val main = Handler(Looper.getMainLooper())
    private val attributes = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build()

    /** What the game named last, and what of it is to be heard: nothing while another app plays music. */
    private var named = ""
    private var asked = ""
    private var others = false

    private var playing: Song? = null
    private val leaving = mutableListOf<Song>()
    private val forth = Runnable { playing?.stepForth() }

    /** The game is on the screen, and the system has given it the sound. */
    private var front = false
    private var mine = false
    private val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
        .setAudioAttributes(attributes)
        .setAcceptsDelayedFocusGain(true) // for a game that starts during a call
        .setOnAudioFocusChangeListener({
            mine = it == AudioManager.AUDIOFOCUS_GAIN
            hear()
        }, main)
        .build()
    private val watcher = object : AudioManager.AudioPlaybackCallback() {
        override fun onPlaybackConfigChanged(configs: List<AudioPlaybackConfiguration>) = notice(configs)
    }

    /** The text of the game, `thaw 144`: a name and a length in seconds. Empty: no music. Called with every frame. */
    fun play(text: String) {
        named = text
        settle()
    }

    /** Something more important sounds for so many milliseconds. */
    fun stepBack(time: Long) {
        playing?.stepBack()
        main.removeCallbacks(forth)
        main.postDelayed(forth, time)
    }

    fun start() {
        front = true
        manager.registerAudioPlaybackCallback(watcher, main)
        notice(manager.activePlaybackConfigurations)
        if (playing != null) ask()
    }

    fun stop() {
        front = false
        manager.unregisterAudioPlaybackCallback(watcher)
        giveBack()
        hear()
    }

    fun release() {
        asked = ""
        main.removeCallbacks(forth)
        (leaving + listOfNotNull(playing)).forEach { it.track.release() }
        leaving.clear()
        playing = null
    }

    /** The game's own sounds are never of the kind "media". */
    private fun notice(configs: List<AudioPlaybackConfiguration>) {
        others = configs.any { it.audioAttributes.usage == AudioAttributes.USAGE_MEDIA }
        settle()
    }

    private fun settle() {
        val text = if (others) "" else named
        if (text == asked) return
        asked = text
        if (text.isEmpty()) {
            leave(OFF)
            giveBack()
        } else if (playing?.text != text) {
            thread {
                // Without room for it the game is silent, not broken.
                val song = runCatching { make(text) }.onFailure { Log.w("Krateron", it) }.getOrNull() ?: return@thread
                main.post {
                    // Meanwhile another one may be asked for, or this one plays already.
                    if (asked == text && playing?.text != text) follow(song) else song.track.release()
                }
            }
        }
    }

    private fun follow(song: Song) {
        leave(OVER)
        playing = song
        song.come()
        ask()
    }

    private fun leave(time: Long) {
        val song = playing ?: return
        playing = null
        leaving += song
        song.go(time)
        // A song takes 18 MB. A bit later than its end, which comes with a delay.
        main.postDelayed({ if (leaving.remove(song)) song.track.release() }, time + 200)
    }

    private fun ask() {
        if (front && !mine) mine = manager.requestAudioFocus(request) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
        hear()
    }

    private fun giveBack() {
        manager.abandonAudioFocusRequest(request)
        mine = false
    }

    private fun hear() {
        for (song in leaving + listOfNotNull(playing)) if (front && mine) song.track.play() else song.track.pause()
    }

    /** All of it on one thread, for the samples belong to the thread that asks. */
    private fun make(text: String): Song {
        val start = SystemClock.elapsedRealtime()
        Game.write(text.substringBefore(' '))
        val wave = Game.song()
        val size = wave.remaining()
        val track = AudioTrack.Builder()
            .setAudioAttributes(attributes)
            .setAudioFormat(
                AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT).setSampleRate(RATE)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build(),
            )
            .setTransferMode(AudioTrack.MODE_STATIC)
            .setBufferSizeInBytes(size)
            .build()
        track.write(wave, size, AudioTrack.WRITE_BLOCKING)
        track.setLoopPoints(0, size / 4, -1) // two sides of 2 bytes
        track.setVolume(LOUD)
        Log.i("Krateron", "$text made in ${SystemClock.elapsedRealtime() - start} ms")
        return Song(text, track)
    }
}
