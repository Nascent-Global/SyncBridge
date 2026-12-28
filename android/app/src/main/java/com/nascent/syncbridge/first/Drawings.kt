package com.nascent.syncbridge.first

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationSpec
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.files.FlatPaper
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.FlatHandset
import com.nascent.syncbridge.ui.FlatLaptop
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.mix
import kotlinx.coroutines.delay

// What each step is for, as a drawing: the phone on the left, the computer on the right, and one
// thing that moves between them, once. Then it rests. The pictures are those of round 17.

/** The drawings there are: one for Welcome, and one for each step. */
internal enum class Story {
  /** A paper passes from the phone to the computer. */
  Welcome,

  /** The phone's signal spreads over the Wi-Fi, and the computer it reaches fills in. */
  Find,

  /** The phone's screen is dark: SyncBridge is closed. A paper comes over, and the phone says so in a notification. */
  Closed,

  /** A notification leaves the phone and shows on the computer. */
  Alerts,

  /** The question comes up by itself over the home screen, with its two big buttons. */
  Over,

  /** A screenshot is taken, becomes a paper, and waits beside the phone with its send button. */
  Shots,
}

internal val Step.story
  get() = when (this) {
    Step.Find -> Story.Find
    Step.Closed -> Story.Closed
    Step.Alerts -> Story.Alerts
    Step.Over -> Story.Over
    Step.Shots -> Story.Shots
  }

/** One phone alone has room to be larger than two devices side by side. */
internal val Story.grows get() = if (this == Story.Over) 1.3f else 1f

/** How long the thing in a drawing travels, in milliseconds. The sheet over the home screen comes up as fast as a sheet does. */
internal val Story.lasts get() = if (this == Story.Over) 300 else 600

/** Whether what travels is a paper. Only a paper has a small bounce: it's an object. */
internal val Story.hasPaper get() = this == Story.Welcome || this == Story.Closed || this == Story.Shots

/** How long a drawing waits after its step has come in, before anything in it moves. */
private const val WAITS = 300L

/** A drawing's own size. It's drawn at this size and made smaller to fit the shape it sits in. */
internal const val DRAWING_WIDTH = 176f
internal const val DRAWING_HEIGHT = 100f

/** How much smaller a drawing is in a shape of this [size]. */
internal fun drawingScale(story: Story, size: Float) = size / 240f * story.grows

/** Where something is that goes through three pictures: at the [first], the [middle] one and the [last]. Past the last it goes on a little, which is the bounce. */
internal fun through(first: Float, middle: Float, last: Float, along: Float) =
  if (along < .5f) mix(first, middle, along * 2) else mix(middle, last, along * 2 - 1)

/** How far [along] is on its way from [from] to [to], between 0 and 1. For what fades in or out on the way. */
internal fun between(from: Float, to: Float, along: Float) = ((along - from) / (to - from)).coerceIn(0f, 1f)

private val bounce = CubicBezierEasing(.34f, 1.3f, .64f, 1f)

/**
 * The drawing of a step, in its own room, made smaller by [scale]. Its story plays once, a moment
 * after it's there, and then it rests on its last picture. With [plays] false, or when nothing
 * should move, the last picture is there from the start. [isGrey]: it was refused, so the devices
 * are drawn as "away" is, and nothing passes between them. It's never mirrored: the phone is on
 * the left of the computer in every language.
 */
@Composable
internal fun StoryDrawing(story: Story, isGrey: Boolean, plays: Boolean, scale: Float) {
  val along = remember { Animatable(if (plays && !Motion.isStill) 0f else 1f) }
  LaunchedEffect(Unit) {
    if (along.value >= 1f) return@LaunchedEffect
    delay(WAITS)
    val how: AnimationSpec<Float> = if (story.hasPaper) tween(story.lasts, easing = bounce) else tween(story.lasts)
    along.animateTo(1f, how)
  }
  val grey by animateFloatAsState(if (isGrey) 1f else 0f, Motion.light, label = "grey")
  val now = { along.value }
  // What passes between the devices is gone once it was refused.
  val seen = 1f - grey
  CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
    Box(
      Modifier.requiredSize(DRAWING_WIDTH.dp, DRAWING_HEIGHT.dp).graphicsLayer {
        scaleX = scale
        scaleY = scale
      },
    ) {
      when (story) {
        Story.Welcome -> {
          Devices(grey)
          At({ through(30f, 62f, 106f, now()) }, { through(40f, 30f, 24f, now()) }, { seen }) { SmallPaper(Drawings.Image) }
        }
        Story.Find -> {
          Handset(grey)
          // The outline, and the computer it becomes once the signal has reached it.
          val found = { maxOf(between(.75f, 1f, now()), grey) }
          At({ 80f }, { 33f }, { 1f - found() }) { FlatLaptop(96.dp, body = MaterialTheme.colorScheme.outline, isOutline = true) }
          At({ 80f }, { 33f }, found) { Laptop(grey, isLit = false) }
          At({ 47f }, { 24f }, { seen }) { Signal(now) }
        }
        Story.Closed -> {
          Devices(grey, isPhoneOn = false)
          At({ through(96f, 58f, 20f, now()) }, { through(34f, 30f, 30f, now()) }, { seen * (1f - between(.75f, .95f, now())) }) { SmallPaper(Drawings.Text) }
          At({ -8f }, { 28f }, { seen * between(.8f, 1f, now()) }) { Note() }
        }
        Story.Alerts -> {
          Devices(grey)
          At({ through(-6f, 48f, 96f, now()) - 2f }, { through(34f, 28f, 18f, now()) - 2f }, { seen }) { Note() }
        }
        Story.Over -> At({ 57f }, { 0f }) { HomePhone(now, grey) }
        Story.Shots -> {
          Devices(grey)
          // The screen's edge flashes once.
          At({ 8f }, { 24f }, { seen * (1f - between(0f, .35f, now())) }) {
            Box(Modifier.size(29.dp, 66.dp).border(3.dp, MaterialTheme.colorScheme.onPrimary, RoundedCornerShape(7.dp)))
          }
          At({ through(14f, 30f, 50f, now()) }, { through(52f, 46f, 30f, now()) }, { seen * between(.15f, .45f, now()) }) { SmallPaper(Drawings.Image) }
          // It waits there with its send button. It doesn't go by itself.
          At({ 58f }, { 56f }, { seen * between(.8f, 1f, now()) }) { SendMark() }
        }
      }
    }
  }
}

/** Something in the drawing, with its top left corner at [x] and [y] of the drawing's room. They're read while drawing. */
@Composable
private fun BoxScope.At(x: () -> Float, y: () -> Float, alpha: () -> Float = { 1f }, content: @Composable () -> Unit) {
  Box(
    Modifier.align(Alignment.TopStart).graphicsLayer {
      translationX = x().dp.toPx()
      translationY = y().dp.toPx()
      this.alpha = alpha().coerceIn(0f, 1f)
    },
  ) { content() }
}

/** The two devices, in the same places in every drawing. */
@Composable
private fun BoxScope.Devices(grey: Float, isPhoneOn: Boolean = true) {
  Handset(grey, isPhoneOn)
  At({ 80f }, { 33f }) { Laptop(grey, isLit = true) }
}

@Composable
private fun BoxScope.Handset(grey: Float, isOn: Boolean = true) {
  val scheme = MaterialTheme.colorScheme
  FlatHandset(
    84.dp,
    Modifier.align(Alignment.BottomStart),
    body = lerp(scheme.onPrimaryContainer, scheme.onSurfaceVariant, grey),
    screen = lerp(if (isOn) scheme.primary else scheme.outlineVariant, scheme.outlineVariant, grey),
  )
}

/** The computer: lit, or found and not connected yet. Grey, its screen is dark and empty, as "away" is drawn. */
@Composable
private fun Laptop(grey: Float, isLit: Boolean) {
  val scheme = MaterialTheme.colorScheme
  FlatLaptop(
    96.dp,
    body = lerp(scheme.onPrimaryContainer, scheme.onSurfaceVariant, grey),
    screen = lerp(if (isLit) scheme.primary else scheme.surface, scheme.outlineVariant, grey),
    lit = if (isLit) 1f - grey else 0f,
  )
}

/** A paper, small: the app's own, at less than half its size. */
@Composable
private fun SmallPaper(kind: ImageVector) {
  val scheme = MaterialTheme.colorScheme
  FlatPaper(
    kind,
    64.dp,
    80.dp,
    scheme.tertiaryContainer,
    scheme.onTertiaryContainer,
    Modifier.graphicsLayer {
      scaleX = .42f
      scaleY = .42f
      transformOrigin = TransformOrigin(0f, 0f)
    },
  )
}

/** A notification, small: a bell and a line of words, with an edge in the page's colour that keeps it apart from what it lies on. */
@Composable
private fun Note() {
  val scheme = MaterialTheme.colorScheme
  Row(
    Modifier.background(scheme.surface, CircleShape).padding(2.dp).height(28.dp).background(scheme.tertiaryContainer, CircleShape).padding(start = 8.dp, end = 10.dp),
    Arrangement.spacedBy(6.dp),
    Alignment.CenterVertically,
  ) {
    Icon(Icons.Alerts, null, Modifier.size(16.dp), scheme.onTertiaryContainer)
    Box(Modifier.size(22.dp, 5.dp).background(scheme.onTertiaryContainer.copy(alpha = .45f), RoundedCornerShape(3.dp)))
  }
}

/** The send button that waits beside a screenshot. */
@Composable
private fun SendMark() {
  val scheme = MaterialTheme.colorScheme
  Box(Modifier.size(28.dp).background(scheme.surface, CircleShape).padding(2.dp).background(scheme.primary, CircleShape), Alignment.Center) {
    Icon(Icons.Send, null, Modifier.size(13.dp), scheme.onPrimary)
  }
}

private val arcs by lazy { listOf("M3 22Q11 32 3 42", "M11 13Q27 32 11 51", "M19 4Q43 32 19 60").map { PathParser().parsePathString(it).toPath() } }

/** The phone's signal, as far as it has spread: one arc at first, three once it has reached the computer. */
@Composable
private fun Signal(along: () -> Float) {
  val ink = MaterialTheme.colorScheme.primary
  Canvas(Modifier.size(34.dp, 64.dp)) {
    scale(size.width / 34f, Offset.Zero) {
      val pen = Stroke(3.5f, cap = StrokeCap.Round)
      drawPath(arcs[0], ink, style = pen)
      drawPath(arcs[1], ink, between(0f, .5f, along()), pen)
      drawPath(arcs[2], ink, between(.5f, 1f, along()), pen)
    }
  }
}

/** A phone on its home screen, in a room of 64 by 104, and a question's sheet as far up as it has come. */
@Composable
private fun HomePhone(along: () -> Float, grey: Float) {
  val scheme = MaterialTheme.colorScheme
  val body = lerp(scheme.onPrimaryContainer, scheme.onSurfaceVariant, grey)
  val screen = lerp(scheme.surface, scheme.outlineVariant, grey)
  val tile = lerp(scheme.outlineVariant, scheme.onSurfaceVariant, grey)
  val glass = remember { Path().apply { addRoundRect(RoundRect(Rect(6f, 6f, 58f, 98f), CornerRadius(9f))) } }
  Canvas(Modifier.size(62.dp, 100.dp)) {
    scale(size.width / 64f, Offset.Zero) {
      drawRoundRect(body, Offset(2f, 2f), Size(60f, 100f), CornerRadius(13f))
      drawRoundRect(screen, Offset(6f, 6f), Size(52f, 92f), CornerRadius(9f))
      clipPath(glass) {
        for (row in 0..2) for (column in 0..2) drawRoundRect(tile, Offset(12f + 15 * column, 16f + 15 * row), Size(10f, 10f), CornerRadius(3f))
        val seen = 1f - grey
        val rise = through(0f, 16f, 38f, along())
        if (rise > 0f && seen > 0f) {
          drawRoundRect(scheme.secondaryContainer, Offset(6f, 98f - rise), Size(52f, rise + 8f), CornerRadius(7f), alpha = seen)
          // Its words and its two big buttons, once it's up.
          val there = seen * between(.7f, 1f, along())
          drawRoundRect(scheme.onSecondaryContainer, Offset(12f, 68f), Size(30f, 4f), CornerRadius(2f), alpha = .5f * there)
          drawRoundRect(scheme.surface, Offset(11f, 79f), Size(20f, 10f), CornerRadius(5f), alpha = there)
          drawRoundRect(scheme.primary, Offset(33f, 79f), Size(20f, 10f), CornerRadius(5f), alpha = there)
        }
      }
      drawRoundRect(body, Offset(26f, 9f), Size(12f, 3f), CornerRadius(1.5f))
    }
  }
}
