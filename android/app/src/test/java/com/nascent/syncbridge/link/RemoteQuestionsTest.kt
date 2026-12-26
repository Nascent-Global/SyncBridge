package com.nascent.syncbridge.link

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When the button that asks for the remote can work. */
class RemoteQuestionsTest {
  private var now = 5_000L
  private val questions = RemoteQuestions { now }

  @Test
  fun `the first question gets through`() = assertEquals(0, questions.wait())

  @Test
  fun `after a no it takes 30 seconds, from when the no arrived`() {
    questions.answered(isNo = true)
    assertEquals(30_000, questions.wait())
    now += 29_999
    assertEquals(1, questions.wait())
    assertTrue(questions.isRefused)
    now += 1
    assertEquals(0, questions.wait())
    assertFalse(questions.isRefused)
  }

  @Test
  fun `after a yes or no answer at all it can be asked right away`() {
    questions.answered(isNo = false)
    assertEquals(0, questions.wait())
  }

  @Test
  fun `the seventh in a minute has to wait for the first to be a minute old`() {
    repeat(6) {
      assertEquals(0, questions.wait())
      questions.answered(isNo = false)
      now += 1_000
    }
    assertEquals(54_000, questions.wait())
    now += 54_000
    assertEquals(0, questions.wait())
    // And then for the second one.
    questions.answered(isNo = false)
    assertEquals(1_000, questions.wait())
  }

  @Test
  fun `another computer counts anew`() {
    questions.answered(isNo = true)
    questions.forget()
    assertEquals(0, questions.wait())
  }
}
