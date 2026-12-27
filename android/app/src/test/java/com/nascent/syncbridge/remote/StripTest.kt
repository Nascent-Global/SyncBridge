package com.nascent.syncbridge.remote

import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.Wire
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The strip beside Material's trackpad: one finger on it scrolls, and does nothing else. */
class StripTest {
  /** Writes down what arrives. */
  private class Computer : Wire {
    var moved = 0
    var presses = 0
    var scrolled = 0f to 0f

    override fun movePointer(dx: Float, dy: Float) {
      moved++
    }

    override fun scroll(dx: Float, dy: Float) {
      scrolled = scrolled.first + dx to scrolled.second + dy
    }

    override fun press(what: Press, isDown: Boolean) {
      presses++
    }

    override fun stillDown() = Unit
  }

  private val computer = Computer()
  private val strip = Strip(Hand(computer))
  private var time = 0L

  private fun touch(y: Float?, id: Long = 1, after: Long = 8) {
    time += after
    strip.touch(if (y == null) null else id, y ?: 0f, time)
  }

  @Test
  fun `a finger that goes down the strip scrolls down, and one that goes up scrolls up`() {
    touch(100f)
    touch(110f)
    touch(130f)
    assertTrue(computer.scrolled.second >= 30f)
    val down = computer.scrolled.second
    touch(100f)
    assertTrue(computer.scrolled.second < down)
  }

  @Test
  fun `it only ever scrolls up and down`() {
    touch(100f)
    for (step in 1..20) touch(100f + step * 7)
    touch(null)
    assertEquals(0f, computer.scrolled.first, 0f)
    assertEquals(0, computer.moved)
    assertEquals(0, computer.presses)
  }

  @Test
  fun `a tap on the strip is nothing`() {
    touch(100f)
    touch(null, after = 60)
    assertEquals(0f to 0f, computer.scrolled)
    assertEquals(0, computer.presses)
  }

  @Test
  fun `it scrolls at least as far as the finger goes, and no more than three times that`() {
    touch(0f)
    for (step in 1..30) touch(step * 10f)
    assertTrue(computer.scrolled.second >= 300f)
    assertTrue(computer.scrolled.second <= 900f)
  }

  @Test
  fun `a finger that comes back starts anew, so nothing jumps`() {
    touch(100f)
    touch(120f)
    touch(null)
    val before = computer.scrolled.second
    // Down again far from where it left.
    touch(400f)
    assertEquals(before, computer.scrolled.second, 0f)
    touch(410f)
    assertTrue(computer.scrolled.second - before in 10f..30f)
  }

  @Test
  fun `another finger starts anew too`() {
    touch(100f, id = 1)
    touch(120f, id = 1)
    val before = computer.scrolled.second
    touch(500f, id = 2)
    assertEquals(before, computer.scrolled.second, 0f)
  }
}
