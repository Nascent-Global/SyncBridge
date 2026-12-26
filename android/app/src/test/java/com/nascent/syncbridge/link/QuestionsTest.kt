package com.nascent.syncbridge.link

import com.nascent.syncbridge.engine.RemoteAnswer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The two questions between the devices: this phone's alerts, and the remote. */
class QuestionsTest {
  /** What the computer heard, in order. */
  private val heard = mutableListOf<String>()
  private val alerts = AlertsTalk(tell = { heard += if (it) "on" else "off" }, answer = { heard += if (it) "yes" else "no" })
  private val clean = RemoteQuestion()

  @Test
  fun `a yes only goes once alerts are really on, and after that was said`() {
    alerts.asked(areOn = false)
    assertTrue(alerts.isAsked)
    assertTrue(alerts.tapped(yes = true))
    assertFalse(alerts.isAsked)
    alerts.stand(areOn = false)
    assertEquals(listOf("off"), heard)
    alerts.stand(areOn = true)
    alerts.stand(areOn = true)
    assertEquals(listOf("off", "on", "yes"), heard)
  }

  @Test
  fun `a no goes at once`() {
    alerts.asked(areOn = false)
    alerts.tapped(yes = false)
    alerts.stand(areOn = true)
    assertEquals(listOf("off", "no", "on"), heard)
  }

  @Test
  fun `switched on another way while it's open is a yes too`() {
    alerts.asked(areOn = false)
    alerts.stand(areOn = true)
    assertEquals(listOf("off", "on", "yes"), heard)
    assertFalse(alerts.isAsked)
    // Also when that happened just before the question got here.
    alerts.asked(areOn = true)
    assertEquals(listOf("off", "on", "yes", "yes"), heard)
    assertFalse(alerts.isAsked)
  }

  @Test
  fun `a question that was taken away is never answered`() {
    alerts.asked(areOn = false)
    alerts.over()
    assertFalse(alerts.tapped(yes = true))
    alerts.stand(areOn = true)
    assertEquals("Too late to tap", listOf("off", "on"), heard)

    alerts.stand(areOn = false)
    alerts.asked(areOn = false)
    alerts.tapped(yes = true)
    alerts.over()
    alerts.stand(areOn = true)
    assertEquals("Tapped in time, allowed too late", listOf("off", "on", "off", "on"), heard)
  }

  @Test
  fun `switched off again before the phone allowed it`() {
    alerts.asked(areOn = false)
    alerts.tapped(yes = true)
    alerts.switchedOff()
    alerts.stand(areOn = true)
    assertEquals(listOf("off", "no", "on"), heard)
  }

  @Test
  fun `another computer hears that alerts are off, and gets no old answer`() {
    alerts.stand(areOn = true)
    alerts.startOver(areOn = false)
    alerts.startOver(areOn = false)
    assertEquals("Said anew each time", listOf("on", "off", "off"), heard)
    for (yes in listOf(true, false)) {
      // Each round begins with alerts off, and said so.
      alerts.stand(areOn = false)
      heard.clear()
      alerts.asked(areOn = false)
      if (yes) alerts.tapped(yes = true)
      alerts.startOver(areOn = false)
      alerts.stand(areOn = true)
      assertEquals(listOf("off", "on"), heard)
    }
  }

  @Test
  fun `a computer that had alerts before hears that they're on, and that isn't an answer`() {
    alerts.stand(areOn = true)
    alerts.asked(areOn = false)
    heard.clear()
    alerts.startOver(areOn = true)
    assertEquals(listOf("on"), heard)
  }

  @Test
  fun `the wait after a no only turns the button off`() {
    val refused = clean.copy(isOpen = true).answered(RemoteAnswer.NO, 30u)
    assertEquals(Remote.SaidNo, refused.whyNot)
    assertFalse(refused.canAsk)
    assertEquals(clean, refused.waited())
    for (answer in RemoteAnswer.entries) assertEquals(clean, clean.copy(isOpen = true).answered(answer, 0u))
  }

  @Test
  fun `a no is forgotten while the computer is away, its wait isn't`() {
    val left = clean.answered(RemoteAnswer.NO, 30u).left()
    assertEquals(Remote.NotAllowed, left.whyNot)
    assertFalse(left.canAsk)
  }

  @Test
  fun `the tab tries again when the computer begins to allow it, and only a tab that says it isn't`() {
    val says = setOf(Remote.NotAllowed, Remote.Asked, Remote.SaidNo, Remote.Unanswered, Remote.Ended)
    for (remote in Remote.entries) {
      for (before in listOf(null, false)) assertEquals("$remote", remote in says, triesAgain(remote, before, now = true))
      assertFalse("Said before", triesAgain(remote, before = true, now = true))
      for (now in listOf(null, false)) assertFalse(triesAgain(remote, before = null, now = now))
    }
  }

  @Test
  fun `after a change of computer a tab starts anew, and one that isn't there stays away`() {
    for (remote in Remote.entries) assertEquals(if (remote == Remote.Off) Remote.Off else Remote.Lost, afterChange(remote))
  }
}
