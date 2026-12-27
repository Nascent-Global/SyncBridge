package com.nascent.syncbridge.remote

import kotlin.math.hypot
import kotlin.math.sqrt

/*
 * What turning the phone becomes on the computer, while the circle on Slides is held. None of this
 * knows Android, so that a test can drive it.
 */

/** Something with a direction, as Android's sensors give it: x to the right of the screen, y to its top edge, z out of it. */
class Vector(val x: Float, val y: Float, val z: Float) {
  infix fun dot(other: Vector) = x * other.x + y * other.y + z * other.z
  infix fun cross(other: Vector) = Vector(y * other.z - z * other.y, z * other.x - x * other.z, x * other.y - y * other.x)
  val length get() = sqrt(this dot this)
  fun one() = length.let { Vector(x / it, y / it, z / it) }
}

/** How far the pointer goes for one radian, in points. A turn of about 35 degrees crosses a laptop's screen. */
private const val REACH = 2_500f

/** Turning slower than this, in radians a second, is a hand that means to keep still, or the sensor itself. */
private const val STILL = .03f

/** From this speed on someone clearly moves, and nothing should trail behind. */
private const val QUICK = 1f

/** How long the speed takes to follow, in seconds: for a hand that's nearly still, and for a quick turn. */
private const val CALM = .12f
private const val DIRECT = .015f

/** Longer than this between two readings means that some are missing. What was turned meanwhile isn't known. */
private const val GAP = .1f

/**
 * Turns the gyroscope's readings into movements of the pointer, like a laser pointer: turning left
 * or right goes sideways, and tilting goes up and down, however the phone is held. A hand always
 * trembles, about ten times a second. So the slower the turning, the more it's evened out, and what
 * is then slower than [STILL] doesn't move the pointer at all.
 */
class Pointer(private val move: (dx: Float, dy: Float) -> Unit) {
  private var before: Long? = null
  private var sideways = 0f
  private var upwards = 0f

  /**
   * [turning] is how fast the phone turns around each direction, in radians a second. [up] is where
   * up is, if the phone knows, and [time] is in nanoseconds.
   */
  fun turned(turning: Vector, up: Vector?, time: Long) {
    val took = before?.let { (time - it) / 1e9f }
    before = time
    if (took == null || took <= 0f || took > GAP) return
    // Without knowing where up is, it's held flat, as people hold a phone they press on.
    val sky = up?.takeIf { it.length > 1f }?.one() ?: Vector(0f, 0f, 1f)
    // What the top edge points past, sideways. Pointing straight up there's no such thing, and then it's the phone's own right.
    val right = (Vector(0f, 1f, 0f) cross sky).takeIf { it.length > .2f }?.one() ?: Vector(1f, 0f, 0f)
    val (left, rise) = (turning dot sky) to (turning dot right)
    // Also by how fast the pointer still goes: when a quick turn ends, it stops with the hand instead of gliding on.
    val speed = maxOf(hypot(left, rise), hypot(sideways, upwards))
    val calm = CALM + (DIRECT - CALM) * (speed / QUICK).coerceIn(0f, 1f)
    val share = took / (took + calm)
    sideways += (-left - sideways) * share
    upwards += (rise - upwards) * share
    val even = hypot(sideways, upwards)
    if (even <= STILL) return
    // It begins at nothing, so there's no step that could be felt.
    val part = (even - STILL) / even * took * REACH
    move(sideways * part, -upwards * part)
  }

  /** Let go. The next hold starts from nothing. */
  fun stop() {
    before = null
    sideways = 0f
    upwards = 0f
  }
}
