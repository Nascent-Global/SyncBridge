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

/** How wide the handle of Material's bar is, and how much room is on each side of it, in dp. */
internal const val HANDLE = 4f
internal const val BESIDE_HANDLE = 6f

/**
 * Material's bar in its three parts, all in dp from where the bar begins: how wide the filled part
 * is, where the middle of the handle stands, and where the rest begins. The handle stands where
 * the level is, as far as it stays whole on the bar, so a tap sets it under the finger.
 */
internal data class BarParts(val filled: Float, val handle: Float, val rest: Float)

internal fun barParts(level: Int, wide: Float): BarParts {
  val half = HANDLE / 2
  val handle = (wide * level.coerceIn(0, 100) / 100f).coerceIn(half, maxOf(half, wide - half))
  return BarParts((handle - half - BESIDE_HANDLE).coerceAtLeast(0f), handle, (handle + half + BESIDE_HANDLE).coerceAtMost(maxOf(wide, 0f)))
}

internal fun stepped(level: Int, isUp: Boolean) = (level + if (isUp) STEP else -STEP).coerceIn(0, 100)

/**
 * Which level the bar shows. The computer says its own again after each change, a moment late. While
 * a finger moves the bar that would pull it back, so then only the finger counts: [mine] is what it
 * set, and null once the computer has the word again.
 */
internal fun shownLevel(mine: Int?, theirs: Int?) = mine ?: theirs
