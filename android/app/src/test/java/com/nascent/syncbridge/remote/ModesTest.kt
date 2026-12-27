package com.nascent.syncbridge.remote

import org.junit.Assert.assertEquals
import org.junit.Test

/** Which modes the remote has, the volume bar, and the clock and the line on Slides. */
class ModesTest {
  @Test
  fun `media is only there with its keys`() {
    assertEquals(listOf(Mode.Trackpad, Mode.Slides), modes(takesMedia = false))
    assertEquals(listOf(Mode.Trackpad, Mode.Slides, Mode.Media), modes(takesMedia = true))
  }

  @Test
  fun `the bar goes from one end to the other, and no further`() {
    assertEquals(0, levelAt(0f, 200f))
    assertEquals(50, levelAt(100f, 200f))
    assertEquals(100, levelAt(200f, 200f))
    assertEquals(0, levelAt(-30f, 200f))
    assertEquals(100, levelAt(500f, 200f))
    assertEquals("From the right", 75, levelAt(50f, 200f, isRightToLeft = true))
    assertEquals("Before it has a size", 0, levelAt(5f, 0f))
  }

  @Test
  fun `the volume keys go in steps, up to the ends`() {
    assertEquals(67, stepped(62, isUp = true))
    assertEquals(57, stepped(62, isUp = false))
    assertEquals(100, stepped(98, isUp = true))
    assertEquals(0, stepped(3, isUp = false))
  }

  @Test
  fun `while a finger moves the bar, the computer doesn't`() {
    assertEquals(80, shownLevel(mine = 80, theirs = 62))
    assertEquals(62, shownLevel(mine = null, theirs = 62))
    assertEquals(null, shownLevel(mine = null, theirs = null))
  }

  @Test
  fun `the clock can be read for a long talk too`() {
    assertEquals("0:00", clock(0))
    assertEquals("0:09", clock(9_999))
    assertEquals("12:47", clock(767_000))
    assertEquals("1:02:03", clock(3_723_000))
    assertEquals("The phone's clock was set back", "0:00", clock(-5_000))
  }

  @Test
  fun `one line at a time, and the one that teaches never again`() {
    assertEquals(Says.Teaches, says(isPointing = false, hasPointed = false, isJustOff = false))
    assertEquals(Says.Pointing, says(isPointing = true, hasPointed = true, isJustOff = false))
    assertEquals(Says.JustOff, says(isPointing = false, hasPointed = true, isJustOff = true))
    assertEquals(Says.Nothing, says(isPointing = false, hasPointed = true, isJustOff = false))
  }
}
