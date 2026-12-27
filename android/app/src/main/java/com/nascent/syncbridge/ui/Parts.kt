package com.nascent.syncbridge.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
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
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.toRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlin.math.min
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * How much of a control that can't be used right now is left to see. It fades, but its icon keeps
 * at least 3:1 on everything it lies on.
 */
const val OFF = .7f

/** Whether the phone's text is at least this many times its usual size. Then things that were beside each other go below each other. */
@Composable
fun isTextLarge(times: Float) = LocalDensity.current.fontScale >= times

/** How round a round button of Material is while a finger is on it: its corners tighten towards 12. */
private data class Tightened(val share: Float) : Shape {
  override fun createOutline(size: Size, layoutDirection: LayoutDirection, density: Density): Outline {
    val round = size.minDimension / 2
    val tight = min(round, with(density) { 12.dp.toPx() })
    return Outline.Rounded(RoundRect(size.toRect(), CornerRadius(mix(round, tight, share))))
  }
}

/** The shape of a round button of Material that [source] tells about: round, and tighter under a finger. */
@Composable
private fun tightening(source: MutableInteractionSource): Shape {
  val isPressed by source.collectIsPressedAsState()
  val share by animateFloatAsState(if (isPressed && !Motion.isStill) 1f else 0f, Motion.fade, label = "press")
  return remember(share) { Tightened(share) }
}

/**
 * Shrinks a little under your finger. In Material a round one tightens its corners instead. While
 * it isn't [isOn], it can't be pressed, and a screen reader says so. [outline] is a line around it.
 */
@Composable
fun Modifier.press(shape: Shape, colour: Color, isOn: Boolean = true, outline: BorderStroke? = null, onClick: () -> Unit): Modifier {
  val source = remember { MutableInteractionSource() }
  if (isMaterial && shape == CircleShape) {
    val now = tightening(source)
    return graphicsLayer { alpha = if (isOn) 1f else OFF }
      .clip(now)
      .background(colour)
      .then(if (outline != null) Modifier.border(outline, now) else Modifier)
      .clickable(source, ripple(), isOn, role = Role.Button, onClick = onClick)
  }
  val isPressed by source.collectIsPressedAsState()
  val size by animateFloatAsState(if (isPressed && !Motion.isStill) .96f else 1f, Motion.fade, label = "press")
  return graphicsLayer { scaleX = size; scaleY = size; alpha = if (isOn) 1f else OFF }
    .clip(shape)
    .background(colour)
    .then(if (outline != null) Modifier.border(outline, shape) else Modifier)
    .clickable(source, ripple(), isOn, role = Role.Button, onClick = onClick)
}

@Composable
fun PillButton(
  text: String,
  modifier: Modifier = Modifier,
  colour: Color = LocalLook.current.fill,
  textColour: Color = LocalLook.current.onFill,
  height: Dp = 56.dp,
  style: TextStyle = MaterialTheme.typography.labelLarge,
  /** The room on both sides of the words. */
  side: Dp = 24.dp,
  /** Stands before the words. */
  icon: ImageVector? = null,
  isOn: Boolean = true,
  /** A thin line around it in this colour, for a button of Material that has no ground. */
  outline: Color? = null,
  onClick: () -> Unit,
) {
  // Material has one size of words for its tall button and one for the others.
  val words = when {
    !isMaterial -> style
    height >= 56.dp -> MaterialTheme.typography.titleMedium
    else -> MaterialTheme.typography.labelLarge
  }
  val gap = if (isMaterial) 8.dp else 10.dp
  Row(
    modifier
      .press(CircleShape, colour, isOn, outline?.let { BorderStroke(1.dp, it) }, onClick)
      .heightIn(min = height)
      // With an icon, a little less room on its side puts the middle where the eye sees it.
      .padding(start = if (icon == null) side else side - 4.dp, end = side, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(if (icon == null) 0.dp else gap, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    if (icon != null) Icon(icon, null, Modifier.size(20.dp), textColour)
    Text(text, color = textColour, style = words, textAlign = TextAlign.Center)
  }
}

/** A button that's only an outline, with an icon and its word, in the one colour [ink]. [label] is what a screen reader says instead. */
@Composable
fun OutlineButton(text: String, icon: ImageVector, ink: Color, label: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
  // In Material the line follows the button's corners as they tighten.
  val round = if (isMaterial) {
    Modifier.press(CircleShape, Color.Transparent, outline = BorderStroke(1.5.dp, ink), onClick = onClick)
  } else {
    Modifier.press(CircleShape, Color.Transparent, onClick = onClick).border(1.5.dp, ink, CircleShape)
  }
  Row(
    modifier
      .then(round)
      .heightIn(min = 48.dp)
      .padding(start = 16.dp, end = 20.dp, top = 8.dp, bottom = 8.dp)
      .clearAndSetSemantics { contentDescription = label },
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
  ) {
    Icon(icon, null, Modifier.size(20.dp), ink)
    Text(text, color = ink, style = MaterialTheme.typography.labelLarge)
  }
}

/** The quieter one, for what isn't the main answer. */
@Composable
fun SoftButton(text: String, modifier: Modifier = Modifier, height: Dp = 56.dp, onClick: () -> Unit) {
  val look = LocalLook.current
  if (isMaterial) {
    val scheme = MaterialTheme.colorScheme
    PillButton(text, modifier, scheme.secondaryContainer, scheme.onSecondaryContainer, height, onClick = onClick)
  } else {
    PillButton(text, modifier, look.soft, look.text, height, onClick = onClick)
  }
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
  // Material's small one has more room to touch than it shows.
  if (isMaterial && size == 48.dp) return SmallRound(icon, label, colour, tint, null, isOn, modifier, onClick = onClick)
  Box(modifier.size(size).press(CircleShape, colour, isOn, onClick = onClick), contentAlignment = Alignment.Center) {
    Icon(icon, label, Modifier.size(iconSize), tint)
  }
}

/** Material's icon button: 48 to touch, a circle of 40 to see, and its icon at 22. */
@Composable
private fun SmallRound(
  icon: ImageVector,
  label: String,
  colour: Color,
  tint: Color,
  outline: BorderStroke?,
  isOn: Boolean,
  modifier: Modifier,
  fades: Boolean = true,
  onClick: () -> Unit,
) {
  val source = remember { MutableInteractionSource() }
  val shape = tightening(source)
  Box(
    modifier
      .size(48.dp)
      .graphicsLayer { alpha = if (isOn || !fades) 1f else OFF }
      .clickable(source, null, isOn, role = Role.Button, onClick = onClick),
    Alignment.Center,
  ) {
    Box(
      Modifier
        .size(40.dp)
        .clip(shape)
        .background(colour)
        .then(if (outline != null) Modifier.border(outline, shape) else Modifier)
        .indication(source, ripple()),
      Alignment.Center,
    ) {
      Icon(icon, label, Modifier.size(22.dp), tint)
    }
  }
}

/** The forms Material's icon button has: plain, on a soft ground, filled because it's yours to press, or with a line around it. */
enum class IconForm { Standard, Tonal, Filled, Outlined }

/**
 * Material's icon button in one of its forms. [ink] is the icon's colour, when it isn't the form's
 * own. While it isn't [isOn] it can't be pressed, a screen reader says so, and it fades, unless
 * whoever shows it gives it another form for that and says it doesn't fade. Only for the Material theme.
 */
@Composable
fun MaterialIconButton(
  icon: ImageVector,
  label: String,
  modifier: Modifier = Modifier,
  form: IconForm = IconForm.Standard,
  ink: Color? = null,
  isOn: Boolean = true,
  fades: Boolean = true,
  onClick: () -> Unit,
) {
  val scheme = MaterialTheme.colorScheme
  val (ground, own) = when (form) {
    IconForm.Standard, IconForm.Outlined -> Color.Transparent to scheme.onSurfaceVariant
    IconForm.Tonal -> scheme.secondaryContainer to scheme.onSecondaryContainer
    IconForm.Filled -> scheme.primary to scheme.onPrimary
  }
  val outline = if (form == IconForm.Outlined) BorderStroke(1.dp, scheme.outline) else null
  SmallRound(icon, label, ground, ink ?: own, outline, isOn, modifier, fades, onClick)
}

@Composable
fun Heading(text: String, modifier: Modifier = Modifier) {
  Text(
    text,
    modifier.semantics { heading() },
    color = LocalLook.current.text,
    style = MaterialTheme.typography.headlineSmall,
    textAlign = TextAlign.Center,
  )
}

@Composable
fun Detail(text: String, modifier: Modifier = Modifier) {
  Text(
    text,
    modifier,
    color = LocalLook.current.quiet,
    style = MaterialTheme.typography.bodyLarge,
    textAlign = TextAlign.Center,
  )
}

/** The name of the app with its logo, at the top of the connecting screens. */
@Composable
fun AppName(modifier: Modifier = Modifier) {
  val look = LocalLook.current
  Row(modifier, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
    Spacer(
      Modifier.size(26.dp).drawBehind {
        scale(size.width / 100f, Offset.Zero) { mark(look.text, look.accent) }
      },
    )
    val style = if (isMaterial) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge
    Text(stringResource(R.string.app_name), color = look.text, style = style)
  }
}

/**
 * A question that slides up from the bottom. With large text it can be taller than the screen, and scrolls.
 *
 * In Material it's Material's bottom sheet, which reaches the screen's edges and has one colour.
 * With [onDismiss] it has a handle on top, and dragging that down far enough, or flicking it down,
 * is what [onDismiss] hears. A sheet without it has no handle, because a handle that does nothing
 * would only be a drawing.
 */
@Composable
fun Sheet(
  modifier: Modifier = Modifier,
  colour: Color = LocalLook.current.front,
  onDismiss: (() -> Unit)? = null,
  content: @Composable ColumnScope.() -> Unit,
) {
  if (isMaterial) return MaterialSheet(modifier, onDismiss, content)
  Column(
    Modifier
      .statusBarsPadding()
      .padding(10.dp)
      .navigationBarsPadding()
      .then(modifier)
      .fillMaxWidth()
      .clip(RoundedCornerShape(24.dp))
      .background(colour)
      .verticalScroll(rememberScrollState())
      .padding(26.dp, 32.dp, 26.dp, 24.dp),
    horizontalAlignment = Alignment.CenterHorizontally,
    content = content,
  )
}

/** How far a sheet's handle has to be dragged down, or how fast flicked, for the sheet to go. */
private val FAR = 96.dp
private val FAST = 900.dp

/** How long a sheet waits to be taken away after its handle was let go, before it comes back up. */
private const val TIME_TO_GO = 400L

@Composable
private fun MaterialSheet(modifier: Modifier, onDismiss: (() -> Unit)?, content: @Composable ColumnScope.() -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val down = remember { Animatable(0f) }
  Column(
    Modifier
      .statusBarsPadding()
      .padding(top = 10.dp)
      .then(modifier)
      .fillMaxWidth()
      .graphicsLayer { translationY = down.value }
      .clip(RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp))
      .background(scheme.surfaceContainerLow),
    horizontalAlignment = Alignment.CenterHorizontally,
  ) {
    if (onDismiss == null) {
      Spacer(Modifier.height(28.dp))
    } else {
      val scope = rememberCoroutineScope()
      val far = with(LocalDensity.current) { FAR.toPx() }
      val fast = with(LocalDensity.current) { FAST.toPx() }
      // 48 high, so a thumb finds it. There's a button for the same on every sheet that has it.
      Box(
        Modifier.fillMaxWidth().height(48.dp).draggable(
          rememberDraggableState { by -> scope.launch { down.snapTo((down.value + by).coerceAtLeast(0f)) } },
          Orientation.Vertical,
          onDragStopped = { speed ->
            if (down.value > far || speed > fast) {
              onDismiss()
              // Whoever shows the sheet takes it away. If they don't, it's still asking.
              delay(TIME_TO_GO)
            }
            down.animateTo(0f, Motion.back)
          },
        ),
      ) {
        Box(Modifier.padding(top = 16.dp).align(Alignment.TopCenter).size(32.dp, 4.dp).background(scheme.outline, RoundedCornerShape(2.dp)))
      }
    }
    Column(
      Modifier
        .weight(1f, fill = false)
        .verticalScroll(rememberScrollState())
        .navigationBarsPadding()
        .padding(start = 24.dp, end = 24.dp, bottom = 28.dp),
      horizontalAlignment = Alignment.CenterHorizontally,
      content = content,
    )
  }
}

/**
 * A question before something that can't be taken back. [leave] is the answer that changes
 * nothing, and it's the big button. [change] is the other one, and [onAnswer] hears true for it.
 * In Material, dragging the sheet away by its handle is the answer that changes nothing too.
 */
@Composable
fun SheetQuestion(
  title: String,
  leave: String,
  change: String,
  onAnswer: (Boolean) -> Unit,
  changeColour: Color = LocalLook.current.danger,
  detail: @Composable ColumnScope.() -> Unit,
) = if (isMaterial) {
  Sheet(onDismiss = { onAnswer(false) }) {
    Heading(title)
    detail()
    PillButton(leave, Modifier.padding(top = 24.dp).fillMaxWidth()) { onAnswer(false) }
    // The other one has no ground, only a line around it and its words in their colour.
    PillButton(change, Modifier.padding(top = 8.dp).fillMaxWidth(), Color.Transparent, changeColour, outline = MaterialTheme.colorScheme.outline) { onAnswer(true) }
  }
} else {
  Sheet(colour = LocalLook.current.raised) {
    Heading(title)
    detail()
    // The second one is as faint as it can be: on the sheet in the dark, red words on more than that are hard to read.
    PillButton(leave, Modifier.padding(top = 24.dp).fillMaxWidth()) { onAnswer(false) }
    PillButton(change, Modifier.padding(top = 10.dp).fillMaxWidth(), LocalLook.current.faint, changeColour) { onAnswer(true) }
  }
}
