package com.nascent.syncbridge.connect

import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Problem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The words for a pairing that didn't work, while this phone has a computer already. */
class ProblemTest {
  @Test
  fun `each has a reason, and none says twice that it didn't work`() {
    for (problem in Problem.entries) {
      assertTrue(problem.name, problem.reasons().isNotEmpty())
      assertFalse(problem.name, R.string.failed_other in problem.reasons())
    }
  }

  @Test
  fun `the reason is the one that the failure screens give`() {
    assertEquals(listOf(R.string.failed_code, R.string.failed_code_detail), Problem.BadCode.reasons())
    assertEquals(listOf(R.string.failed_outside_detail), Problem.Outside.reasons())
  }
}
