package com.nascent.syncbridge.ui

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import com.nascent.syncbridge.ui.theme.Colours
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * What lies on a sheet in the Material theme, and what's left of the live colour on a soft ground,
 * for all four sets of colours in light and in dark. Words need 4.5 to 1, an icon and the handle
 * 3 to 1 (WCAG 2.2, 1.4.3 and 1.4.11).
 */
class MaterialSheetsTest {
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
  fun `words on a sheet can be read`() {
    check("A file's name", 4.5) { it.onSurface to it.surfaceContainerLow }
    check("What the computer wants, a size, an address", 4.5) { it.onSurfaceVariant to it.surfaceContainerLow }
    check("Why a file stopped", 4.5) { it.error to it.surfaceContainerLow }
    check("The live colour", 4.5) { it.primary to it.surfaceContainerLow }
  }

  @Test
  fun `the handle and the cross can be seen on a sheet`() {
    check("The handle", 3.0) { it.outline to it.surfaceContainerLow }
    check("The cross", 3.0) { it.onSurfaceVariant to it.surfaceContainerLow }
  }

  @Test
  fun `an icon in the live colour can be seen on a soft ground`() {
    // The folders on the way to the Screenshots folder, the picture's stand-in on Clipboard, the keyboard's icon while it's open.
    check("The icon", 3.0) { it.primary to it.secondaryContainer }
  }

  @Test
  fun `the scanning screen and the ring screen can be read in the dark side of every set`() {
    for (colours in Colours.entries) {
      val dark = colours.dark
      assertTrue(colours.name, contrast(dark.onSurface, dark.surface) >= 4.5)
      assertTrue(colours.name, contrast(dark.onSurfaceVariant, dark.surface) >= 4.5)
      assertTrue(colours.name, contrast(dark.onSurface, dark.surfaceContainerHighest) >= 4.5)
      assertTrue(colours.name, contrast(dark.primary, dark.surface) >= 3.0)
    }
    check("The phone on its shape", 3.0) { it.onPrimaryContainer to it.primaryContainer }
  }
}
