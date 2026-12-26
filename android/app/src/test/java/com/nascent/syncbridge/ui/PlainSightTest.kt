package com.nascent.syncbridge.ui

import org.junit.Assert.assertEquals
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
}
