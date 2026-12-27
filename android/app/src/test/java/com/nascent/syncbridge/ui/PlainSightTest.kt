package com.nascent.syncbridge.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When other apps' windows go, and when they come back. */
class PlainSightTest {
  private val hidden = mutableListOf<Boolean>()
  private val sight = PlainSight { hidden += it }

  @Test
  fun `they come back with the last one that needs them gone`() {
    sight.begin()
    sight.begin()
    sight.end()
    assertEquals(listOf(true), hidden)
    sight.end()
    assertEquals(listOf(true, false), hidden)
  }

  @Test
  fun `one screen can take over from another, in either order`() {
    // The new one is there before the old one has faded out.
    sight.begin()
    sight.begin()
    sight.end()
    assertEquals(listOf(true), hidden)
    sight.end()
    // The app goes to the background and comes back.
    sight.begin()
    assertEquals(listOf(true, false, true), hidden)
  }

  @Test
  fun `a yes counts after a second in sight, and starts anew after coming back`() {
    assertFalse("Not in sight", isLongEnough(null, 5_000))
    for (soon in listOf(0L, 600L, 999L)) assertFalse(isLongEnough(5_000, 5_000 + soon))
    assertTrue(isLongEnough(5_000, 6_000))
    // Left at 7 seconds and brought back at 60: what was before doesn't count.
    assertFalse(isLongEnough(60_000, 60_500))
  }

  private var now = 0L
  private val question = InSight { now }

  @Test
  fun `the second begins when a question is uncovered, not when it came`() {
    question.changed(isInFront = true, isCovered = true)
    now = 5_000
    assertFalse("The ring lay over it", question.mayAnswer)
    question.changed(isInFront = true, isCovered = false)
    assertFalse("The thumb that stopped the ring", question.mayAnswer)
    now = 5_999
    assertFalse(question.mayAnswer)
    now = 6_000
    assertTrue(question.mayAnswer)
  }

  @Test
  fun `covered or left again, it begins anew`() {
    question.changed(isInFront = true, isCovered = false)
    now = 2_000
    assertTrue(question.mayAnswer)
    // Hearing the same once more changes nothing.
    question.changed(isInFront = true, isCovered = false)
    assertTrue(question.mayAnswer)
    question.changed(isInFront = true, isCovered = true)
    assertFalse(question.mayAnswer)
    question.changed(isInFront = true, isCovered = false)
    assertFalse(question.mayAnswer)
    now = 4_000
    question.changed(isInFront = false, isCovered = false)
    question.changed(isInFront = true, isCovered = false)
    assertFalse(question.mayAnswer)
  }

  @Test
  fun `only what lies higher covers, until the last of it is gone`() {
    val layers = Layers()
    assertFalse(layers.isCovered(0))
    layers.cover(3)
    layers.cover(5)
    assertTrue(layers.isCovered(0))
    assertTrue("The alerts question under the ring", layers.isCovered(3))
    assertFalse("The ring itself", layers.isCovered(5))
    layers.uncover(5)
    assertFalse(layers.isCovered(3))
    assertTrue(layers.isCovered(0))
    layers.uncover(3)
    assertFalse(layers.isCovered(0))
  }
}
