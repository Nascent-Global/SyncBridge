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
}
