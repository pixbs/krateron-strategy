package co.dimm.krateron

import android.annotation.SuppressLint
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Insets
import android.graphics.Paint
import android.graphics.Rect
import android.net.Uri
import android.os.VibrationEffect
import android.os.Vibrator
import android.view.Choreographer
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets

/** Shows the picture of the game, hands touches in, and lets the game sleep until it wants the next frame. */
@SuppressLint("ViewConstructor")
class PictureView(
    context: Context,
    private val sounds: Sounds,
    private val games: Games?,
    private val keep: (String) -> Unit,
) : View(context), Choreographer.FrameCallback {
    private val motor = context.getSystemService(Vibrator::class.java)
    private val sharp = Paint().apply { isFilterBitmap = false }
    private val place = Rect()
    private var bitmap: Bitmap? = null
    private var last = 0L
    private val waker = Runnable { wake() }
    private val controls = Controls(this, ::wake)

    override fun getAccessibilityNodeProvider() = controls

    override fun dispatchHoverEvent(event: MotionEvent) = controls.explore(event) || super.dispatchHoverEvent(event)

    fun wake() {
        rest()
        Choreographer.getInstance().postFrameCallback(this)
    }

    fun rest() {
        removeCallbacks(waker)
        Choreographer.getInstance().removeFrameCallback(this)
    }

    override fun doFrame(now: Long) {
        if (width == 0) return // measure() wakes the game as soon as there is a size
        val seconds = ((now - last) / 1e9).coerceAtMost(0.1)
        last = now
        Game.time(System.currentTimeMillis() / 1e3)
        if (Game.frame(seconds)) take()
        controls.update()
        Game.read(Game.save()).let { if (it.isNotEmpty()) keep(it) }
        Game.read(Game.sounds()).let { if (it.isNotEmpty()) sounds.play(it.split('\n')) }
        sounds.music.play(Game.read(Game.music()))
        games?.hear(Game.read(Game.asks()), Game.read(Game.achieved()))
        Game.read(Game.link()).let { if (it.isNotEmpty()) open(it) }
        when (Game.tap()) {
            1 -> VibrationEffect.EFFECT_TICK
            2 -> VibrationEffect.EFFECT_CLICK
            3 -> VibrationEffect.EFFECT_HEAVY_CLICK
            else -> null
        }?.let { motor.vibrate(VibrationEffect.createPredefined(it)) }
        val next = Game.next()
        if (next == 0.0) wake() else if (next > 0) postDelayed(waker, (next * 1000).toLong())
    }

    private fun open(address: String) {
        try {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(address)))
        } catch (_: ActivityNotFoundException) {
            // A device without a browser.
        }
    }

    private fun take() {
        val width = Game.pictureWidth()
        val height = Game.pictureHeight()
        val fits = bitmap?.takeIf { it.width == width && it.height == height }
        val bitmap = fits ?: Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        bitmap.copyPixelsFromBuffer(Game.picture())
        this.bitmap = bitmap
        place.set(0, 0, width * Game.scale(), height * Game.scale())
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        bitmap?.let { canvas.drawBitmap(it, null, place, sharp) }
    }

    override fun onSizeChanged(width: Int, height: Int, oldWidth: Int, oldHeight: Int) = measure(rootWindowInsets)

    override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
        measure(insets)
        return insets
    }

    private fun measure(insets: WindowInsets?) {
        if (width == 0 || height == 0) return
        val density = resources.displayMetrics.density
        val covered = insets?.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            ?: Insets.NONE
        val (top, right, bottom, left) =
            listOf(covered.top, covered.right, covered.bottom, covered.left).map { it / density }
        Game.screen(width, height, density, top, right, bottom, left)
        wake()
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val hand = { kind: Int, at: Int -> Game.pointer(kind, event.getPointerId(at), event.getX(at), event.getY(at)) }
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> hand(0, event.actionIndex)
            MotionEvent.ACTION_MOVE -> repeat(event.pointerCount) { hand(1, it) }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> hand(2, event.actionIndex)
            MotionEvent.ACTION_CANCEL -> repeat(event.pointerCount) { hand(3, it) }
        }
        wake()
        return true
    }
}
