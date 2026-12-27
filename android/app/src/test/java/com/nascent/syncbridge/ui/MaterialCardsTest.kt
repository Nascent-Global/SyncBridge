package com.nascent.syncbridge.ui

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import com.nascent.syncbridge.ui.theme.Colours
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * What Clipboard, Alerts and the remote lay on the grey of a card or a tile in the Material theme,
 * for all four sets of colours in light and in dark. Words need 4.5 to 1, an icon and the line
 * around a control 3 to 1 (WCAG 2.2, 1.4.3 and 1.4.11).
 */
class MaterialCardsTest {
  private fun contrast(front: Color, back: Color): Double {
    val (low, high) = listOf(front.luminance(), back.luminance()).sorted()
    return (high + .05) / (low + .05)
  }

  private fun check(what: String, needs: Double, pair: (ColorScheme) -> Pair<Color, Color>) {
    for (colours in Colours.entries) {
      for ((which, scheme) in listOf("light" to colours.light, "dark" to colours.dark)) {
        val (front, back) = pair(scheme)
        val is_ = contrast(front, back)
        assertTrue("$what in ${colours.name}, $which is %.2f to 1, and needs $needs".format(is_), is_ >= needs)
      }
    }
  }

  @Test
  fun `words on this phone's card, on a tile and in the search field can be read`() {
    check("Words on a tile", 4.5) { it.onSurface to it.surfaceContainerHigh }
    check("The time on this phone's card", 4.5) { it.onSurfaceVariant to it.surfaceContainerHigh }
    check("The live colour on a tile", 4.5) { it.primary to it.surfaceContainerHigh }
  }

  @Test
  fun `a send button that can't be pressed can still be seen`() {
    // It has no filling then: its icon and the line around it lie on the card.
    check("Its icon", 3.0) { it.onSurfaceVariant to it.surfaceContainerHigh }
    check("The line around it", 3.0) { it.outline to it.surfaceContainerHigh }
  }

  @Test
  fun `a switch that's off can be seen on a tile`() {
    check("Its line", 3.0) { it.outline to it.surfaceContainerHigh }
  }

  @Test
  fun `the wavy line and the volume's handle can be seen`() {
    check("The live colour on the computer's card", 3.0) { it.primary to it.primaryContainer }
    check("The handle on the page", 3.0) { it.primary to it.surface }
    check("The muted handle on the page", 3.0) { it.outline to it.surface }
  }
}
