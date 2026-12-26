package com.nascent.syncbridge.ui

import androidx.compose.animation.core.animateFloatAsState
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
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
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

/**
 * How much of a control that can't be used right now is left to see. It fades, but its icon keeps
 * at least 3:1 on everything it lies on.
 */
const val OFF = .6f

/** Whether the phone's text is at least this many times its usual size. Then things that were beside each other go below each other. */
@Composable
fun isTextLarge(times: Float) = LocalDensity.current.fontScale >= times

/** Shrinks a little under your finger. While it isn't [isOn], it can't be pressed, and a screen reader says so. */
@Composable
fun Modifier.press(shape: androidx.compose.ui.graphics.Shape, colour: Color, isOn: Boolean = true, onClick: () -> Unit): Modifier {
  val source = remember { MutableInteractionSource() }
  val isPressed by source.collectIsPressedAsState()
  val size by animateFloatAsState(if (isPressed && !Motion.isStill) .96f else 1f, Motion.fade, label = "press")
  return graphicsLayer { scaleX = size; scaleY = size; alpha = if (isOn) 1f else OFF }
    .clip(shape)
    .background(colour)
    .clickable(source, ripple(), isOn, role = Role.Button, onClick = onClick)
}

@Composable
fun PillButton(
  text: String,
  modifier: Modifier = Modifier,
  colour: Color = VioletDeep,
  textColour: Color = Color.White,
  height: Dp = 54.dp,
  style: TextStyle = MaterialTheme.typography.labelLarge,
  /** The room on both sides of the words. */
  side: Dp = 24.dp,
  /** Stands before the words. */
  icon: ImageVector? = null,
  isOn: Boolean = true,
  onClick: () -> Unit,
) {
  Row(
    modifier
      .press(CircleShape, colour, isOn, onClick)
      .heightIn(min = height)
      // With an icon, a little less room on its side puts the middle where the eye sees it.
      .padding(start = if (icon == null) side else side - 4.dp, end = side, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    if (icon != null) Icon(icon, null, Modifier.size(22.dp), textColour)
    Text(text, color = textColour, style = style, textAlign = TextAlign.Center)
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
  isOn: Boolean = true,
  onClick: () -> Unit,
) {
  Box(modifier.size(size).press(CircleShape, colour, isOn, onClick), contentAlignment = Alignment.Center) {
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

/** A question that slides up from the bottom. With large text it can be taller than the screen, and scrolls. */
@Composable
fun Sheet(modifier: Modifier = Modifier, colour: Color = LocalLook.current.front, content: @Composable ColumnScope.() -> Unit) {
  Column(
    Modifier
      .statusBarsPadding()
      .padding(10.dp)
      .navigationBarsPadding()
      .then(modifier)
      .fillMaxWidth()
      .clip(RoundedCornerShape(38.dp))
      .background(colour)
      .verticalScroll(rememberScrollState())
      .padding(26.dp, 32.dp, 26.dp, 24.dp),
    horizontalAlignment = Alignment.CenterHorizontally,
    content = content,
  )
}

/**
 * A question before something that can't be taken back. [leave] is the answer that changes
 * nothing, and it's the big button. [change] is the other one, and [onAnswer] hears true for it.
 */
@Composable
fun SheetQuestion(
  title: String,
  leave: String,
  change: String,
  onAnswer: (Boolean) -> Unit,
  changeColour: Color = LocalLook.current.danger,
  detail: @Composable ColumnScope.() -> Unit,
) = Sheet(colour = LocalLook.current.raised) {
  Heading(title)
  detail()
  PillButton(leave, Modifier.padding(top = 24.dp).fillMaxWidth()) { onAnswer(false) }
  PillButton(change, Modifier.padding(top = 10.dp).fillMaxWidth(), LocalLook.current.soft, changeColour) { onAnswer(true) }
}
