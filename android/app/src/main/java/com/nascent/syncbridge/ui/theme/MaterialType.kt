package com.nascent.syncbridge.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.unit.sp

private fun style(size: Int, line: Int, weight: FontWeight = FontWeight.Normal, spacing: Float = 0f) =
  TextStyle(fontSize = size.sp, lineHeight = line.sp, fontWeight = weight, letterSpacing = spacing.sp)

private val bodyMedium = style(14, 20, spacing = .25f)
private val labelMedium = style(12, 16, FontWeight.Medium, .5f)

/**
 * Material's type scale, in the phone's own font. Display is for the pairing number and the slide
 * timer, the headlines for a name and a screen's question, the titles for a page and for the name
 * on top of a tab, body for names and sentences and their second lines, the labels for buttons
 * and the bar.
 */
val MaterialType = Typography(
  displayLarge = style(57, 64, spacing = -.25f),
  headlineLarge = style(32, 40),
  // Lines of a heading come out about equally long.
  headlineSmall = style(24, 32).copy(lineBreak = LineBreak.Heading),
  titleLarge = style(22, 28),
  titleMedium = style(16, 24, FontWeight.Medium, .15f),
  bodyLarge = style(16, 24, spacing = .5f),
  bodyMedium = bodyMedium,
  labelLarge = style(14, 20, FontWeight.Medium, .1f),
  labelMedium = labelMedium,
  // The classic screens' two small sizes. A screen that has no Material form yet asks for these,
  // and gets the size Material has for the same thing.
  bodySmall = bodyMedium,
  labelSmall = labelMedium,
)
