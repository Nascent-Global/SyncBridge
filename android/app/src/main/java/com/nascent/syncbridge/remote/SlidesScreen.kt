package com.nascent.syncbridge.remote

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.content.edit
import androidx.lifecycle.compose.LifecycleResumeEffect
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

/** Whether someone has held the circle before. Then the line that teaches it never comes again. */
private const val HAS_POINTED = "has_pointed"

/** How long "The spot is off" stays. */
private const val JUST_NOW = 2_000L

/** The line above the bottom row. */
internal enum class Says { Nothing, Teaches, Pointing, JustOff }

internal fun says(isPointing: Boolean, hasPointed: Boolean, isJustOff: Boolean) = when {
  isPointing -> Says.Pointing
  isJustOff -> Says.JustOff
  !hasPointed -> Says.Teaches
  else -> Says.Nothing
}

/** "12:47", and "1:02:47" from an hour on. */
internal fun clock(millis: Long): String {
  val seconds = (millis / 1000).coerceAtLeast(0)
  val (hours, rest) = seconds / 3600 to seconds % 3600
  return if (hours > 0) "%d:%02d:%02d".format(hours, rest / 60, rest % 60) else "%d:%02d".format(rest / 60, rest % 60)
}

/**
 * A clicker for slides. On top the time since the first slide that was turned, then one big button
 * for the next slide, and at the bottom "Back" beside a round control: while it's held, turning the
 * phone moves the computer's pointer, with the bright spot around it.
 *
 * [since] is when the first slide was turned, and null before that.
 */
@Composable
internal fun Slides(bridge: Bridge, name: String, since: Long?, onStartOver: () -> Unit, onPoint: (Boolean) -> Unit, turn: (Press) -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  val kept = remember { context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE) }
  var hasPointed by remember { mutableStateOf(kept.getBoolean(HAS_POINTED, false)) }
  var isPointing by remember { mutableStateOf(false) }
  var isJustOff by remember { mutableStateOf(false) }
  val turns = remember { Turns(context) }
  val canPoint = turns.isThere && bridge.showsSpot
  LaunchedEffect(isPointing) {
    if (isPointing) {
      isJustOff = false
      return@LaunchedEffect
    }
    if (isJustOff) {
      delay(JUST_NOW)
      isJustOff = false
    }
  }
  // The sensor runs for exactly as long as the circle is held and the screen is there.
  LifecycleResumeEffect(isPointing, canPoint) {
    val pointer = Pointer(bridge::movePointer)
    val points = isPointing && canPoint
    if (points) {
      turns.follow(pointer)
      onPoint(true)
    }
    onPauseOrDispose {
      turns.stop()
      if (points) onPoint(false)
    }
  }
  // Left while it was held, it's not held any more when the screen comes back.
  LifecycleResumeEffect(Unit) { onPauseOrDispose { isPointing = false } }

  Column(Modifier.fillMaxSize().padding(start = 16.dp, end = 16.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
    Timer(since, onStartOver)
    Column(
      Modifier.weight(1f).fillMaxWidth().press(RoundedCornerShape(32.dp), look.fill) { turn(Press.Next) }.padding(8.dp),
      Arrangement.Center,
      Alignment.CenterHorizontally,
    ) {
      Icon(Icons.Caret, null, Modifier.size(64.dp), look.onFill)
      Text(stringResource(R.string.slides_next), color = look.onFill, style = MaterialTheme.typography.headlineSmall)
      Text(stringResource(R.string.slides_volume), Modifier.padding(top = 4.dp), color = look.onFill.copy(alpha = .85f), textAlign = TextAlign.Center, style = MaterialTheme.typography.bodySmall)
    }
    if (canPoint) {
      val says = says(isPointing, hasPointed, isJustOff)
      Text(
        when (says) {
          Says.Nothing -> ""
          Says.Teaches -> stringResource(R.string.point_teach, name)
          Says.Pointing -> stringResource(R.string.point_on, name)
          Says.JustOff -> stringResource(R.string.point_off)
        },
        // Its room stays, so that nothing moves under a thumb that's holding.
        Modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Polite },
        color = if (says == Says.Pointing) look.text else look.quiet,
        fontWeight = if (says == Says.Pointing) FontWeight.Medium else FontWeight.Normal,
        minLines = 2,
        textAlign = TextAlign.Center,
        style = MaterialTheme.typography.bodySmall,
      )
    }
    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min).heightIn(min = 140.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
      Row(
        Modifier.weight(1f).fillMaxHeight().press(RoundedCornerShape(32.dp), look.soft) { turn(Press.Back) }.heightIn(min = 140.dp).padding(8.dp),
        Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
        Alignment.CenterVertically,
      ) {
        if (isMaterial) {
          val ink = MaterialTheme.colorScheme.onSecondaryContainer
          Icon(Icons.Caret, null, Modifier.size(26.dp).graphicsLayer { rotationZ = 180f }, ink)
          Text(stringResource(R.string.slides_back), color = ink, style = MaterialTheme.typography.titleMedium)
        } else {
          Icon(Icons.Caret, null, Modifier.size(26.dp).graphicsLayer { rotationZ = 180f }, look.text)
          Text(stringResource(R.string.slides_back), style = MaterialTheme.typography.labelLarge)
        }
      }
      if (canPoint) {
        HoldToPoint(isPointing) { holds ->
          if (holds) {
            hasPointed = true
            kept.edit { putBoolean(HAS_POINTED, true) }
          } else if (isPointing) {
            isJustOff = true
          }
          isPointing = holds
        }
      }
    }
  }
}

/** It waits at 0:00 for the first slide. "Start over" goes back to that. */
@Composable
private fun Timer(since: Long?, onStartOver: () -> Unit) {
  val look = LocalLook.current
  var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
  LaunchedEffect(since) {
    while (since != null) {
      now = System.currentTimeMillis()
      delay(250)
    }
  }
  Row(
    Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 10.dp, end = 4.dp),
    Arrangement.spacedBy(12.dp),
    Alignment.CenterVertically,
  ) {
    BasicText(
      clock(if (since == null) 0 else now - since),
      Modifier.weight(1f),
      style = MaterialTheme.typography.headlineLarge.copy(
        color = if (since == null) look.quiet else look.text,
        fontWeight = FontWeight.Normal,
        lineHeight = 1.18.em,
        fontFeatureSettings = "tnum",
      ),
      maxLines = 1,
      softWrap = false,
      // Never cut off, whatever size the phone's text has.
      // Material's display size is one step larger.
      autoSize = TextAutoSize.StepBased(minFontSize = 14.sp, maxFontSize = if (isMaterial) 45.sp else 44.sp, stepSize = 1.sp),
    )
    if (since == null) {
      Text(stringResource(R.string.slides_waits), Modifier.widthIn(max = 150.dp), color = look.quiet, textAlign = TextAlign.End, style = MaterialTheme.typography.bodySmall)
    } else {
      // In Material it's the soft button, with its own colour for words.
      val ink = if (isMaterial) MaterialTheme.colorScheme.onSecondaryContainer else look.text
      PillButton(stringResource(R.string.slides_start_over), colour = look.soft, textColour = ink, height = 48.dp, side = 18.dp, style = MaterialTheme.typography.bodyLarge, onClick = onStartOver)
    }
  }
}

/**
 * The one round thing on a screen of corners, so it isn't taken for a button that turns a slide.
 * Held, it's violet with two still rings around it. A screen reader can't hold, so for it one tap
 * begins and another ends.
 */
@Composable
private fun HoldToPoint(isHeld: Boolean, onHold: (Boolean) -> Unit) {
  val look = LocalLook.current
  val view = LocalView.current
  val hold by rememberUpdatedState(onHold)
  val state = stringResource(if (isHeld) R.string.point_state_on else R.string.point_state_off)
  val ink = if (isHeld) look.onFill else look.text
  // What a finger and a screen reader do with it, in both themes.
  val held = Modifier
      .semantics(mergeDescendants = true) {
        role = Role.Button
        stateDescription = state
        onClick {
          hold(!isHeld)
          true
        }
      }
      .pointerInput(Unit) {
        awaitEachGesture {
          val finger = awaitFirstDown().also { it.consume() }
          hold(true)
          Touch.PastThePoint.play(view)
          try {
            do {
              val change = awaitPointerEvent().changes.firstOrNull { it.id == finger.id }
              change?.consume()
            } while (change?.pressed == true)
          } finally {
            // Also when the phone takes the finger away, or the screen goes.
            hold(false)
          }
        }
      }
  if (isMaterial) {
    // Round at rest, on a tile's ground. Held, it's filled and turns scalloped, so the hand's tick and the eye agree.
    val scheme = MaterialTheme.colorScheme
    // With large text it's larger, so its words stay inside of it.
    val larger = LocalDensity.current.fontScale.coerceIn(1f, 1.6f)
    Shaped(
      pointForm(isHeld, Motion.isStill),
      if (isHeld) scheme.primary else scheme.surfaceContainerHigh,
      Modifier.padding(horizontal = 8.dp).size(116.dp * larger).then(held),
      how = Motion.fade,
    ) {
      val on = if (isHeld) scheme.onPrimary else scheme.onSurface
      Column(Modifier.padding(8.dp), Arrangement.spacedBy(4.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        val dot = if (isHeld) scheme.onPrimary else scheme.primary
        Box(Modifier.size(28.dp).border(2.dp, dot, CircleShape).padding(7.dp).background(dot, CircleShape))
        Text(
          stringResource(if (isHeld) R.string.point_held else R.string.point_hold),
          Modifier.widthIn(max = 76.dp * larger),
          color = on,
          textAlign = TextAlign.Center,
          style = MaterialTheme.typography.labelLarge.copy(lineHeight = 16.sp),
        )
      }
    }
    return
  }
  Column(
    Modifier
      .padding(horizontal = 18.dp)
      .drawBehind {
        if (isHeld) for ((out, strength) in listOf(8.dp to .9f, 18.dp to .45f)) {
          drawCircle(look.accent.copy(alpha = strength), size.minDimension / 2 + out.toPx() - 1.dp.toPx(), style = Stroke(2.dp.toPx()))
        }
      }
      .sizeIn(minWidth = 104.dp, minHeight = 104.dp)
      .background(if (isHeld) look.fill else look.soft, CircleShape)
      .then(held)
      .padding(8.dp),
    Arrangement.spacedBy(6.dp, Alignment.CenterVertically),
    Alignment.CenterHorizontally,
  ) {
    val dot = if (isHeld) Color.White else look.accent
    Box(Modifier.size(28.dp).border(2.dp, dot, CircleShape).padding(6.dp).background(dot, CircleShape))
    Text(
      stringResource(if (isHeld) R.string.point_held else R.string.point_hold),
      Modifier.widthIn(max = 76.dp),
      color = ink,
      fontWeight = FontWeight.Medium,
      textAlign = TextAlign.Center,
      style = MaterialTheme.typography.bodySmall.copy(lineHeight = 16.sp),
    )
  }
}

/**
 * The phone's gyroscope, and where up is. 50 readings a second are enough for a pointer, and Android
 * only asks for a permission above 200.
 */
private class Turns(context: Context) : SensorEventListener {
  private val sensors = context.getSystemService(SensorManager::class.java)
  private val gyroscope = sensors.getDefaultSensor(Sensor.TYPE_GYROSCOPE)
  private val gravity = sensors.getDefaultSensor(Sensor.TYPE_GRAVITY)
  private var pointer: Pointer? = null
  private var up: Vector? = null

  val isThere get() = gyroscope != null

  fun follow(to: Pointer) {
    stop()
    pointer = to
    for (sensor in listOfNotNull(gravity, gyroscope)) sensors.registerListener(this, sensor, SensorManager.SENSOR_DELAY_GAME)
  }

  fun stop() {
    sensors.unregisterListener(this)
    pointer?.stop()
    pointer = null
    up = null
  }

  override fun onSensorChanged(event: SensorEvent) {
    val (x, y, z) = event.values
    if (event.sensor.type == Sensor.TYPE_GRAVITY) up = Vector(x, y, z) else pointer?.turned(Vector(x, y, z), up, event.timestamp)
  }

  override fun onAccuracyChanged(sensor: Sensor, accuracy: Int) = Unit
}
