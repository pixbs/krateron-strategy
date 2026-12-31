package co.dimm.krateron

import android.app.Activity

/** The app from GitHub has no achievements and no leaderboards: the empty twin of the class in `src/release`. */
@Suppress("UNUSED_PARAMETER")
class Games(activity: Activity, wake: () -> Unit) {
    fun look() = Unit
    fun sleep() = Unit
    fun saved() = Unit
    fun hear(asks: String, achieved: String) = Unit
}
