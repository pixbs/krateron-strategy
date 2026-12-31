package co.dimm.krateron

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context.MODE_PRIVATE
import android.content.Intent
import android.os.Handler
import android.os.Looper
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.games.PlayGames
import com.google.android.gms.games.PlayGamesSdk
import com.google.android.gms.games.leaderboard.LeaderboardVariant
import com.google.android.gms.tasks.Task

/** Achievements and leaderboards of Play Games. Its library sends data from its start on, so it starts only while the
 *  switch in the settings is on, which the first tap on one of the keys does. The ids: `res/values/games.xml`. */
class Games(private val activity: Activity, private val wake: () -> Unit) {
    private val kept = activity.getSharedPreferences("games", MODE_PRIVATE)
    private val hand = Handler(Looper.getMainLooper())
    private val isThere = id("app").isNotEmpty() &&
        GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(activity) == ConnectionResult.SUCCESS
    private var isOn = false
    private var isStarted = false
    private var isSeen = false
    private var player = NOBODY
    private var achieved = emptySet<String>()
    private var sent = emptySet<String>()
    private var flying = emptySet<String>()

    /** Tries of the weekly planet that Google has not confirmed: `114 1804402800`, the score and until when it counts. */
    private var tries: Set<String>
        get() = kept.getStringSet("tries", null).orEmpty()
        set(new) = kept.edit().putStringSet("tries", new).apply()

    init {
        if (isThere) Game.service(PLAY_GAMES, NOBODY)
    }

    /** What the game says after its start and after each frame: `Game.asks` and `Game.achieved`. */
    fun hear(asks: String, achieved: String) {
        if (!isThere) return
        for (line in asks.lines()) when (line.substringBefore(' ')) {
            "on" -> {
                isOn = true
                if (!isStarted) PlayGamesSdk.initialize(activity.applicationContext)
                isStarted = true
                if (isSeen && '\n' !in asks) enter {}
            }
            "off" -> {
                isOn = false
                tell(NOBODY)
            }
            "anew" -> {
                kept.edit().clear().apply()
                this.achieved = emptySet()
                sent = emptySet()
                look()
            }
            "week" -> tries += line.substringAfter(' ')
            "achievements", "leaderboards", "leaderboard-week" -> open(line)
        }
        if (achieved.isNotEmpty()) this.achieved = achieved.trim().lines().toSet()
        if (asks.isNotEmpty() || achieved.isNotEmpty()) send()
    }

    /** Who is signed in now: it may be another one each time the app comes to the front. */
    fun look() {
        isSeen = true
        look {}
    }

    private fun look(then: () -> Unit) {
        if (!isOn) return
        limited(PlayGames.getGamesSignInClient(activity).isAuthenticated) { answer ->
            if (answer?.isAuthenticated != true) return@limited found(null, then)
            limited(PlayGames.getPlayersClient(activity).currentPlayerId) { found(it, then) }
        }
    }

    /** The progress belongs to the player who was connected first: what is achieved can never be taken back. */
    private fun found(id: String?, then: () -> Unit) {
        if (!isOn) return
        if (id != null && !kept.contains("player")) kept.edit().putString("player", id).apply()
        tell(if (id == null) NOBODY else if (id == kept.getString("player", null)) OWN else OTHER)
        send()
        then()
    }

    private fun tell(player: Int) {
        if (player == this.player) return
        this.player = player
        sent = emptySet()
        Game.service(PLAY_GAMES, player)
        wake()
    }

    private fun open(board: String) = enter { if (player == OWN) show(board) }

    /** After a tap. Signing in has no limit of time: the player may be making a profile in the window of Google. */
    private fun enter(then: () -> Unit) = look {
        if (player != NOBODY) return@look then()
        PlayGames.getGamesSignInClient(activity).signIn().addOnCompleteListener { look(then) }
    }

    @SuppressLint("WrongConstant")
    private fun show(board: String) {
        val boards = PlayGames.getLeaderboardsClient(activity)
        val screen: Task<Intent> = when (board) {
            "achievements" -> PlayGames.getAchievementsClient(activity).achievementsIntent
            "leaderboards" -> boards.allLeaderboardsIntent
            else -> boards.getLeaderboardIntent(id("board_week"), LeaderboardVariant.TIME_SPAN_WEEKLY)
        }
        limited(screen) {
            // Google wants to know which app calls, and learns it only from this form of the call.
            if (it != null && isOn) activity.startActivityForResult(it, 0)
        }
    }

    /** The library keeps an achievement or a best score for later when there is no net, and shows the banner. */
    private fun send() {
        if (!isOn || player != OWN) return
        val achievements = PlayGames.getAchievementsClient(activity)
        val boards = PlayGames.getLeaderboardsClient(activity)
        for (line in achieved - sent) {
            val (name, far) = line.split(' ')
            val (one, steps, board) = listOf("one", "steps", "board").map { id("${it}_$name") }
            if (one.isNotEmpty()) achievements.unlock(one)
            if (steps.isNotEmpty()) achievements.setSteps(steps, far.toInt())
            if (board.isNotEmpty()) boards.submitScore(board, far.toLong())
        }
        sent = achieved
        val now = System.currentTimeMillis() / 1000
        tries = tries.filter { it.substringAfter(' ').toLong() > now }.toSet()
        for (line in tries - flying) {
            flying += line
            limited(boards.submitScoreImmediate(id("board_week"), line.substringBefore(' ').toLong())) {
                flying -= line
                if (it != null) tries -= line
            }
        }
    }

    /** Google may never answer: after ten seconds that is a no. An activity that is gone hears nothing more. */
    private fun <T> limited(call: Task<T>, then: (T?) -> Unit) {
        var isOpen = true
        val once = { answer: T? ->
            if (isOpen && !activity.isDestroyed) {
                isOpen = false
                then(answer)
            }
        }
        hand.postDelayed({ once(null) }, 10_000)
        call.addOnCompleteListener { once(if (it.isSuccessful) it.result else null) }
    }

    /** Looked up by its name: an id that is missing or empty is left out. */
    @SuppressLint("DiscouragedApi")
    private fun id(name: String): String {
        val at = activity.resources.getIdentifier("play_games_$name", "string", activity.packageName)
        return if (at == 0) "" else activity.getString(at)
    }

    private companion object {
        const val PLAY_GAMES = 2
        const val NOBODY = 0
        const val OWN = 1
        const val OTHER = 2
    }
}
