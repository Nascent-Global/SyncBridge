package com.nascent.syncbridge.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private val sines = FloatArray(STEPS) { sin(2 * PI * it / STEPS).toFloat() }
private val cosines = FloatArray(STEPS) { cos(2 * PI * it / STEPS).toFloat() }

/** Which shape is showing, and how far it is on its way to the next one. */
private class Changing(form: Form) {
  private var from = form.edges
  private var to = form.edges

  /** With nothing moving, the old shape fades out while the new one fades in. */
  private var fades = false
  private val share = Animatable(1f)
  private val path = Path()

  suspend fun turnInto(form: Form, how: FiniteAnimationSpec<Float>) {
    if (form.edges === to) return
    fades = Motion.isStill
    // From wherever it is by now, so it can turn around halfway.
    from = if (fades) to else between(share.value)
    to = form.edges
    share.snapTo(0f)
    share.animateTo(1f, how)
  }

  private fun between(share: Float) = FloatArray(STEPS) { mix(from[it], to[it], share) }

  fun DrawScope.draw(colour: Color) {
    val now = share.value
    if (fades && now < 1f) {
      drawPath(trace(from), colour, 1f - now)
      drawPath(trace(to), colour, now)
    } else {
      drawPath(trace(if (now < 1f) between(now) else to), colour)
    }
  }

  private fun DrawScope.trace(edges: FloatArray): Path {
    val half = size.minDimension / 2
    path.rewind()
    for (step in 0 until STEPS) {
      val x = center.x + half * edges[step] * sines[step]
      val y = center.y - half * edges[step] * cosines[step]
      if (step == 0) path.moveTo(x, y) else path.lineTo(x, y)
    }
    path.close()
    return path
  }
}

/**
 * One of Material's shapes in [colour], with something in its middle. When [form] changes, the
 * shape turns into the new one, and the colour follows. [turn] is how far it's turned, in degrees,
 * and is read while drawing. Give it its size in [modifier]. [how] is how fast it changes, when
 * that isn't the usual 0.4 seconds.
 */
@Composable
fun Shaped(
  form: Form,
  colour: Color,
  modifier: Modifier = Modifier,
  turn: () -> Float = { 0f },
  how: FiniteAnimationSpec<Float> = Motion.morph,
  content: @Composable BoxScope.() -> Unit = {},
) {
  val changing = remember { Changing(form) }
  LaunchedEffect(form) { changing.turnInto(form, how) }
  val ground by animateColorAsState(colour, Motion.tint, label = "shape")
  Box(modifier.drawBehind { rotate(turn()) { with(changing) { draw(ground) } } }, Alignment.Center, content = content)
}

private val signTop = PathParser().parsePathString("M78 26H44L30 40L50 60").toPath()
private val signBottom = PathParser().parsePathString("M22 74H56L70 60L50 40").toPath()
private val dashes = PathEffect.dashPathEffect(floatArrayOf(7f, 6f))

/**
 * The computer, drawn flat for the Material theme, in a room of 120 by 84. Lit, its screen
 * carries SyncBridge's mark in [sign], and nothing else means connected. Away, the screen is empty.
 * As an outline, it isn't found yet.
 */
@Composable
fun FlatLaptop(
  width: Dp,
  modifier: Modifier = Modifier,
  body: Color = MaterialTheme.colorScheme.onPrimaryContainer,
  screen: Color = MaterialTheme.colorScheme.primary,
  sign: Color = MaterialTheme.colorScheme.onPrimary,
  /** How much of the mark shows: 1 is lit, 0 is not. */
  lit: Float = 1f,
  isOutline: Boolean = false,
) {
  Canvas(modifier.size(width, width * (84f / 120f))) {
    scale(size.width / 120f, Offset.Zero) {
      if (isOutline) {
        val pen = Stroke(3f, cap = StrokeCap.Round, pathEffect = dashes)
        drawRoundRect(body, Offset(18f, 6f), Size(84f, 56f), CornerRadius(9f), pen)
        drawRoundRect(body, Offset(4f, 68f), Size(112f, 9f), CornerRadius(4.5f), pen)
      } else {
        drawRoundRect(body, Offset(16f, 4f), Size(88f, 60f), CornerRadius(10f))
        drawRoundRect(screen, Offset(22f, 10f), Size(76f, 48f), CornerRadius(5f))
        if (lit > 0f) {
          translate(46f, 20f) {
            scale(.28f, Offset.Zero) {
              drawPath(signTop, sign, lit, Stroke(12f))
              drawPath(signBottom, sign, lit * .62f, Stroke(12f))
            }
          }
        }
        drawRoundRect(body, Offset(2f, 66f), Size(116f, 12f), CornerRadius(6f))
        drawRoundRect(screen, Offset(49f, 66f), Size(22f, 4f), CornerRadius(2f))
      }
    }
  }
}

/** This phone, drawn flat for the Material theme, in a room of 48 by 88. */
@Composable
fun FlatHandset(
  height: Dp,
  modifier: Modifier = Modifier,
  body: Color = MaterialTheme.colorScheme.onPrimaryContainer,
  screen: Color = MaterialTheme.colorScheme.primary,
) {
  Canvas(modifier.size(height * (48f / 88f), height)) {
    scale(size.height / 88f, Offset.Zero) {
      drawRoundRect(body, Offset(2f, 2f), Size(44f, 84f), CornerRadius(12f))
      drawRoundRect(screen, Offset(6f, 6f), Size(36f, 76f), CornerRadius(8f))
      drawRoundRect(body, Offset(19f, 9f), Size(10f, 3f), CornerRadius(1.5f))
    }
  }
}

/**
 * The computer, small, in the Material theme. Scalloped and lit while it's here, in a plain square
 * with its screen dark while it's away. The words beside it say the same.
 */
@Composable
fun SmallComputer(size: Dp, isAway: Boolean, modifier: Modifier = Modifier) {
  val scheme = MaterialTheme.colorScheme
  val body by animateColorAsState(if (isAway) scheme.onSurfaceVariant else scheme.onPrimaryContainer, Motion.tint, label = "body")
  val screen by animateColorAsState(if (isAway) scheme.outlineVariant else scheme.primary, Motion.tint, label = "screen")
  val lit by animateFloatAsState(if (isAway) 0f else 1f, Motion.light, label = "lit")
  Shaped(if (isAway) Form.Square else Form.Cookie9, if (isAway) scheme.surfaceContainerHighest else scheme.primaryContainer, modifier.size(size)) {
    FlatLaptop(size * .58f, body = body, screen = screen, lit = lit)
  }
}

/**
 * A small drawing in Material's soft square, 44 across: the kind of a file, or what a line is
 * about. It has the soft button's colours, or the grey of what this phone sent when it [isGrey].
 */
@Composable
fun SoftSquare(drawing: ImageVector, modifier: Modifier = Modifier, isGrey: Boolean = false) {
  val scheme = MaterialTheme.colorScheme
  Shaped(Form.Cookie4, if (isGrey) scheme.surfaceContainerHighest else scheme.secondaryContainer, modifier.size(44.dp)) {
    Icon(drawing, null, Modifier.size(24.dp), if (isGrey) scheme.onSurface else scheme.onSecondaryContainer)
  }
}
