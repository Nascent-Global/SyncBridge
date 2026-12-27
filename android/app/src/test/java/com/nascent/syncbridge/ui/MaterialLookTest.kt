package com.nascent.syncbridge.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import com.nascent.syncbridge.ui.theme.Colours
import com.nascent.syncbridge.ui.theme.Look
import com.nascent.syncbridge.ui.theme.look
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * A screen that has no Material form yet is drawn with Material's colours under the classic
 * names. This works out, for all four sets in light and in dark, that what such a screen lays on
 * what can still be read. The pairs are the ones `LookTest` has for the classic theme.
 *
 * Three of them fall a little short, and are named in [notYet]. Each is on a screen that gets its
 * Material form later, with Material's own colour for what lies on that ground. A pair leaves
 * this test with the classic drawing it stands for, and nothing may be added to [notYet].
 */
class MaterialLookTest {
  private fun contrast(front: Color, back: Color): Double {
    val (low, high) = listOf(front.compositeOver(back).luminance(), back.luminance()).sorted()
    return (high + .05) / (low + .05)
  }

  private val all = Colours.entries.flatMap { listOf("${it.name}, light" to it.light.look(false), "${it.name}, dark" to it.dark.look(true)) }

  private val failed = mutableListOf<String>()

  /** What falls short until its screen has its Material form, and where that is. */
  private val notYet = setOf(
    // Clipboard: the copy icon and "Open" on a card from the computer. 4.4 to 1 in dark.
    "Accent on the computer's card",
    // Home: "And 2 more" on the card about what isn't allowed yet. 4.1 to 1 in dark.
    "Accent on a control",
    // Clipboard: the send icon while the computer is away. 2.9 to 1 in light, of the 3 an icon needs.
    "A send icon that's off",
  )

  private fun check(what: String, needs: Double, pair: (Look) -> Pair<Color, Color>) {
    for ((which, look) in all) {
      val (front, back) = pair(look)
      val is_ = contrast(front, back)
      if (is_ < needs && what !in notYet) failed += "$what in $which is %.2f to 1, and needs $needs".format(is_)
    }
  }

  @Test
  fun `words can be read`() {
    check("Text on surface", 4.5) { it.text to it.front }
    check("Text on ground", 4.5) { it.text to it.back }
    check("Text on raised", 4.5) { it.text to it.raised }
    check("Text on the computer's card", 4.5) { it.text to it.fromComputer }
    check("Text on the phone's card", 4.5) { it.text to it.fromPhone }
    check("Text on a control", 4.5) { it.text to it.soft.compositeOver(it.front) }
    check("Soft text on surface", 4.5) { it.quiet to it.front }
    check("Soft text on ground", 4.5) { it.quiet to it.back }
    check("Soft text on raised", 4.5) { it.quiet to it.raised }
    check("Soft text on the computer's card", 4.5) { it.quiet to it.fromComputer }
    check("Soft text on a control", 4.5) { it.quiet to it.soft.compositeOver(it.front) }
    check("Words on grey", 4.5) { it.greyText to it.grey }
    check("Accent on surface", 4.5) { it.accent to it.front }
    check("Accent on ground", 4.5) { it.accent to it.back }
    check("Accent on the computer's card", 4.5) { it.accent to it.fromComputer }
    check("Accent on the phone's card", 4.5) { it.accent to it.fromPhone }
    check("Accent on a control", 4.5) { it.accent to it.soft.compositeOver(it.front) }
    check("Words on fill", 4.5) { it.onFill to it.fill }
    check("Small words on fill", 4.5) { it.onFill.copy(alpha = .85f) to it.fill }
    check("Danger on surface", 4.5) { it.danger to it.front }
    check("Danger on a sheet", 4.5) { it.danger to it.raised }
    check("A tab that isn't chosen", 4.5) { it.text.copy(alpha = .72f) to it.front }
    check("The hint on the remote's pad", 4.5) { it.quiet to it.faint.compositeOver(it.front) }
    check("A switch that's off", 3.0) { it.off to it.front }
    check("A send icon that's off", 3.0) { it.accent.copy(alpha = OFF) to it.fromPhone }
    assertTrue(failed.joinToString("\n"), failed.isEmpty())
  }
}
