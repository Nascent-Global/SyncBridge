package com.nascent.syncbridge.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import com.nascent.syncbridge.ui.theme.DarkLook
import com.nascent.syncbridge.ui.theme.LightLook
import com.nascent.syncbridge.ui.theme.Look
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Works out the contrast of what lies on what, for both looks. The numbers are those of DESIGN.md, 6.1. */
class LookTest {
  private fun contrast(front: Color, back: Color): Double {
    val (low, high) = listOf(front.compositeOver(back).luminance(), back.luminance()).sorted()
    return (high + .05) / (low + .05)
  }

  /** What [light] and [dark] say it is, and never less than it [needs]. */
  private fun check(what: String, light: Double, dark: Double, needs: Double, pair: (Look) -> Pair<Color, Color>) {
    for ((look, said) in listOf(LightLook to light, DarkLook to dark)) {
      val (front, back) = pair(look)
      val is_ = contrast(front, back)
      assertEquals("$what, dark ${look.isDark}", said, is_, .1)
      assertTrue(what, is_ >= needs)
    }
  }

  @Test
  fun `words can be read`() {
    check("Text on surface", 19.5, 12.9, 4.5) { it.text to it.front }
    check("Text on ground", 13.9, 10.9, 4.5) { it.text to it.back }
    check("Text on raised", 19.5, 8.9, 4.5) { it.text to it.raised }
    check("Text on the computer's card", 13.9, 7.6, 4.5) { it.text to it.fromComputer }
    check("Text on a control", 16.8, 9.2, 4.5) { it.text to it.soft.compositeOver(it.front) }
    check("Soft text on surface", 6.5, 8.7, 4.5) { it.quiet to it.front }
    check("Soft text on ground", 4.7, 7.3, 4.5) { it.quiet to it.back }
    check("Soft text on the computer's card", 4.7, 5.2, 4.5) { it.quiet to it.fromComputer }
    check("Words on grey", 8.2, 7.7, 4.5) { it.greyText to it.grey }
    check("Accent on surface", 6.4, 8.1, 4.5) { it.accent to it.front }
    check("Accent on ground", 4.6, 6.8, 4.5) { it.accent to it.back }
    check("Accent on the computer's card", 4.6, 4.8, 4.5) { it.accent to it.fromComputer }
    check("Accent on the phone's card", 5.5, 6.8, 4.5) { it.accent to it.fromPhone }
    check("Words on fill", 6.4, 6.4, 4.5) { it.onFill to it.fill }
    check("Small words on fill", 5.1, 5.1, 4.5) { it.onFill.copy(alpha = .85f) to it.fill }
    check("Danger on surface", 6.5, 8.3, 4.5) { it.danger to it.front }
    check("A tab that isn't chosen", 8.0, 7.5, 4.5) { it.text.copy(alpha = .72f) to it.front }
    check("The chosen tab on its indicator", 5.2, 5.9, 4.5) { it.accent to it.accent.copy(alpha = .14f).compositeOver(it.front) }
  }

  @Test
  fun `the parts of controls can be seen`() {
    check("A switch that's on", 6.4, 8.1, 3.0) { it.accent to it.front }
    check("Its knob", 6.4, 8.1, 3.0) { it.knob to it.accent }
    check("A switch that's off", 4.6, 5.0, 3.0) { it.off to it.front }
  }

  @Test
  fun `what isn't in the table can be read too`() {
    for (look in listOf(LightLook, DarkLook)) {
      val control = look.soft.compositeOver(look.front)
      assertTrue("Search apps", contrast(look.quiet, control) >= 4.5)
      assertTrue("How many more on Home's card", contrast(look.accent, control) >= 4.5)
      assertTrue("Why, in a question", contrast(look.quiet, look.raised) >= 4.5)
      assertTrue("Disconnect in its question", contrast(look.danger, look.faint.compositeOver(look.raised)) >= 4.5)
      assertTrue("Danger on a sheet", contrast(look.danger, look.raised) >= 4.5)
      assertTrue("A send icon that's off", contrast(look.accent.copy(alpha = OFF), look.fromPhone) >= 3)
      assertTrue("The hint on the remote's pad", contrast(look.quiet, look.faint.compositeOver(look.front)) >= 4.5)
    }
  }
}
