package co.dimm.krateron

import android.animation.ValueAnimator
import android.app.Activity
import android.content.res.Configuration
import android.media.AudioManager
import android.os.Build
import android.os.Bundle
import android.view.WindowInsets
import android.window.OnBackInvokedDispatcher

/** Starts the game and keeps its text. `am start -n co.dimm.krateron/.Main --es scene <name>` shows one scene. */
class Main : Activity() {
    private lateinit var picture: PictureView
    private lateinit var sounds: Sounds
    private var games: Games? = null

    override fun onCreate(state: Bundle?) {
        val kept = getSharedPreferences("krateron", MODE_PRIVATE)
        speak()
        Game.write(intent.getStringExtra("scene").orEmpty())
        val scene = intent.hasExtra("scene") && Game.startScene()
        if (!scene) {
            Game.write(kept.getString("game", "").orEmpty())
            Game.start()
            games = Games(this) { picture.wake() }.also { it.hear(Game.read(Game.asks()), "") }
        }
        // After Games: a library that starts when the activity is there already signs nobody in by itself.
        super.onCreate(state)
        sounds = Sounds(this)
        picture = PictureView(this, sounds, games) {
            if (!scene) {
                kept.edit().putString("game", it).apply()
                games?.saved()
            }
        }
        setContentView(picture)
        picture.contentDescription = name()
        window.setDecorFitsSystemWindows(false)
        // The line for gestures stays: with all bars hidden the first back gesture would only bring them back.
        window.insetsController?.hide(WindowInsets.Type.statusBars())
        volumeControlStream = AudioManager.STREAM_MUSIC
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, ::back)
        }
    }

    /** In the language the system has for this app: its own setting for it, else that of the phone. */
    private fun speak() {
        Game.write(resources.configuration.locales.toLanguageTags())
        Game.language()
    }

    private fun name() = Game.read(Game.about()).lines()[1]

    /** Another language, while the app sleeps or beside it: the activity lives on. */
    override fun onConfigurationChanged(new: Configuration) {
        super.onConfigurationChanged(new)
        speak()
        picture.contentDescription = name()
        picture.wake()
    }

    private fun back() {
        if (Game.back()) picture.wake() else moveTaskToBack(true)
    }

    @Deprecated("Called up to Android 12")
    override fun onBackPressed() = back()

    override fun onStart() {
        super.onStart()
        Game.still(!ValueAnimator.areAnimatorsEnabled())
        Game.away(false)
        sounds.music.start()
        games?.look()
        picture.wake()
    }

    override fun onStop() {
        Game.away(true)
        sounds.music.stop()
        games?.sleep()
        super.onStop()
    }

    override fun onDestroy() {
        picture.rest()
        sounds.release()
        super.onDestroy()
    }
}
