package com.nascent.syncbridge.remote

import com.nascent.syncbridge.ui.Form
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What Material's remote draws by rule: the shape of the round control on Slides, and the parts of the volume's bar. */
class MaterialRemoteTest {
  @Test
  fun `the round control is round at rest and scalloped while it's held`() {
    assertEquals(Form.Circle, pointForm(isHeld = false, isStill = false))
    assertEquals(Form.Cookie9, pointForm(isHeld = true, isStill = false))
  }

  @Test
  fun `when nothing should move it stays round, held or not`() {
    assertEquals(Form.Circle, pointForm(isHeld = false, isStill = true))
    assertEquals(Form.Circle, pointForm(isHeld = true, isStill = true))
  }

  private val wide = 180f

  @Test
  fun `at nothing the bar has no filled part, and at all of it no rest`() {
    assertEquals(0f, barParts(0, wide).filled, 0f)
    assertEquals(wide, barParts(100, wide).rest, 0f)
  }

  @Test
  fun `the handle stands where the level is, so a tap sets it under the finger`() {
    for (level in 5..95 step 5) {
      val handle = barParts(level, wide).handle
      assertEquals(level, levelAt(handle, wide))
    }
  }

  @Test
  fun `the handle is whole on the bar at every level`() {
    for (level in 0..100) {
      val handle = barParts(level, wide).handle
      assertTrue("$level", handle - HANDLE / 2 >= 0f && handle + HANDLE / 2 <= wide)
    }
  }

  @Test
  fun `the filled part, the handle and the rest never lie on each other, and there's room beside the handle`() {
    for (level in 0..100) {
      val parts = barParts(level, wide)
      assertTrue("$level", parts.filled <= parts.handle - HANDLE / 2)
      assertTrue("$level", parts.rest >= parts.handle + HANDLE / 2)
      // Unless the part would begin before the bar does, or end after it.
      if (parts.filled > 0f) assertEquals("$level", BESIDE_HANDLE, parts.handle - HANDLE / 2 - parts.filled, 1e-3f)
      if (parts.rest < wide) assertEquals("$level", BESIDE_HANDLE, parts.rest - parts.handle - HANDLE / 2, 1e-3f)
    }
  }

  @Test
  fun `the filled part grows with the level and the rest shrinks`() {
    var before = barParts(0, wide)
    for (level in 1..100) {
      val now = barParts(level, wide)
      assertTrue("$level", now.filled >= before.filled && now.rest >= before.rest)
      before = now
    }
    assertTrue(barParts(100, wide).filled > barParts(0, wide).filled)
  }

  @Test
  fun `a level outside of 0 to 100 and a bar with no width do no harm`() {
    assertEquals(barParts(0, wide), barParts(-20, wide))
    assertEquals(barParts(100, wide), barParts(140, wide))
    val none = barParts(50, 0f)
    assertTrue(none.filled == 0f && none.rest <= none.handle + HANDLE / 2 + BESIDE_HANDLE)
  }
}
