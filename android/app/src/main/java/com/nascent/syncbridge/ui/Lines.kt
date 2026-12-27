package com.nascent.syncbridge.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.max
import kotlin.math.sin

/** Draws from the side a line of text starts at, whichever side that is. */
private fun DrawScope.fromTheStart(isRightToLeft: Boolean, draw: DrawScope.() -> Unit) =
  if (isRightToLeft) scale(-1f, 1f, block = draw) else draw()

/**
 * Material's thick line that fills, for how much of something is used. [share] is between 0 and 1.
 * What's filled and what's left are apart by a small gap, and a dot marks where full is, so the
 * line can be read without its colours.
 */
@Composable
fun ThickLine(
  share: Float,
  modifier: Modifier = Modifier,
  colour: Color = MaterialTheme.colorScheme.primary,
  track: Color = MaterialTheme.colorScheme.secondaryContainer,
  height: Dp = 8.dp,
) {
  val isRightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl
  Canvas(modifier.fillMaxWidth().height(height)) {
    fromTheStart(isRightToLeft) {
      val tall = size.height
      val round = CornerRadius(tall / 2)
      val filled = share.coerceIn(0f, 1f)
      // What's filled is never less than a dot, or a little would look like nothing.
      val done = if (filled > 0f) max(size.width * filled, tall) else 0f
      val rest = if (filled > 0f) done + 4.dp.toPx() else 0f
      if (size.width - rest > tall) drawRoundRect(track, Offset(rest, 0f), Size(size.width - rest, tall), round)
      if (done > 0f) drawRoundRect(colour, Offset.Zero, Size(done, tall), round)
      if (filled < 1f && size.width - rest > tall) drawCircle(colour, 2.dp.toPx(), Offset(size.width - 4.dp.toPx(), tall / 2))
    }
  }
}

/**
 * Material's wavy line, for something that's on its way: the part that's done is a wave, the rest
 * is straight. While it [isMoving] the waves travel, and they flatten when it isn't. With
 * "Remove animations" on they stand still.
 */
@Composable
fun WavyLine(
  share: Float,
  modifier: Modifier = Modifier,
  colour: Color = MaterialTheme.colorScheme.primary,
  track: Color = MaterialTheme.colorScheme.secondaryContainer,
  isMoving: Boolean = true,
) {
  val isRightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl
  val tall by animateFloatAsState(if (isMoving) 1f else 0f, Motion.light, label = "waves")
  val travelled = if (isMoving && !Motion.isStill) {
    rememberInfiniteTransition("waves").animateFloat(0f, 1f, infiniteRepeatable(tween(1200, easing = LinearEasing)), "travel")
  } else {
    null
  }
  val wave = remember { Path() }
  Canvas(modifier.fillMaxWidth().height(12.dp)) {
    fromTheStart(isRightToLeft) {
      val pen = Stroke(4.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
      val middle = size.height / 2
      val end = 2.dp.toPx()
      val done = size.width * share.coerceIn(0f, 1f)
      val length = 24.dp.toPx()
      val high = 3.dp.toPx() * tall
      val along = travelled?.value ?: 0f
      if (done > 2 * end) {
        wave.rewind()
        var x = end
        while (x < done - end) {
          val y = middle + high * sin(2 * PI * (x / length - along)).toFloat()
          if (x == end) wave.moveTo(x, y) else wave.lineTo(x, y)
          x += 1.dp.toPx()
        }
        drawPath(wave, colour, style = pen)
      }
      // The rest starts after a gap, as wide as the one in the thick line.
      val rest = if (done > 2 * end) done + 6.dp.toPx() else end
      if (size.width - end > rest) drawLine(track, Offset(rest, middle), Offset(size.width - end, middle), pen.width, StrokeCap.Round)
    }
  }
}
