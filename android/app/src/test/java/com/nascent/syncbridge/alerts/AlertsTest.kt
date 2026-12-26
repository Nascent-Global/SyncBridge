package com.nascent.syncbridge.alerts

import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test

/** What the Alerts tab shows, and what its search finds. */
class AlertsTest {
  private val apps = listOf("Calendar", "Café Finder", "Files", "Gmail", "Mail", "Maps", "WhatsApp", "Übersetzer").map { App(it, "Main", it, "1") }

  private fun found(typed: String) = matching(apps, typed).map { it.name }

  @Test
  fun `off teaches, not allowed says so, and on proves it`() {
    assertEquals(Alerts.Off, alerts(shows = false, needAccess = false))
    assertEquals(Alerts.NotAllowed, alerts(shows = false, needAccess = true))
    assertEquals(Alerts.On, alerts(shows = true, needAccess = false))
  }

  @Test
  fun `only apps that are still there count as off`() {
    assertEquals(1, howManyOff(setOf("a", "gone"), listOf("a", "b")))
    assertEquals(0, howManyOff(emptySet(), listOf("a", "b")))
    // Until the apps are known, what was chosen is all there is to go by.
    assertEquals(2, howManyOff(setOf("a", "gone"), null))
  }

  @Test
  fun `nothing typed shows all of them`() {
    assertSame(apps, matching(apps, ""))
    assertSame(apps, matching(apps, "  "))
  }

  @Test
  fun `every letter narrows it down, in the same order`() {
    assertEquals(listOf("Gmail", "Mail", "Maps"), found("ma"))
    assertEquals(listOf("Gmail", "Mail"), found("mai"))
    assertEquals(listOf("Gmail"), found("gmai"))
    assertEquals(emptyList<String>(), found("gmaix"))
  }

  @Test
  fun `capitals, accents and room around it don't matter`() {
    assertEquals(listOf("Café Finder"), found("cafe"))
    assertEquals(listOf("Café Finder"), found(" CAFÉ f"))
    assertEquals(listOf("Übersetzer"), found("uber"))
  }

  @Test
  fun `signs are only signs`() = assertEquals(emptyList<String>(), found(".*"))
}
