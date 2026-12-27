package com.nascent.syncbridge.link

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When a tap on a notification counts: "Open", "Allow", and the offer of a screenshot. */
class PostedTest {
  @Test
  fun `only once it was there for a second`() {
    for (soon in listOf(0L, 300L, 999L)) assertFalse("$soon", wasRead(posted = 70_000, now = 70_000 + soon))
    assertTrue(wasRead(posted = 70_000, now = 71_000))
    assertTrue(wasRead(posted = 70_000, now = 900_000))
    assertTrue("Posted right after the phone started", wasRead(posted = 0, now = 1_000))
  }

  @Test
  fun `never without a time, or with one that's still to come`() {
    assertFalse(wasRead(posted = -1, now = 900_000))
    assertFalse(wasRead(posted = 900_000, now = 70_000))
  }
}
