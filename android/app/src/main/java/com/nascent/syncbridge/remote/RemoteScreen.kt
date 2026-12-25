package com.nascent.syncbridge.remote

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.Violet
import com.nascent.syncbridge.ui.theme.VioletDeep
import kotlinx.coroutines.delay

private enum class Mode(val title: Int) { Trackpad(R.string.trackpad), Slides(R.string.slides) }

/**
 * The phone as a trackpad, or as a clicker for slides. Always dark, so it doesn't light up a room.
 * So far this is only how it looks and feels: nothing reaches the computer yet.
 */
@Composable
fun RemoteScreen(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  var mode by rememberSaveable { mutableStateOf(Mode.Trackpad) }
  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings, Color.White)
    Row(
      Modifier.padding(horizontal = 24.dp, vertical = 12.dp).fillMaxWidth().background(Color.White.copy(alpha = .1f), CircleShape).padding(4.dp).selectableGroup(),
    ) {
      for (choice in Mode.entries) {
        val isOn = choice == mode
        Box(
          Modifier
            .weight(1f)
            .clip(CircleShape)
            .background(if (isOn) VioletDeep else Color.Transparent)
            .selectable(isOn, role = Role.Tab) { mode = choice }
            .heightIn(min = 44.dp),
          Alignment.Center,
        ) {
          Text(stringResource(choice.title), color = Color.White, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
        }
      }
    }
    when (mode) {
      Mode.Trackpad -> Trackpad()
      Mode.Slides -> Slides()
    }
  }
}

/** A surface that shows where your finger is, and two buttons under it. */
@Composable
private fun Trackpad() {
  var finger by remember { mutableStateOf<Offset?>(null) }
  Column(Modifier.fillMaxSize().padding(start = 16.dp, end = 16.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
    Box(
      Modifier
        .weight(1f)
        .fillMaxWidth()
        .clip(RoundedCornerShape(28.dp))
        .background(Color.White.copy(alpha = .06f))
        .pointerInput(Unit) {
          awaitEachGesture {
            finger = awaitFirstDown().position
            while (true) {
              val change = awaitPointerEvent().changes.firstOrNull() ?: break
              if (!change.pressed) break
              finger = change.position
            }
            finger = null
          }
        },
      Alignment.BottomCenter,
    ) {
      Canvas(Modifier.fillMaxSize()) {
        // Dots, so the surface reads as something to touch.
        val step = 32.dp.toPx()
        var y = step
        while (y < size.height) {
          var x = step
          while (x < size.width) {
            drawCircle(Color.White.copy(alpha = .16f), 1.5.dp.toPx(), Offset(x, y))
            x += step
          }
          y += step
        }
        finger?.let { at ->
          for ((radius, strength) in listOf(104 to .25f, 72 to .5f, 42 to .95f)) {
            drawCircle(Violet.copy(alpha = .07f), radius.dp.toPx(), at)
            drawCircle(Violet.copy(alpha = strength), radius.dp.toPx(), at, style = Stroke(2.dp.toPx()))
          }
        }
      }
      if (finger == null) {
        Text(stringResource(R.string.pad_hint), Modifier.padding(bottom = 22.dp), color = Color.White.copy(alpha = .6f), style = MaterialTheme.typography.bodySmall)
      }
    }
    Row(Modifier.fillMaxWidth().height(76.dp), Arrangement.spacedBy(10.dp)) {
      for (label in listOf(R.string.pad_click, R.string.pad_right_click)) {
        Box(Modifier.weight(1f).fillMaxSize().press(RoundedCornerShape(24.dp), Color.White.copy(alpha = .1f)) {}, Alignment.Center) {
          Text(stringResource(label), color = Color.White, style = MaterialTheme.typography.bodyLarge)
        }
      }
    }
  }
}

/** One big button for the next slide, a smaller one to go back, and how long you've been talking. */
@Composable
private fun Slides() {
  val view = LocalView.current
  var since by remember { mutableLongStateOf(System.currentTimeMillis()) }
  var seconds by remember { mutableIntStateOf(0) }
  LaunchedEffect(since) {
    while (true) {
      seconds = ((System.currentTimeMillis() - since) / 1000).toInt()
      delay(500)
    }
  }
  val timeLabel = stringResource(R.string.slides_time)
  Column(Modifier.fillMaxSize().padding(start = 16.dp, end = 16.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
    Text(
      "%d:%02d".format(seconds / 60, seconds % 60),
      Modifier
        .align(Alignment.CenterHorizontally)
        .clip(CircleShape)
        .clickable { since = System.currentTimeMillis() }
        .padding(horizontal = 18.dp, vertical = 6.dp)
        .semantics { contentDescription = timeLabel },
      color = Color.White,
      fontSize = 44.sp,
      fontWeight = FontWeight.Light,
      style = MaterialTheme.typography.headlineLarge.copy(fontFeatureSettings = "tnum"),
    )
    Box(
      Modifier.weight(2f).fillMaxWidth().press(RoundedCornerShape(32.dp), VioletDeep) { Touch.PastThePoint.play(view) },
      Alignment.Center,
    ) {
      Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Icon(Icons.Caret, null, Modifier.size(64.dp), Color.White)
        Text(stringResource(R.string.slides_next), color = Color.White, style = MaterialTheme.typography.headlineSmall)
      }
    }
    Box(
      Modifier.weight(1f).fillMaxWidth().press(RoundedCornerShape(32.dp), Color.White.copy(alpha = .1f)) { Touch.PastThePoint.play(view) },
      Alignment.Center,
    ) {
      Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.Caret, null, Modifier.size(26.dp).graphicsLayer { rotationZ = 180f }, Color.White)
        Text(stringResource(R.string.slides_back), color = Color.White, style = MaterialTheme.typography.labelLarge)
      }
    }
  }
}
