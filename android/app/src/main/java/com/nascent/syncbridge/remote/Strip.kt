package com.nascent.syncbridge.remote

import kotlin.math.abs

/**
 * The strip along the edge of the trackpad, which the Material theme has: one finger on it scrolls
 * up and down, as two fingers do on the pad. It never moves the pointer and never clicks. Like the
 * pad, none of this knows Android, so that a test can drive it. Distances are in dp and times in
 * milliseconds.
 */
class Strip(private val hand: Hand) {
  private var finger: Long? = null
  private var at = 0f
  private var last = 0L
  private var speed = 0f

  /** The finger that's on the strip now and how far down it is, each time it changes. Null when none is. */
  fun touch(id: Long?, y: Float, time: Long) {
    if (id == null) return lost()
    if (id != finger) {
      // Another finger, or the first one. Where it is now is a new start, so nothing jumps.
      finger = id
      speed = 0f
    } else {
      val dy = y - at
      val took = (time - last).coerceAtLeast(1).toFloat()
      speed += (abs(dy) * 1000 / took - speed) * took / (took + EVEN)
      // As fast as two fingers scroll on the pad.
      if (dy != 0f) hand.scroll(0f, dy * gain(speed).coerceIn(1f, FAR_SCROLL))
    }
    at = y
    last = time
  }

  /** The finger was taken away, by the person or by the phone. */
  fun lost() {
    finger = null
  }
}
