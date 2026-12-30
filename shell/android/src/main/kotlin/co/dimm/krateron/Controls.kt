package co.dimm.krateron

import android.graphics.Rect
import android.os.Bundle
import android.text.SpannableString
import android.text.Spanned
import android.text.style.LocaleSpan
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import java.util.Locale

/** The game once more in words, for TalkBack: its controls as unseen buttons over the picture. */
class Controls(private val view: View, private val wake: () -> Unit) : AccessibilityNodeProvider() {
    private class Control(val place: Rect, val on: Boolean, val link: Boolean, val name: CharSequence)

    private val manager = view.context.getSystemService(AccessibilityManager::class.java)
    private var text = ""
    private var controls = emptyList<Control>()
    private var said = emptyList<String>()
    private var focus = NONE
    private var hover = NONE
    private val tell = Runnable {
        send(View.NO_ID, AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED) {
            it.contentChangeTypes = AccessibilityEvent.CONTENT_CHANGE_TYPE_SUBTREE
        }
    }

    /** After each frame. A line that is another one than before is read out. */
    fun update() {
        if (!manager.isEnabled) return
        if (read()) {
            // Once, when the planet has come to rest.
            view.removeCallbacks(tell)
            view.postDelayed(tell, 100)
        }
        val lines = Game.read(Game.said()).split('\n')
        val news = lines.filterIndexed { at, line -> line.isNotEmpty() && line != said.getOrNull(at) }
        said = lines
        @Suppress("DEPRECATION")
        if (news.isNotEmpty()) view.announceForAccessibility(spoken(news.joinToString(". "), Game.read(Game.about()).lines()[0]))
    }

    /** True if something is new. */
    private fun read(): Boolean {
        val now = Game.read(Game.controls())
        if (now == text) return false
        text = now
        val scale = Game.scale()
        controls = now.lines().filter { it.isNotEmpty() }.map { line ->
            val words = line.split(' ', limit = 7)
            val (left, top, width, height) = words.map { (it.toIntOrNull() ?: 0) * scale }
            Control(Rect(left, top, left + width, top + height), words[4] != "0", words[4] == "2", spoken(words[6], words[5]))
        }
        return true
    }

    /** Read in this language: that of the game may be another one than that of the phone. */
    private fun spoken(text: String, language: String): CharSequence = SpannableString(text).apply {
        setSpan(LocaleSpan(Locale.forLanguageTag(language)), 0, length, Spanned.SPAN_INCLUSIVE_INCLUSIVE)
    }

    override fun createAccessibilityNodeInfo(id: Int): AccessibilityNodeInfo? {
        if (id == View.NO_ID) {
            read()
            return AccessibilityNodeInfo(view).also { node ->
                view.onInitializeAccessibilityNodeInfo(node)
                controls.indices.forEach { node.addChild(view, it) }
            }
        }
        val control = controls.getOrNull(id) ?: return null
        val corner = IntArray(2).also(view::getLocationOnScreen)
        return AccessibilityNodeInfo(view, id).apply {
            packageName = view.context.packageName
            className = "android.widget.Button"
            contentDescription = control.name
            // As AndroidX says it: the system has no class for a link.
            if (control.link) extras.putCharSequence("AccessibilityNodeInfo.roleDescription", "link")
            setParent(view)
            setBoundsInScreen(Rect(control.place).apply { offset(corner[0], corner[1]) })
            isVisibleToUser = true
            isEnabled = control.on
            isClickable = control.on
            isAccessibilityFocused = id == focus
            if (control.on) addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK)
            addAction(
                if (id == focus) AccessibilityNodeInfo.AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS
                else AccessibilityNodeInfo.AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS,
            )
        }
    }

    override fun findFocus(kind: Int): AccessibilityNodeInfo? =
        if (kind == AccessibilityNodeInfo.FOCUS_ACCESSIBILITY && focus != NONE) createAccessibilityNodeInfo(focus) else null

    override fun performAction(id: Int, action: Int, arguments: Bundle?): Boolean {
        if (id == View.NO_ID) return view.performAccessibilityAction(action, arguments)
        val control = controls.getOrNull(id) ?: return false
        when (action) {
            AccessibilityNodeInfo.ACTION_CLICK -> {
                if (!control.on) return false
                Game.control(id)
                send(id, AccessibilityEvent.TYPE_VIEW_CLICKED)
                wake()
            }
            AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS -> {
                focus = id
                send(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED)
            }
            AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS -> {
                if (focus == id) focus = NONE
                send(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED)
            }
            else -> return false
        }
        return true
    }

    /** A finger that explores: the upper control under it speaks. */
    fun explore(event: MotionEvent): Boolean {
        if (!manager.isTouchExplorationEnabled) return false
        val leaves = event.actionMasked == MotionEvent.ACTION_HOVER_EXIT
        val (x, y) = event.x.toInt() to event.y.toInt()
        val now = if (leaves) NONE else controls.indexOfLast { it.place.contains(x, y) }.takeIf { it >= 0 } ?: NONE
        if (now != hover) {
            if (now != NONE) send(now, AccessibilityEvent.TYPE_VIEW_HOVER_ENTER)
            if (hover != NONE) send(hover, AccessibilityEvent.TYPE_VIEW_HOVER_EXIT)
            hover = now
        }
        return now != NONE || leaves
    }

    private fun send(id: Int, kind: Int, more: (AccessibilityEvent) -> Unit = {}) {
        if (!manager.isEnabled) return
        val event = AccessibilityEvent(kind).apply {
            packageName = view.context.packageName
            className = "android.widget.Button"
            contentDescription = controls.getOrNull(id)?.name
            setSource(view, id)
        }
        more(event)
        view.parent?.requestSendAccessibilityEvent(view, event)
    }

    private companion object {
        const val NONE = Int.MIN_VALUE
    }
}
