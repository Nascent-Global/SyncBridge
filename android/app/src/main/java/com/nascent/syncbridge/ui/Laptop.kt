package com.nascent.syncbridge.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Look
import com.nascent.syncbridge.ui.theme.Paper
import com.nascent.syncbridge.ui.theme.Violet

/** The drawing's own size. It's always drawn at this size, then scaled. */
const val LAPTOP_WIDTH = 320f
const val LAPTOP_HEIGHT = 198f

private val markTop = PathParser().parsePathString("M78 26H44L30 40L50 60").toPath()
private val markBottom = PathParser().parsePathString("M22 74H56L70 60L50 40").toPath()
private val base =
  PathParser().parsePathString("M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z").toPath()
private val notch =
  PathParser().parsePathString("M130 176h60v2a5 5 0 0 1-5 5h-50a5 5 0 0 1-5-5Z").toPath()

/** SyncBridge's logo, drawn in a square of 100. */
fun DrawScope.mark(top: Color, bottom: Color, alpha: Float = 1f) {
  drawPath(markTop, top, alpha, Stroke(11f))
  drawPath(markBottom, bottom, alpha, Stroke(11f))
}

/**
 * The computer. The parts between 0 and 1 are read while drawing, so changing them is cheap.
 *
 * [found]: 0 is only an outline, 1 is solid. [lit]: 1 means connected, and nothing else does.
 * [near]: 1 when it can be connected with, 0 when it's away. [dots]: it shows a number to compare.
 */
@Composable
fun Laptop(
  modifier: Modifier = Modifier,
  found: () -> Float = { 1f },
  lit: () -> Float = { 1f },
  near: () -> Float = { 1f },
  dots: () -> Float = { 0f },
) {
  val look = LocalLook.current
  val dash = remember { PathEffect.dashPathEffect(floatArrayOf(9f, 9f)) }
  Canvas(modifier.size(LAPTOP_WIDTH.dp, LAPTOP_HEIGHT.dp)) {
    scale(size.width / LAPTOP_WIDTH, Offset.Zero) {
      val solid = found().coerceIn(0f, 1f)
      if (solid < 1f) outline(look, 1f - solid, dash)
      if (solid > 0f) solid(look, solid, lit().coerceIn(0f, 1f), near().coerceIn(0f, 1f), dots())
    }
  }
}

private fun DrawScope.outline(look: Look, alpha: Float, dash: PathEffect) {
  val pen = Stroke(4f, cap = StrokeCap.Round, pathEffect = dash)
  drawRoundRect(look.bodyAway, Offset(36f, 6f), Size(248f, 168f), CornerRadius(15f), pen, alpha)
  drawPath(base, look.bodyAway, alpha, pen)
}

private fun DrawScope.solid(look: Look, alpha: Float, lit: Float, near: Float, dots: Float) {
  // A soft shadow under it in light, and a glow around it in dark.
  val shine = alpha * (if (look.isDark) lit * .55f else mix(.05f, .22f, near))
  val (middle, reach) = if (look.isDark) Offset(160f, 92f) to 215f else Offset(160f, 196f) to 175f
  scale(1f, if (look.isDark) .8f else .3f, middle) {
    val brush = Brush.radialGradient(listOf(look.shine.copy(alpha = shine), Color.Transparent), middle, reach)
    drawCircle(brush, reach, middle)
  }

  val body = lerp(look.bodyAway, look.body, near)
  drawRoundRect(body, Offset(34f, 4f), Size(252f, 172f), CornerRadius(16f), alpha = alpha)
  val screen = lerp(look.screenAway, look.fill, lit)
  drawRoundRect(screen, Offset(42f, 12f), Size(236f, 156f), CornerRadius(9f), alpha = alpha)
  if (lit > 0f) translate(121f, 52f) { scale(.78f, Offset.Zero) { mark(Paper, Violet, alpha * lit) } }
  if (dots > 0f) {
    for (x in listOf(92f, 116f, 140f, 180f, 204f, 228f)) {
      drawCircle(look.accent, 8f, Offset(x, 90f), alpha * dots)
    }
  }
  drawPath(base, body, alpha)
  drawPath(notch, look.notch, alpha)
}

/** This phone, as it stands beside the computer. The drawing's own size is 76 by 156. */
@Composable
fun Handset(height: Dp, modifier: Modifier = Modifier) {
  val look = LocalLook.current
  Box(
    modifier
      .size(height * (76f / 156), height)
      .background(look.body, RoundedCornerShape(height * .096f))
      .padding(height * .032f)
      .background(look.fill, RoundedCornerShape(height * .064f)),
  )
}
