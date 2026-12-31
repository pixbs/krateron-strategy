package co.dimm.krateron

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context.MODE_PRIVATE
import android.content.Intent
import android.graphics.Bitmap
import android.os.Handler
import android.os.Looper
import com.google.android.gms.common.ConnectionResult
import com.google.android.gms.common.GoogleApiAvailability
import com.google.android.gms.games.PlayGames
import com.google.android.gms.games.PlayGamesSdk
import com.google.android.gms.games.SnapshotsClient
import com.google.android.gms.games.leaderboard.LeaderboardVariant
import com.google.android.gms.games.snapshot.Snapshot
import com.google.android.gms.games.snapshot.SnapshotMetadataChange
import com.google.android.gms.tasks.Task
import java.io.IOException

/** Achievements, leaderboards and the saved game of Play Games. Its library sends data from its start on, so it starts
 *  only while the switch in the settings is on, which the first tap on one of the keys does. The ids:
 *  `res/values/games.xml`. */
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

    /** The saved game has to be read, and written if this device knows more: always once after the start. */
    private var isDue = true
    private var isSyncing = false
    private var isAwake = false
    private val later = Runnable { look {} }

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
                hand.removeCallbacks(later)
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

    /** The app comes to the front: somebody else may be signed in, or have played on another device. */
    fun look() {
        isSeen = true
        isAwake = true
        isDue = true
        look {}
    }

    /** The app leaves the screen: what is still to be written goes out at once. */
    fun sleep() {
        isAwake = false
        hand.removeCallbacks(later)
        if (isDue) look {}
    }

    /** The game has a new text to keep. Not each one has something for the other devices. */
    fun saved() {
        if (!isOn || isSyncing) return
        if (Game.read(Game.progress()).isNotEmpty()) isDue = true
        plan()
    }

    /** Google asks for a few minutes between two. */
    private fun plan() {
        if (isDue && isAwake && !hand.hasCallbacks(later)) hand.postDelayed(later, 180_000)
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
        val now = if (id == null) NOBODY else if (id == kept.getString("player", null)) OWN else OTHER
        if (now != NOBODY) Game.stranger(now == OTHER)
        tell(now)
        send()
        if (now == OWN && isDue && !isSyncing) sync()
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

    /** One saved game for all devices of the player. Only with a connection to the net: without one Google hands out what
     *  this device knows, and a save that has not met the others must not count as one that has. */
    private fun sync() {
        isSyncing = true
        isDue = false
        val saves = PlayGames.getSnapshotsClient(activity)
        limited(saves.load(true)) { list ->
            val isFresh = list != null && !list.isStale
            list?.get()?.release()
            if (!isFresh) return@limited synced(false)
            limited(saves.open("progress", true, SnapshotsClient.RESOLUTION_POLICY_MANUAL)) { meet(saves, it, 5) }
        }
    }

    /** What lies there comes into the game first, then what the game has now is written. Two devices may have written at
     *  once: the game takes both, and Google asks again, so not without end. */
    private fun meet(saves: SnapshotsClient, opened: SnapshotsClient.DataOrConflict<Snapshot>?, left: Int) {
        val conflict = opened?.takeIf { it.isConflict }?.conflict
        val there = when {
            opened == null -> emptyList()
            conflict != null -> listOf(conflict.snapshot, conflict.conflictingSnapshot)
            else -> listOfNotNull(opened.data)
        }
        val texts = there.mapNotNull(::text)
        if (there.isEmpty() || texts.size < there.size || !isOn || player != OWN || left == 0) {
            if (conflict == null) there.forEach(saves::discardAndClose)
            return synced(false)
        }
        for (text in texts) {
            Game.write(text)
            Game.join()
        }
        wake()
        if (conflict != null) {
            limited(saves.resolveConflict(conflict.conflictId, conflict.snapshot)) { meet(saves, it, left - 1) }
            return
        }
        val snapshot = there.single()
        val progress = Game.read(Game.progress()).split('\n', limit = 3)
        if (progress.size < 3) {
            saves.discardAndClose(snapshot)
            return synced(true)
        }
        snapshot.snapshotContents.writeBytes(progress[2].toByteArray())
        val change = SnapshotMetadataChange.Builder()
            .setPlayedTimeMillis(progress[0].toLong() * 1000)
            .setDescription(progress[1])
        shown()?.let(change::setCoverImage)
        limited(saves.commitAndClose(snapshot, change.build())) {
            if (it != null) Game.written()
            wake()
            synced(it != null)
        }
    }

    private fun synced(isDone: Boolean) {
        isSyncing = false
        if (!isDone) isDue = true
        saved()
    }

    /** Null: it is there and cannot be read, so it must not be written over. */
    private fun text(snapshot: Snapshot): String? = try {
        snapshot.snapshotContents.readFully().decodeToString()
    } catch (_: IOException) {
        null
    }

    /** What is on the screen. */
    private fun shown(): Bitmap? {
        val (width, height) = Game.pictureWidth() to Game.pictureHeight()
        val picture = Game.picture()
        if (width == 0 || picture.remaining() != width * height * 4) return null
        val small = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).apply { copyPixelsFromBuffer(picture) }
        return Bitmap.createScaledBitmap(small, width * Game.scale(), height * Game.scale(), false)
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
