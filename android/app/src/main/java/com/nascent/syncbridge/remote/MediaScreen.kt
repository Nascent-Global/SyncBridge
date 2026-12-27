package com.nascent.syncbridge.remote

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Media
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlin.math.roundToInt
import kotlinx.coroutines.delay

/** How long the computer may take to say the level that was set here. After that its own word counts, whatever it is. */
private const val SETTLE = 1_000L

private val TILE = RoundedCornerShape(24.dp)

/**
 * What plays on the computer: tiles in the manner of quick settings, of different sizes for
 * different things, and its volume as a bar that stands where the volume stands. The computer isn't
 * asked whether something plays, so "Play or pause" doesn't pretend to know.
 */
@Composable
internal fun MediaControls(bridge: Bridge, name: String) {
  val look = LocalLook.current
  val view = LocalView.current
  val press = { what: Media ->
    bridge.media(what)
    Touch.PastThePoint.play(view)
  }
  // What a finger or a key set here. It counts until the computer has caught up.
  var mine by remember { mutableStateOf<Int?>(null) }
  var isDragging by remember { mutableStateOf(false) }
  val theirs = bridge.volume
  LaunchedEffect(isDragging, mine, theirs) {
    if (isDragging || mine == null) return@LaunchedEffect
    if (mine != theirs) delay(SETTLE)
    mine = null
  }
  val set = { level: Int ->
    if (level != shownLevel(mine, bridge.volume)) bridge.setVolume(level)
    mine = level
  }
  VolumeKeys { isUp ->
    val now = shownLevel(mine, bridge.volume)
    if (now == null) bridge.media(if (isUp) Media.Louder else Media.Quieter) else set(stepped(now, isUp))
  }

  Column(Modifier.fillMaxSize().padding(start = 16.dp, end = 16.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
    val both = stringResource(R.string.media_play)
    // In Material the big block has the computer's colour, and corners as round as the blocks on Slides.
    val material = isMaterial
    val scheme = MaterialTheme.colorScheme
    val ink = if (material) scheme.onPrimaryContainer else look.text
    Column(
      Modifier.weight(1f).fillMaxWidth().press(if (material) RoundedCornerShape(32.dp) else TILE, if (material) scheme.primaryContainer else look.soft) { press(Media.PlayPause) }.padding(8.dp),
      Arrangement.Center,
      Alignment.CenterHorizontally,
    ) {
      Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Icon(Icons.Play, null, Modifier.size(48.dp), ink)
        Icon(Icons.Pause, null, Modifier.size(48.dp), ink)
      }
      Text(both, Modifier.padding(top = 6.dp), color = ink, textAlign = TextAlign.Center, style = MaterialTheme.typography.headlineSmall)
    }
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp)) {
      Tile(Icons.Skip, stringResource(R.string.media_previous), Modifier.weight(1f).heightIn(min = 84.dp), isTurned = true) { press(Media.Previous) }
      Tile(Icons.Skip, stringResource(R.string.media_next), Modifier.weight(1f).heightIn(min = 84.dp)) { press(Media.Next) }
    }
    val level = shownLevel(mine, theirs)
    if (level == null) {
      // The computer doesn't say how loud it is or whether it's muted, so nothing here claims to know.
      Tile(Icons.Mute, stringResource(R.string.media_mute), Modifier.fillMaxWidth().heightIn(min = 64.dp)) { press(Media.Mute) }
    } else {
      val mute = @Composable { room: Modifier ->
        Tile(
          Icons.Mute,
          stringResource(if (bridge.isMuted) R.string.media_muted else R.string.media_mute),
          room.heightIn(min = 64.dp),
          isOn = bridge.isMuted,
        ) {
          bridge.mute(!bridge.isMuted)
          Touch.PastThePoint.play(view)
        }
      }
      val bar = @Composable { room: Modifier -> VolumeBar(level, bridge.isMuted, room, { isDragging = it }, set) }
      if (isTextLarge(1.3f)) {
        mute(Modifier.fillMaxWidth())
        bar(Modifier.fillMaxWidth())
      } else {
        // Material's bar is a little taller than the tile beside it, for its handle.
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(10.dp), if (isMaterial) Alignment.CenterVertically else Alignment.Top) {
          mute(Modifier.widthIn(min = 128.dp))
          bar(Modifier.weight(1f))
        }
      }
    }
    Text(
      if (level == null) stringResource(R.string.media_keys_only, name) else stringResource(R.string.media_bar_hint),
      Modifier.fillMaxWidth().padding(horizontal = 8.dp),
      color = look.quiet,
      textAlign = TextAlign.Center,
      style = MaterialTheme.typography.bodySmall,
    )
  }
}

/** The size of the words on a tile and on the bar. Material has its own for them. */
@Composable
private fun tileWords() = if (isMaterial) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge

/** A tile: an icon and its word. One that [isOn] is violet, and its word says so too. Null is one that has no state. */
@Composable
private fun Tile(icon: ImageVector, words: String, modifier: Modifier, isTurned: Boolean = false, isOn: Boolean? = null, onClick: () -> Unit) {
  val look = LocalLook.current
  val ink = if (isOn == true) look.onFill else look.text
  val state = isOn?.let { Modifier.semantics { role = Role.Switch; toggleableState = ToggleableState(it) } } ?: Modifier
  // In Material a tile is grey, like the tiles of quick settings, and filled while it's on.
  val ground = if (isOn == true) look.fill else if (isMaterial) MaterialTheme.colorScheme.surfaceContainerHigh else look.soft
  Row(
    modifier.then(state).press(TILE, ground, onClick = onClick).padding(horizontal = 18.dp, vertical = 8.dp),
    Arrangement.spacedBy(12.dp),
    Alignment.CenterVertically,
  ) {
    Icon(icon, null, Modifier.size(26.dp).graphicsLayer { if (isTurned) rotationZ = 180f }, ink)
    Text(words, color = ink, fontWeight = FontWeight.Medium, style = tileWords())
  }
}

/**
 * The whole bar is the control. The light part is how far it's up. What lies on that part is drawn
 * dark and the rest light, so the words can be read at any level. A tap sets the level there, and a
 * drag follows the finger.
 */
@Composable
private fun VolumeBar(level: Int, isMuted: Boolean, modifier: Modifier, onHold: (Boolean) -> Unit, onLevel: (Int) -> Unit) {
  val look = LocalLook.current
  val isRightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl
  val name = stringResource(R.string.media_volume)
  val said = stringResource(if (isMuted) R.string.media_percent_muted else R.string.media_percent, level)
  val set by rememberUpdatedState(onLevel)
  val hold by rememberUpdatedState(onHold)
  // Only read while drawing, so a drag draws and does nothing else.
  val share = rememberUpdatedState(level / 100f)
  val inside = @Composable { ink: Color, room: Modifier ->
    Row(room.fillMaxWidth().fillMaxHeight().padding(start = 18.dp, end = 20.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
      Icon(if (isMuted) Icons.Mute else Icons.Loud, null, Modifier.size(26.dp), ink)
      Text(name, Modifier.weight(1f), color = ink, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis, style = tileWords())
      Text("$level", color = ink, fontWeight = FontWeight.Medium, maxLines = 1, style = tileWords().copy(fontFeatureSettings = "tnum"))
    }
  }
  val material = isMaterial
  val scheme = MaterialTheme.colorScheme
  // Material's bar draws its own parts, in a room where its handle can stand taller than the bar.
  val room = if (material) Modifier.heightIn(min = 76.dp, max = 76.dp) else Modifier.heightIn(min = 64.dp, max = 64.dp).clip(TILE).background(look.soft)
  val bar = remember { Path() }
  Box(
    modifier
      .then(room)
      .clearAndSetSemantics {
        contentDescription = name
        stateDescription = said
        progressBarRangeInfo = ProgressBarRangeInfo(level.toFloat(), 0f..100f, 100 / STEP - 1)
        setProgress { to ->
          set(to.roundToInt().coerceIn(0, 100))
          true
        }
      }
      .pointerInput(isRightToLeft) {
        awaitEachGesture {
          val finger = awaitFirstDown().also { it.consume() }
          hold(true)
          try {
            var at: Float? = finger.position.x
            while (at != null) {
              set(levelAt(at, size.width.toFloat(), isRightToLeft))
              val change = awaitPointerEvent().changes.firstOrNull { it.id == finger.id }
              change?.consume()
              at = change?.takeIf { it.pressed }?.position?.x
            }
          } finally {
            // Also when the phone takes the finger away.
            hold(false)
          }
        }
      },
  ) {
    if (material) {
      // Muted, the filled part is grey, and the words on it are the page's.
      val (filled, onFilled, handle) = if (isMuted) Triple(scheme.surfaceContainerHighest, scheme.onSurface, scheme.outline) else Triple(scheme.primary, scheme.onPrimary, scheme.primary)
      Box(Modifier.fillMaxSize().drawBehind { volumeBar(share.value, filled, handle, scheme.secondaryContainer, isRightToLeft, bar) })
      inside(scheme.onSecondaryContainer, Modifier)
      // What lies on the filled part is drawn again in its colour for words, so it can be read at any level.
      inside(
        onFilled,
        Modifier.drawWithContent {
          val wide = barParts((share.value * 100).roundToInt(), size.width / density).filled.dp.toPx()
          val from = if (isRightToLeft) size.width - wide else 0f
          clipRect(from, 0f, from + wide, size.height) { this@drawWithContent.drawContent() }
        },
      )
      return@Box
    }
    inside(look.text, Modifier)
    val full = if (isMuted) look.off else look.accent
    inside(
      look.front,
      Modifier.drawWithContent {
        val wide = size.width * share.value
        val from = if (isRightToLeft) size.width - wide else 0f
        clipRect(from, 0f, from + wide, size.height) {
          drawRect(full)
          this@drawWithContent.drawContent()
        }
      },
    )
  }
}
