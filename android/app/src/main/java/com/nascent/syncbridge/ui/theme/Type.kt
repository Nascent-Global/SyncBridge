package com.nascent.syncbridge.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp

private fun style(size: Int, line: Int, spacing: Float = 0f, weight: FontWeight = FontWeight.Normal) =
  TextStyle(fontSize = size.sp, lineHeight = line.sp, letterSpacing = spacing.em, fontWeight = weight)

/** Four sizes are enough: title, heading, body and small. Buttons are body, a little heavier. */
val Typography = Typography(
  headlineLarge = style(32, 40, -.02f),
  // Lines of a heading come out about equally long.
  headlineSmall = style(27, 33, -.02f).copy(lineBreak = LineBreak.Heading),
  bodyLarge = style(15, 22),
  labelLarge = style(16, 22, weight = FontWeight.Medium),
  bodySmall = style(13, 18),
)
