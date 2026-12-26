package com.nascent.syncbridge.alerts

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test

/** The list of apps is kept, and only what changed is asked for again: asking is what took seconds. */
class PhoneAppsTest {
  private class Found(val id: String, val name: String, val version: String = "1")

  private val asked = mutableListOf<String>()

  private fun look(known: List<App>, vararg found: Found) = runBlocking {
    renew(known, found.toList(), { it.id }, { it.version }) { fresh ->
      fresh.map {
        asked += it.id
        App(it.id, "Main", it.name, it.version)
      }
    }
  }

  @Test
  fun `the first look asks for all of them, by name`() {
    val all = look(emptyList(), Found("b", "Zebra"), Found("a", "apple"), Found("c", "Mail"))
    assertEquals(listOf("apple", "Mail", "Zebra"), all.map { it.name })
    assertEquals(3, asked.size)
  }

  @Test
  fun `looking again asks for nothing, and keeps each one with its icon`() {
    val before = look(emptyList(), Found("a", "Mail"), Found("b", "Notes"))
    asked.clear()
    val after = look(before, Found("b", "Notes"), Found("a", "Mail"))
    assertEquals(emptyList<String>(), asked)
    before.zip(after).forEach { (one, other) -> assertSame(one, other) }
    assertEquals(before, after)
  }

  @Test
  fun `only a new and an updated one are asked for, and one that's gone goes`() {
    val before = look(emptyList(), Found("a", "Mail"), Found("b", "Notes"), Found("c", "Old"))
    asked.clear()
    val after = look(before, Found("a", "Mail"), Found("b", "Notes", version = "2"), Found("d", "Beta"))
    assertEquals(listOf("b", "d"), asked)
    assertEquals(listOf("Beta", "Mail", "Notes"), after.map { it.name })
    assertSame(before.first { it.id == "a" }, after.first { it.id == "a" })
    assertNotSame(before.first { it.id == "b" }, after.first { it.id == "b" })
  }
}
