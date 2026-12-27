package com.nascent.syncbridge.remote

import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.Wire
import kotlin.math.hypot

/*
 * What fingers on the remote's screen become on the computer. None of this knows Android, so that a
 * test can drive it. Distances are in dp and times in milliseconds.
 */

/** A finger that's on the pad. */
class Finger(val id: Long, val x: Float, val y: Float)

/** A finger that wandered less than this didn't mean to move. It's Android's own distance for that. */
private const val STILL = 8f

/** Down and up again within this is a tap. Longer is someone who is about to move. */
private const val TAP = 250L

/** Below this speed, in dp a second, the pointer is at its most precise, and above [QUICK] at its fastest. */
private const val SLOW = 40f
private const val QUICK = 1_500f
private const val PRECISE = .8f
private const val FAR = 6f

/** A page that flies by faster than this can't be followed any more. */
internal const val FAR_SCROLL = 3f

/** How long the speed takes to follow the finger. A single touch is too uneven to go by. */
internal const val EVEN = 30f

/**
 * How far the pointer goes for each dp, for a finger this fast. A slow finger moves it a little less
 * than itself, so one point can be hit. From there it grows evenly, without a step that could be
 * felt, up to the speed of a quick swipe. At that speed 250 dp, most of a phone, are 1500 points,
 * about the width of a laptop's screen.
 */
fun gain(speed: Float) = PRECISE + (FAR - PRECISE) * ((speed - SLOW) / (QUICK - SLOW)).coerceIn(0f, 1f)

/** How often to say that a finger is still down. The computer lets go after three times as long. */
internal const val STILL_DOWN = 500L

/** What's held down on the computer. Whatever goes down through this can be let go, on every way out. */
class Hand(private val wire: Wire) {
  private val held = linkedSetOf<Press>()

  /** Hears of every click, because the computer may be typing somewhere else after one. */
  var onPress: () -> Unit = {}

  fun press(what: Press) {
    if (!held.add(what)) return
    wire.press(what, true)
    onPress()
  }

  fun release(what: Press) {
    if (held.remove(what)) wire.press(what, false)
  }

  /** Down and up at once. Nothing if it's held already, or this would let go of a drag. */
  fun tap(what: Press) {
    if (what in held) return
    press(what)
    release(what)
  }

  fun letGo() = held.toList().forEach(::release)

  /**
   * Says that a finger is still down, for as long as something is held, and nothing otherwise. The
   * screen runs this itself, with its own [wait]: when it's stuck, this stops too, and then the
   * computer lets go by itself.
   */
  suspend fun keepHolding(wait: suspend (Long) -> Unit) {
    while (true) {
      wait(STILL_DOWN)
      if (held.isNotEmpty()) wire.stillDown()
    }
  }

  fun move(dx: Float, dy: Float) = wire.movePointer(dx, dy)
  fun scroll(dx: Float, dy: Float) = wire.scroll(dx, dy)
}

/**
 * The trackpad's surface. One finger moves the pointer, and two scroll. A tap is a click, and one
 * with two fingers a right click. Dragging is moving here while "Click" is held, which is a button
 * of its own.
 */
class Pad(private val hand: Hand) {
  private enum class Doing { Nothing, Pointing, Scrolling, Over }

  private var doing = Doing.Nothing
  private var before = emptyList<Finger>()
  private var began = 0L
  private var last = 0L
  private var speed = 0f

  /** Where the fingers were when the last one came or went. */
  private var from = 0f to 0f
  private var most = 0
  private var isTap = false

  /** All the fingers that are on the pad now, each time one of them changes. */
  fun touch(fingers: List<Finger>, time: Long) {
    if (fingers.isEmpty()) return end(time)
    if (doing == Doing.Nothing) {
      began = time
      last = time
      speed = 0f
      most = 0
      isTap = true
    }
    if (fingers.map { it.id }.toSet() != before.map { it.id }.toSet()) {
      // One came or went. Where they are now is a new start, so nothing jumps. After scrolling, the
      // finger that's left doesn't point: it's only slower to leave.
      doing = when {
        fingers.size == 1 && doing == Doing.Nothing -> Doing.Pointing
        fingers.size == 2 && doing in setOf(Doing.Nothing, Doing.Pointing) -> Doing.Scrolling
        else -> Doing.Over
      }
      most = maxOf(most, fingers.size)
      if (fingers.size > 2) isTap = false
      from = middle(fingers)
    } else {
      go(middle(before), middle(fingers), time)
    }
    before = fingers
    last = time
  }

  private fun go(old: Pair<Float, Float>, new: Pair<Float, Float>, time: Long) {
    val (dx, dy) = new.first - old.first to new.second - old.second
    val took = (time - last).coerceAtLeast(1).toFloat()
    speed += (hypot(dx, dy) * 1000 / took - speed) * took / (took + EVEN)
    if (isTap) {
      if (hypot(new.first - from.first, new.second - from.second) <= STILL && time - began <= TAP) return
      isTap = false
    }
    val gain = gain(speed)
    when (doing) {
      Doing.Pointing -> hand.move(dx * gain, dy * gain)
      Doing.Scrolling -> gain.coerceIn(1f, FAR_SCROLL).let { hand.scroll(dx * it, dy * it) }
      Doing.Nothing, Doing.Over -> Unit
    }
  }

  private fun end(time: Long) {
    if (doing != Doing.Nothing && isTap && time - began <= TAP) hand.tap(if (most == 2) Press.RightClick else Press.Click)
    lost()
  }

  /** The fingers were taken away, by the phone or because the screen is going. That's never a click. */
  fun lost() {
    doing = Doing.Nothing
    before = emptyList()
  }

  private fun middle(fingers: List<Finger>) = fingers.sumOf { it.x.toDouble() }.toFloat() / fingers.size to fingers.sumOf { it.y.toDouble() }.toFloat() / fingers.size
}
