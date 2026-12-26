package com.nascent.syncbridge.files

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.ui.theme.LocalLook

/** The drawing's own size. It's always drawn at this size, then scaled. */
private const val WIDTH = 120f
private const val HEIGHT = 112f

/** The paper: what's inside of its outline, the outline, which begins below the slot, and its folded corner. */
private val inside = PathParser().parsePathString("M26 22V92a12 12 0 0 0 12 12H70L94 80V22Z").toPath()
private val outline = PathParser().parsePathString("M26 32V92a12 12 0 0 0 12 12H70L94 80V32").toPath()
private val fold = PathParser().parsePathString("M70 104V86a6 6 0 0 1 6-6H94").toPath()

/**
 * Nothing here yet: the slot, and the outline of a paper that hasn't come out of it. A broken line
 * is what the laptop has, too, before a computer is found. It's drawn like the small two-tone
 * drawings, a line with a faint filling, in the one colour of the look.
 *
 * To change it, change the paths above and the numbers below. Nothing else depends on them.
 */
@Composable
fun NothingYet(modifier: Modifier = Modifier) {
  val ink = LocalLook.current.accent
  Canvas(modifier.size(WIDTH.dp, HEIGHT.dp)) {
    scale(size.width / WIDTH, Offset.Zero) {
      val pen = Stroke(4f, cap = StrokeCap.Round, join = StrokeJoin.Round)
      val broken = Stroke(4f, cap = StrokeCap.Round, join = StrokeJoin.Round, pathEffect = PathEffect.dashPathEffect(floatArrayOf(7f, 8.4f)))
      drawPath(inside, ink, .12f)
      drawPath(outline, ink, style = broken)
      drawPath(fold, ink, style = pen)
      val (at, slot) = Offset(4f, 6f) to Size(112f, 16f)
      drawRoundRect(ink, at, slot, CornerRadius(8f), alpha = .2f)
      drawRoundRect(ink, at, slot, CornerRadius(8f), pen)
      drawCircle(ink, 2.5f, Offset(106f, 14f))
    }
  }
}
