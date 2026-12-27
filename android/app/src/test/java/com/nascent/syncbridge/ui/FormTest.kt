package com.nascent.syncbridge.ui

import kotlin.math.PI
import kotlin.math.sqrt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Material's shapes are the ones of the pictures: design/m3.py has the same numbers. */
class FormTest {
  @Test
  fun `a scalloped shape is full at a scallop and its depth short between two`() {
    assertEquals(1.0, Form.Cookie9.edgeAt(0.0), 1e-9)
    assertEquals(.91, Form.Cookie9.edgeAt(PI / 9), 1e-9)
    assertEquals(.87, Form.Cookie6.edgeAt(PI / 6), 1e-9)
    assertEquals(.925, Form.Cookie12.edgeAt(PI / 12), 1e-9)
  }

  @Test
  fun `the soft square is fullest at its corners`() {
    assertEquals(.85, Form.Cookie4.edgeAt(0.0), 1e-9)
    assertEquals(1.0, Form.Cookie4.edgeAt(PI / 4), 1e-9)
  }

  @Test
  fun `the square reaches its sides, and its corners are round`() {
    assertEquals(1.0, Form.Square.edgeAt(0.0), 1e-9)
    assertEquals(1.0, Form.Square.edgeAt(PI / 2), 1e-9)
    // The corner's middle is 0.4 in from both sides, and it's 0.6 round.
    assertEquals(.4 * sqrt(2.0) + .6, Form.Square.edgeAt(PI / 4), 1e-9)
    // Where a side ends and the corner starts, both say the same.
    val turn = kotlin.math.atan(.4)
    assertEquals(Form.Square.edgeAt(turn - 1e-7), Form.Square.edgeAt(turn + 1e-7), 1e-5)
  }

  @Test
  fun `no shape leaves its room, and each comes round to where it started`() {
    for (form in Form.entries) {
      for (step in 0..720) {
        val angle = 2 * PI * step / 720
        val edge = form.edgeAt(angle)
        // Its furthest point to the side and upward is within half its size.
        assertTrue("$form at $angle", edge * kotlin.math.abs(kotlin.math.sin(angle)) <= 1 + 1e-9)
        assertTrue("$form at $angle", edge * kotlin.math.abs(kotlin.math.cos(angle)) <= 1 + 1e-9)
        assertTrue("$form at $angle", edge > .8)
      }
      assertEquals(form.edgeAt(0.0), form.edgeAt(2 * PI), 1e-9)
    }
  }
}
