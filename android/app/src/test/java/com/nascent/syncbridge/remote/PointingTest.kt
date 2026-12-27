package com.nascent.syncbridge.remote

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.sin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What turning the phone does to the computer's pointer. */
class PointingTest {
  private var x = 0f
  private var y = 0f
  private var moves = 0
  private val pointer = Pointer { dx, dy ->
    x += dx
    y += dy
    moves++
  }

  /** 50 readings a second, for [seconds]. */
  private fun hold(seconds: Float, up: Vector? = Vector(0f, 0f, 9.8f), turning: (Float) -> Vector) {
    for (i in 0..(seconds * 50).toInt()) pointer.turned(turning(i / 50f), up, 1_000_000_000L + i * 20_000_000L)
  }

  @Test
  fun `turning left goes left, and tilting up goes up`() {
    // Around the way up, against the clock as seen from above.
    hold(.5f) { Vector(0f, 0f, 1f) }
    assertTrue("$x", x < -900 && abs(y) < 1)
    x = 0f
    pointer.stop()
    // Around its own right side, so the top edge rises.
    hold(.5f) { Vector(1f, 0f, 0f) }
    assertTrue("$y", y < -900 && abs(x) < 1)
  }

  @Test
  fun `held upright or slanted, sideways is still sideways`() {
    // Upright, the way up runs along the phone. Slanted, it's in between.
    hold(.5f, Vector(0f, 9.8f, 0f)) { Vector(0f, 1f, 0f) }
    assertTrue("$x", x < -900 && abs(y) < 1)
    x = 0f
    pointer.stop()
    hold(.5f, Vector(0f, 6.93f, 6.93f)) { Vector(0f, .707f, .707f) }
    assertTrue("$x", x < -900 && abs(y) < 1)
  }

  @Test
  fun `a trembling hand doesn't move it`() {
    hold(5f) { t -> (.08f * sin(2 * PI * 10 * t).toFloat()).let { Vector(it, it, it) } }
    assertTrue("$x, $y", abs(x) < 15 && abs(y) < 15)
  }

  @Test
  fun `neither does a sensor that's a little off`() {
    hold(10f) { Vector(.015f, 0f, .015f) }
    assertEquals(0, moves)
  }

  @Test
  fun `a quick turn doesn't trail behind`() {
    hold(.1f) { Vector(0f, 0f, 3f) }
    val far = abs(x)
    assertTrue("$far", far > 400)
    for (i in 1..50) pointer.turned(Vector(0f, 0f, 0f), null, 1_100_000_000L + i * 20_000_000L)
    assertTrue("How far it glides on: ${abs(x) - far}", abs(x) - far < far / 3)
  }

  @Test
  fun `the first reading, and one after a gap, only begin`() {
    pointer.turned(Vector(0f, 0f, 5f), null, 1_000_000_000)
    pointer.turned(Vector(0f, 0f, 5f), null, 2_000_000_000)
    assertEquals(0, moves)
    // Readings that go backwards in time aren't followed either.
    pointer.turned(Vector(0f, 0f, 5f), null, 1_500_000_000)
    assertEquals(0, moves)
  }

  @Test
  fun `each hold starts anew`() {
    hold(.2f) { Vector(0f, 0f, 2f) }
    pointer.stop()
    moves = 0
    pointer.turned(Vector(0f, 0f, 2f), null, 9_000_000_000)
    assertEquals(0, moves)
  }
}
