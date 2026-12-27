package com.nascent.syncbridge.link

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When the computer hears that a notification is gone. Time only passes when a test says so. */
class PassedAlertsTest {
  private class Task(val at: Long, val run: () -> Unit)

  private var now = 0L
  private val tasks = mutableListOf<Task>()
  private val gone = mutableListOf<String>()
  private val alerts = PassedAlerts(
    later = { wait, then ->
      val task = Task(now + wait, then)
      tasks += task
      val stop = { tasks -= task }
      stop
    },
    onGone = { gone += it },
  ).apply { belongTo("mac") }

  private fun pass(time: Long) {
    now += time
    tasks.filter { it.at <= now }.forEach {
      tasks -= it
      it.run()
    }
  }

  /** The phone shows it, as the listener reports it. True if it has to be sent. */
  private fun post(key: String, words: String, arrives: Boolean = true): Boolean {
    alerts.isHere(key)
    if (!alerts.isNew(key, words)) return false
    alerts.say(key, words, arrives)
    return true
  }

  @Test
  fun `one that's taken away is gone after two seconds, once`() {
    assertTrue(post("a", "Hi"))
    alerts.remove("a")
    pass(1_999)
    assertEquals(emptyList<String>(), gone)
    pass(1)
    pass(10_000)
    assertEquals(listOf("a"), gone)
  }

  @Test
  fun `one that's posted anew at once is an update`() {
    post("a", "1 of 3")
    for (step in listOf("2 of 3", "3 of 3")) {
      alerts.remove("a")
      pass(1_000)
      assertTrue(post("a", step))
    }
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
    // It can still be read afterwards.
    alerts.remove("a")
    pass(2_000)
    assertEquals(listOf("a"), gone)
  }

  @Test
  fun `the same words posted anew at once aren't sent again`() {
    post("a", "Hi")
    alerts.remove("a")
    pass(500)
    assertFalse(post("a", "Hi"))
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
  }

  @Test
  fun `one that's back but isn't passed on this time isn't gone`() {
    post("a", "Hi")
    alerts.remove("a")
    alerts.isHere("a")
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
  }

  @Test
  fun `after it's gone, the same one is new`() {
    post("a", "Hi")
    alerts.remove("a")
    pass(2_000)
    assertTrue(post("a", "Hi"))
    alerts.remove("a")
    pass(2_000)
    assertEquals(listOf("a", "a"), gone)
  }

  @Test
  fun `one that never reached the computer isn't mentioned`() {
    alerts.remove("never seen")
    post("away", "Hi", arrives = false)
    alerts.remove("away")
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
  }

  @Test
  fun `one whose first words arrived is, even if the last ones didn't`() {
    post("a", "Hi")
    post("a", "Hi again", arrives = false)
    alerts.remove("a")
    pass(2_000)
    assertEquals(listOf("a"), gone)
  }

  @Test
  fun `nothing is gone when the listener stops, also not what was waiting`() {
    post("a", "Hi")
    post("b", "Hi")
    alerts.remove("a")
    alerts.forget()
    alerts.remove("b")
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
  }

  @Test
  fun `one that's dropped isn't gone, and is new later`() {
    post("a", "Hi")
    alerts.remove("a")
    alerts.drop("a")
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
    assertTrue(post("a", "Hi"))
  }

  @Test
  fun `another computer hears nothing about what it never got`() {
    post("a", "Hi")
    post("b", "Hi")
    alerts.remove("a")
    alerts.belongTo("other")
    alerts.remove("b")
    pass(10_000)
    assertEquals(emptyList<String>(), gone)
  }

  @Test
  fun `only so many are remembered, and the newest stay`() {
    for (i in 0..200) post("$i", "Hi")
    alerts.remove("0")
    alerts.remove("200")
    pass(2_000)
    assertEquals(listOf("200"), gone)
  }

  @Test
  fun `only what the computer has can be closed from there`() {
    alerts.say("there", "a", isPassedOn = true)
    alerts.say("here", "b", isPassedOn = false)
    assertTrue(alerts.isPassedOn("there"))
    assertFalse(alerts.isPassedOn("here"))
    assertFalse(alerts.isPassedOn("made up"))
    // Closed there, it isn't reported back as gone, and can't be closed twice.
    alerts.drop("there")
    pass(GONE_AFTER)
    assertEquals(emptyList<String>(), gone)
    assertFalse(alerts.isPassedOn("there"))
    // Another computer never had any of them.
    alerts.say("there", "a", isPassedOn = true)
    alerts.belongTo("linux")
    assertFalse(alerts.isPassedOn("there"))
  }
}
