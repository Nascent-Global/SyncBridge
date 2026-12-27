package com.nascent.syncbridge.home

import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Form
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** How the computer's card on Material's Home shows how things stand. */
class MaterialHomeTest {
  @Test
  fun `here, the computer is scalloped and lit on its own colour`() {
    assertEquals(Hero(Form.Cookie9, isGrey = false, isLit = true, isDim = false), heroOf(Reach.Here))
  }

  @Test
  fun `while it's looked for again, only the screen dims`() {
    val here = heroOf(Reach.Here)
    val looking = heroOf(Reach.Reconnecting)
    assertTrue(looking.isDim)
    // The card keeps its shape and its colour, so a short interruption doesn't make the page jump.
    assertEquals(here.form, looking.form)
    assertEquals(here.isGrey, looking.isGrey)
  }

  @Test
  fun `away, it's a plain square on grey with a dark screen`() {
    val away = heroOf(Reach.Away)
    assertEquals(Form.Square, away.form)
    assertTrue(away.isGrey)
    assertFalse(away.isLit)
  }

  @Test
  fun `the card is grey only when the computer is away, and lit only when it isn't`() {
    for (reach in Reach.entries) {
      assertEquals(reach == Reach.Away, heroOf(reach).isGrey)
      assertEquals(reach != Reach.Away, heroOf(reach).isLit)
    }
  }
}
