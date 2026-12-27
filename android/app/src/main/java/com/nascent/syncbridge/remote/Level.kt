package com.nascent.syncbridge.remote

import kotlin.math.roundToInt

/*
 * The computer's volume on the bar in Media, from 0 to 100. None of this knows Android.
 */

/** How far one press of the phone's volume keys goes. */
internal const val STEP = 5

/** The level under a finger at [x] on a bar this [wide], which begins at the left, or at the right for languages that do. */
internal fun levelAt(x: Float, wide: Float, isRightToLeft: Boolean = false): Int {
  if (wide <= 0f) return 0
  val share = (x / wide).coerceIn(0f, 1f)
  return ((if (isRightToLeft) 1f - share else share) * 100).roundToInt()
}

internal fun stepped(level: Int, isUp: Boolean) = (level + if (isUp) STEP else -STEP).coerceIn(0, 100)

/**
 * Which level the bar shows. The computer says its own again after each change, a moment late. While
 * a finger moves the bar that would pull it back, so then only the finger counts: [mine] is what it
 * set, and null once the computer has the word again.
 */
internal fun shownLevel(mine: Int?, theirs: Int?) = mine ?: theirs
