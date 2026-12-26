package com.nascent.syncbridge.files

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When the papers on Files show by themselves what they do. */
class NudgeTest {
  @Test
  fun `three times at most, and never after a file was sent`() {
    for (times in 0..2) assertTrue(nudges(times, hasSent = false))
    assertFalse(nudges(3, hasSent = false))
    for (times in 0..3) assertFalse(nudges(times, hasSent = true))
  }

  @Test
  fun `the slot only joins in the first time`() {
    assertTrue(peeks(0))
    for (times in 1..3) assertFalse(peeks(times))
  }
}
