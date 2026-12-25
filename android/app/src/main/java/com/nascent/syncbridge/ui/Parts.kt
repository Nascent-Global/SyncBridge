package com.nascent.syncbridge.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import androidx.compose.ui.res.stringResource
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Violet
import com.nascent.syncbridge.ui.theme.VioletDeep

/** Shrinks a little under your finger. */
@Composable
fun Modifier.press(shape: androidx.compose.ui.graphics.Shape, colour: Color, onClick: () -> Unit): Modifier {
  val source = remember { MutableInteractionSource() }
  val isPressed by source.collectIsPressedAsState()
  val size by animateFloatAsState(if (isPressed) .96f else 1f, Motion.fade, label = "press")
  return graphicsLayer { scaleX = size; scaleY = size }
    .clip(shape)
    .background(colour)
    .clickable(source, ripple(), role = Role.Button, onClick = onClick)
}

@Composable
fun PillButton(
  text: String,
  modifier: Modifier = Modifier,
  colour: Color = VioletDeep,
  textColour: Color = Color.White,
  height: Dp = 54.dp,
  style: TextStyle = MaterialTheme.typography.labelLarge,
  onClick: () -> Unit,
) {
  Box(
    modifier
      .press(CircleShape, colour, onClick)
      .heightIn(min = height)
      .padding(horizontal = 24.dp, vertical = 8.dp),
    contentAlignment = Alignment.Center,
  ) {
    Text(text, color = textColour, style = style, textAlign = TextAlign.Center)
  }
}

/** Says which way things go in this half of the screen: up to the computer, or down from it. */
@Composable
fun Way(text: String, isUp: Boolean, colour: Color, back: Color, modifier: Modifier = Modifier) {
  Row(
    modifier.clip(CircleShape).background(back).heightIn(min = 34.dp).padding(start = 10.dp, end = 14.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
  ) {
    Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.size(18.dp), colour)
    Text(text, color = colour, style = MaterialTheme.typography.bodyLarge)
  }
}

/**
 * Arrowheads that drift towards the other device, so it's plain which way files travel. They
 * stand still when the phone's animations are turned off.
 */
@Composable
fun Trail(isUp: Boolean, colour: Color, modifier: Modifier = Modifier) {
  val time by rememberInfiniteTransition(label = "trail")
    .animateFloat(0f, 1f, infiniteRepeatable(tween(1600, easing = LinearEasing)), label = "time")
  Canvas(modifier.size(26.dp, 46.dp)) {
    val head = Path().apply {
      moveTo(3.dp.toPx(), 11.dp.toPx())
      lineTo(13.dp.toPx(), 3.dp.toPx())
      lineTo(23.dp.toPx(), 11.dp.toPx())
    }
    val pen = Stroke(3.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
    rotate(if (isUp) 0f else 180f) {
      for (i in 0..2) {
        // Each one rises a step and fades: in at the bottom, out at the top.
        val along = (i + time) / 3f
        val alpha = (if (along < .5f) along * 2 else (1 - along) * 2).coerceIn(0f, 1f)
        translate(top = size.height - 14.dp.toPx() - along * (size.height - 14.dp.toPx())) {
          drawPath(head, colour, alpha, pen)
        }
      }
    }
  }
}

/** The quieter one, for what isn't the main answer. */
@Composable
fun SoftButton(text: String, modifier: Modifier = Modifier, height: Dp = 54.dp, onClick: () -> Unit) {
  val look = LocalLook.current
  PillButton(text, modifier, look.soft, look.softText, height, onClick = onClick)
}

@Composable
fun RoundButton(
  icon: ImageVector,
  label: String,
  size: Dp,
  colour: Color,
  tint: Color,
  modifier: Modifier = Modifier,
  iconSize: Dp = size * .42f,
  onClick: () -> Unit,
) {
  Box(modifier.size(size).press(CircleShape, colour, onClick), contentAlignment = Alignment.Center) {
    Icon(icon, label, Modifier.size(iconSize), tint)
  }
}

@Composable
fun Heading(text: String, modifier: Modifier = Modifier, colour: Color = LocalLook.current.text) {
  Text(
    text,
    modifier.semantics { heading() },
    color = colour,
    style = MaterialTheme.typography.headlineSmall,
    textAlign = TextAlign.Center,
  )
}

@Composable
fun Detail(text: String, modifier: Modifier = Modifier, colour: Color = LocalLook.current.text) {
  Text(
    text,
    modifier,
    color = colour.copy(alpha = .74f),
    style = MaterialTheme.typography.bodyLarge,
    textAlign = TextAlign.Center,
  )
}

/** The name of the app with its logo, at the top of the connecting screens. */
@Composable
fun AppName(modifier: Modifier = Modifier, colour: Color = LocalLook.current.text) {
  val lower = if (colour == Color.White || LocalLook.current.isDark) Violet else VioletDeep
  Row(modifier, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
    Spacer(
      Modifier.size(26.dp).drawBehind {
        scale(size.width / 100f, Offset.Zero) { mark(colour, lower) }
      },
    )
    Text(stringResource(R.string.app_name), color = colour, style = MaterialTheme.typography.labelLarge)
  }
}

/** A question that slides up from the bottom. */
@Composable
fun Sheet(modifier: Modifier = Modifier, colour: Color = LocalLook.current.front, content: @Composable ColumnScope.() -> Unit) {
  Column(
    modifier
      .padding(10.dp)
      .navigationBarsPadding()
      .fillMaxWidth()
      .clip(RoundedCornerShape(38.dp))
      .background(colour)
      .padding(26.dp, 32.dp, 26.dp, 24.dp),
    horizontalAlignment = Alignment.CenterHorizontally,
    content = content,
  )
}
