package com.nascent.syncbridge.ui

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import com.nascent.syncbridge.ui.theme.Colours
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Works out the contrast of what lies on what in the Material theme, for all four sets of colours,
 * in light and in dark. Words need 4.5 to 1 and the line around a control needs 3 to 1 (WCAG 2.2,
 * 1.4.3 and 1.4.11). The colours themselves are written by a script, so this is what holds them
 * to the numbers.
 */
class MaterialColoursTest {
  private fun contrast(front: Color, back: Color): Double {
    val (low, high) = listOf(front.luminance(), back.luminance()).sorted()
    return (high + .05) / (low + .05)
  }

  /** Every set, light and dark, with a name to say which one failed. */
  private val all = Colours.entries.flatMap { listOf("${it.name}, light" to it.light, "${it.name}, dark" to it.dark) }

  private fun check(what: String, needs: Double, pair: (ColorScheme) -> Pair<Color, Color>) {
    for ((which, scheme) in all) {
      val (front, back) = pair(scheme)
      val is_ = contrast(front, back)
      assertTrue("$what in $which is %.2f to 1, and needs $needs".format(is_), is_ >= needs)
    }
  }

  /** The page, a group on it, and the grey card. */
  private val grounds: List<Pair<String, (ColorScheme) -> Color>> = listOf(
    "the page" to { it.surface },
    "a group" to { it.surfaceContainer },
    "the grey card" to { it.surfaceContainerHighest },
  )

  @Test
  fun `words can be read`() {
    for ((ground, of) in grounds) {
      check("Words on $ground", 4.5) { it.onSurface to of(it) }
      check("Second lines on $ground", 4.5) { it.onSurfaceVariant to of(it) }
      check("The live colour on $ground", 4.5) { it.primary to of(it) }
    }
    check("Words on a filled button", 4.5) { it.onPrimary to it.primary }
    check("Words on the computer's colour", 4.5) { it.onPrimaryContainer to it.primaryContainer }
    check("Words on a soft button", 4.5) { it.onSecondaryContainer to it.secondaryContainer }
    check("Words on what needs you", 4.5) { it.onTertiaryContainer to it.tertiaryContainer }
  }

  @Test
  fun `what went wrong can be read`() {
    check("An error on the page", 4.5) { it.error to it.surface }
    check("An error on a group", 4.5) { it.error to it.surfaceContainer }
    check("Words on an error's ground", 4.5) { it.onErrorContainer to it.errorContainer }
  }

  @Test
  fun `the line around a control can be seen`() {
    check("An outline on the page", 3.0) { it.outline to it.surface }
    check("An outline on a group", 3.0) { it.outline to it.surfaceContainer }
  }
}
