package com.nascent.syncbridge.remote

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.systemGestureExclusion
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Icons
import kotlin.math.roundToInt

// The remote in the Material theme. What each part does is in RemoteScreen.kt, SlidesScreen.kt and
// MediaScreen.kt, for both themes. Here is what Material draws differently.

/**
 * The shape of the round control on Slides. Held, it turns into the scalloped shape, so the eye
 * sees that it's pointing. When nothing should move it stays round, and only its colour changes.
 */
internal fun pointForm(isHeld: Boolean, isStill: Boolean) = if (isHeld && !isStill) Form.Cookie9 else Form.Circle

/**
 * The strip along the right edge of the trackpad. One finger on it scrolls up and down. It's beside
 * the pad and not on it, so a finger here never moves the pointer.
 */
@Composable
internal fun ScrollStrip(hand: Hand, modifier: Modifier = Modifier) {
  val scheme = MaterialTheme.colorScheme
  val strip = remember(hand) { Strip(hand) }
  Column(
    modifier
      .width(44.dp)
      .fillMaxHeight()
      // Or a swipe that begins at the side would leave the screen instead.
      .systemGestureExclusion()
      .background(scheme.surfaceContainerHigh)
      .pointerInput(strip) {
        try {
          awaitPointerEventScope {
            while (true) {
              val changes = awaitPointerEvent().changes
              val down = changes.firstOrNull { it.pressed }
              strip.touch(down?.id?.value, (down?.position?.y ?: 0f) / density, changes.first().uptimeMillis)
              changes.forEach { it.consume() }
            }
          }
        } finally {
          strip.lost()
        }
      }
      .padding(vertical = 18.dp)
      .clearAndSetSemantics {},
    Arrangement.SpaceBetween,
    Alignment.CenterHorizontally,
  ) {
    Icon(Icons.Up, null, Modifier.size(20.dp), scheme.onSurfaceVariant)
    Icon(Icons.Down, null, Modifier.size(20.dp), scheme.onSurfaceVariant)
  }
}

/**
 * Material's thick bar for the volume, drawn in a room that's a little taller than the bar: the
 * filled part, the handle that stands taller than both, and the rest. [share] is how far it's up,
 * from 0 to 1. For languages that begin at the right it's the other way round.
 */
internal fun DrawScope.volumeBar(share: Float, filled: Color, handle: Color, rest: Color, isRightToLeft: Boolean, path: Path) {
  val parts = barParts((share * 100).roundToInt(), size.width / density)
  val tall = 64.dp.toPx()
  val top = (size.height - tall) / 2
  val (big, small) = CornerRadius(20.dp.toPx()) to CornerRadius(6.dp.toPx())
  // From the start, whichever side that is.
  fun across(from: Float, to: Float) = if (isRightToLeft) size.width - to to size.width - from else from to to
  fun part(from: Float, to: Float, colour: Color, isFirst: Boolean) {
    if (to - from < 1f) return
    val (left, right) = across(from, to)
    val outer = isFirst != isRightToLeft
    path.rewind()
    path.addRoundRect(
      RoundRect(Rect(left, top, right, top + tall), if (outer) big else small, if (outer) small else big, if (outer) small else big, if (outer) big else small),
    )
    drawPath(path, colour)
  }
  part(0f, parts.filled.dp.toPx(), filled, isFirst = true)
  part(parts.rest.dp.toPx(), size.width, rest, isFirst = false)
  val (left, _) = across((parts.handle - HANDLE / 2).dp.toPx(), (parts.handle + HANDLE / 2).dp.toPx())
  drawRoundRect(handle, Offset(left, 0f), Size(HANDLE.dp.toPx(), size.height), CornerRadius(HANDLE.dp.toPx() / 2))
}
