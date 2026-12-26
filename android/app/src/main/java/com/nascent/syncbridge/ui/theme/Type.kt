package com.nascent.syncbridge.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.unit.sp

private fun style(size: Int, line: Int, weight: FontWeight = FontWeight.Normal) =
  TextStyle(fontSize = size.sp, lineHeight = line.sp, fontWeight = weight)

/** Four sizes are enough: title, heading, body and small. Buttons are body, a little heavier. The bar's words are a little smaller. */
val Typography = Typography(
  headlineLarge = style(32, 40),
  // Lines of a heading come out about equally long.
  headlineSmall = style(24, 32).copy(lineBreak = LineBreak.Heading),
  bodyLarge = style(16, 24),
  labelLarge = style(16, 24, weight = FontWeight.Medium),
  bodySmall = style(14, 20),
  labelSmall = style(12, 16),
)
