package com.nascent.syncbridge.ui

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin
import kotlin.math.sqrt

/** How many points a shape's edge is drawn with. They're close enough to look round. */
internal const val STEPS = 240

/**
 * Material's soft shapes, as the Material theme uses them: a shape says how something is, like the
 * scallops around a computer that's here and the plain square around one that's away. Each is how
 * far its edge is from its middle at an angle, where 1 is half its size. Written out like this, any
 * one of them can turn into any other. The numbers are those of the pictures (design/m3.py).
 */
enum class Form(private val edge: (Double) -> Double) {
  /** Scalloped, with nine, six and twelve scallops. */
  Cookie9({ scalloped(9, .09, it) }),
  Cookie6({ scalloped(6, .13, it) }),
  Cookie12({ scalloped(12, .075, it) }),

  /** A soft square: four sides that bulge a little. */
  Cookie4({ 1 - .15 * (1 + cos(4 * it)) / 2 }),

  /** A square with round corners. */
  Square({ roundedSquare(.6, it) }),
  Circle({ 1.0 });

  /** The edge at an angle, counted from the top and around to the right. */
  fun edgeAt(angle: Double) = edge(angle)

  /** The edge all the way round, in [STEPS] steps. */
  internal val edges by lazy { FloatArray(STEPS) { edge(2 * PI * it / STEPS).toFloat() } }
}

private fun scalloped(lobes: Int, depth: Double, angle: Double) = 1 - depth * (1 - cos(lobes * angle)) / 2

/** Where a line from the middle of a square leaves it, when its corners are rounded with [corner], both in halves of its size. */
private fun roundedSquare(corner: Double, angle: Double): Double {
  val (near, far) = listOf(abs(sin(angle)), abs(cos(angle))).sorted()
  // On a straight side, or else on the round corner, whose middle is as far in as it is round.
  if (near / far <= 1 - corner) return 1 / far
  val along = (near + far) * (1 - corner)
  return along + sqrt(along * along - 2 * (1 - corner) * (1 - corner) + corner * corner)
}
