package com.nascent.syncbridge.files

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.util.addPointerInputChange
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Form
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Shaped
import com.nascent.syncbridge.ui.SoftSquare
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.WavyLine
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch

// Files in the Material theme. What the screen holds and does is in FilesList.kt, for both themes.
// These are only the drawings: the slot, the bubble, a row, the papers and the empty shelf.

/** How far the paper in the slot is out while the computer only asks, and how much further once all of a file is here. */
private const val ASKING = 22f
private const val ALL_OF_IT = 14f

/**
 * How far the paper is out of the slot, in dp. Nothing while the computer says nothing, a little
 * while it asks, and further with every share of the file that has come. It never needs more room
 * than the slot has, so the list under it stays where it is.
 */
internal fun paperOut(isBusy: Boolean, share: Float) = if (isBusy) ASKING + ALL_OF_IT * share.coerceIn(0f, 1f) else 0f

/** Where the computer's files come out: a dark bar with a small light, and a paper as far out as its bytes have come. */
@Composable
internal fun MaterialSlot(isBusy: Boolean, share: Float, modifier: Modifier = Modifier) {
  val scheme = MaterialTheme.colorScheme
  val out by animateFloatAsState(paperOut(isBusy, share), Motion.pop, label = "paper")
  Box(modifier.size(132.dp, 44.dp), Alignment.TopCenter) {
    // Only its lower end shows. The edge in the page's colour sets it off from a bubble under it.
    Box(
      Modifier
        .padding(top = 8.dp)
        .size(88.dp, out.coerceAtLeast(0f).dp)
        .background(scheme.surface, RoundedCornerShape(bottomStart = 14.dp, bottomEnd = 14.dp))
        .padding(start = 2.dp, end = 2.dp, bottom = 2.dp)
        .background(scheme.secondaryContainer, RoundedCornerShape(bottomStart = 12.dp, bottomEnd = 12.dp)),
    )
    Box(Modifier.size(132.dp, 14.dp).background(scheme.inverseSurface, CircleShape), Alignment.CenterEnd) {
      Box(Modifier.padding(end = 6.dp).size(6.dp).background(if (isBusy) scheme.inversePrimary else scheme.outline, CircleShape))
    }
  }
}

/**
 * A paper with a folded corner and the drawing of its kind, flat. A thin edge in the page's colour
 * keeps papers apart that lie on each other.
 */
@Composable
internal fun FlatPaper(drawing: ImageVector, width: Dp, height: Dp, back: Color, ink: Color, modifier: Modifier = Modifier) {
  val edge = MaterialTheme.colorScheme.surface
  val sheet = remember { Path() }
  val fold = remember { Path() }
  val corner = min(width.value, height.value) * .28f
  Box(
    modifier.size(width, height).drawBehind {
      val (w, h) = size.width to size.height
      val round = 14.dp.toPx()
      val cut = corner.dp.toPx()
      sheet.rewind()
      sheet.moveTo(round, 0f)
      sheet.lineTo(w - cut, 0f)
      sheet.lineTo(w, cut)
      sheet.lineTo(w, h - round)
      sheet.arcTo(Rect(w - 2 * round, h - 2 * round, w, h), 0f, 90f, false)
      sheet.lineTo(round, h)
      sheet.arcTo(Rect(0f, h - 2 * round, 2 * round, h), 90f, 90f, false)
      sheet.lineTo(0f, round)
      sheet.arcTo(Rect(0f, 0f, 2 * round, 2 * round), 180f, 90f, false)
      sheet.close()
      drawPath(sheet, back)
      drawPath(sheet, edge, style = Stroke(2.dp.toPx()))
      // The corner, folded over.
      val small = 5.dp.toPx()
      fold.rewind()
      fold.moveTo(w - cut, 0f)
      fold.lineTo(w, cut)
      fold.lineTo(w - cut + small, cut)
      fold.arcTo(Rect(w - cut, cut - 2 * small, w - cut + 2 * small, cut), 90f, 90f, false)
      fold.close()
      drawPath(fold, ink, .22f)
    },
    Alignment.Center,
  ) {
    Icon(drawing, null, Modifier.padding(top = (corner / 3).dp).size(28.dp), ink)
  }
}

/** The room the three papers have, in dp, and where the send button is in it when it's as small as it gets. */
internal const val DECK_WIDTH = 220f
internal const val DECK_HEIGHT = 104f
internal const val BUTTON_FROM = 62f
internal const val BUTTON_WIDTH = 176f
internal const val BUTTON_HEIGHT = 56f

/**
 * How one paper lies in that room, in dp: where its upper left corner is, how large it is, how far
 * it's turned to the right, and how much of the thumb's way up it [follows].
 */
internal data class Lying(val left: Float, val top: Float, val width: Float, val height: Float, val turn: Float, val follows: Float) {
  /** Its two lower corners as they're seen, turned about its middle, when the front paper is lifted by [lift]. */
  fun lowerCorners(lift: Float): List<Pair<Float, Float>> {
    val (sine, cosine) = Math.toRadians(turn.toDouble()).let { sin(it).toFloat() to cos(it).toFloat() }
    val middle = left + width / 2 to top + height / 2 - lift * follows
    return listOf(-width / 2, width / 2).map { x ->
      val y = height / 2
      middle.first + x * cosine - y * sine to middle.second + x * sine + y * cosine
    }
  }
}

/** The two at the sides lean away, and the one in front is the one that's flicked. */
internal val SIDE_PAPERS = listOf(Lying(38f, 12f, 76f, 96f, -13f, .55f), Lying(106f, 12f, 76f, 96f, 12f, .55f))
internal val FRONT_PAPER = Lying(68f, 0f, 84f, 104f, 0f, 1f)

/**
 * Three papers tucked behind the send button, which carries its words. Flicking them up sends, and
 * so does the button, exactly as in the classic theme. Nothing clips a paper: it rises over the
 * list whole, and the only place one disappears is behind the button, which hides the papers'
 * lower ends at every size of text because it only grows downward and to the sides.
 */
@Composable
internal fun MaterialPapers(lift: Animatable<Float, AnimationVector1D>, onSend: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val view = LocalView.current
  val scope = rememberCoroutineScope()
  val seen = remember { Animatable(1f) }
  val (enough, farthest, away) = with(LocalDensity.current) { Triple(FAR_ENOUGH.toPx(), FARTHEST.toPx(), AWAY.toPx()) }
  // Past the point it leaves upwards as fast as it was flicked. Sooner, it springs back.
  val letGo = { speed: Float ->
    if (lift.value > enough) {
      onSend()
      scope.launch { seen.animateTo(0f, Motion.light) }
      scope.launch {
        lift.animateTo(lift.value + Motion.aside(away), Motion.leave, speed.coerceAtLeast(0f))
        lift.animateTo(0f, Motion.pop)
        seen.animateTo(1f, Motion.fade)
      }
    } else {
      scope.launch { lift.animateTo(0f, Motion.pop) }
    }
  }
  Box(Modifier.fillMaxWidth().padding(bottom = 16.dp), Alignment.TopCenter) {
    // The papers are a drawing, and lie the same way round in every language, so their lower ends are behind the button in all of them.
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) { Box(
      Modifier
        .size(DECK_WIDTH.dp, DECK_HEIGHT.dp)
        .pointerInput(Unit) {
          val speed = VelocityTracker()
          detectVerticalDragGestures(
            onDragStart = { speed.resetTracking() },
            onDragEnd = { letGo(-speed.calculateVelocity().y) },
            onDragCancel = { scope.launch { lift.animateTo(0f, Motion.pop) } },
          ) { change, dragged ->
            speed.addPointerInputChange(change)
            val to = (lift.value - dragged).coerceIn(0f, farthest)
            if (lift.value <= enough && to > enough) Touch.PastThePoint.play(view)
            scope.launch(start = CoroutineStart.UNDISPATCHED) { lift.snapTo(to) }
          }
        },
    ) {
      // The lower corners of the two at the sides end behind the button, however far they're lifted.
      val sides = listOf(
        Triple(Drawings.Music, scheme.tertiaryContainer, scheme.onTertiaryContainer),
        Triple(Drawings.Film, scheme.inversePrimary, scheme.onPrimaryContainer),
      )
      for ((lying, paper) in SIDE_PAPERS.zip(sides)) {
        val (drawing, back, ink) = paper
        FlatPaper(
          drawing,
          lying.width.dp,
          lying.height.dp,
          back,
          ink,
          Modifier.offset(lying.left.dp, lying.top.dp).graphicsLayer {
            rotationZ = lying.turn
            translationY = -lift.value.coerceAtMost(farthest) * lying.follows
          },
        )
      }
      FlatPaper(
        Drawings.Image,
        FRONT_PAPER.width.dp,
        FRONT_PAPER.height.dp,
        scheme.primaryContainer,
        scheme.onPrimaryContainer,
        Modifier.offset(FRONT_PAPER.left.dp, FRONT_PAPER.top.dp).graphicsLayer {
          translationY = -lift.value
          alpha = seen.value
        },
      )
    } }
    // Material's extended floating button. Its upper edge is always where the papers go behind it.
    Row(
      Modifier
        .padding(top = BUTTON_FROM.dp)
        .shadow(6.dp, RoundedCornerShape(16.dp))
        .background(scheme.primary, RoundedCornerShape(16.dp))
        .clip(RoundedCornerShape(16.dp))
        .clickable(role = Role.Button, onClick = onSend)
        .widthIn(min = BUTTON_WIDTH.dp)
        .heightIn(min = BUTTON_HEIGHT.dp)
        .padding(horizontal = 20.dp, vertical = 8.dp),
      Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
      Alignment.CenterVertically,
    ) {
      Icon(Icons.Send, null, Modifier.size(24.dp), scheme.onPrimary)
      Text(stringResource(R.string.send_files), color = scheme.onPrimary, style = MaterialTheme.typography.titleMedium)
    }
  }
}

/**
 * Something the computer is saying: "take this?", and then how far it is. A bubble in the
 * computer's colour, with a small tail that points up at the slot. The name has the whole width,
 * on up to three lines, because it's what the answer depends on.
 */
@Composable
internal fun MaterialBubble(file: Transfer, bridge: Bridge, hasTail: Boolean) {
  val scheme = MaterialTheme.colorScheme
  val shade = scheme.primaryContainer
  val ink = scheme.onPrimaryContainer
  val status = file.status
  // It grows out of the slot.
  val size = remember { Animatable(if (Motion.isStill) 1f else .9f) }
  val seen = remember { Animatable(0f) }
  LaunchedEffect(Unit) { launch { size.animateTo(1f, Motion.bubble) } }
  LaunchedEffect(Unit) { seen.animateTo(1f, Motion.fade) }
  Box(
    Modifier
      .fillMaxWidth()
      .graphicsLayer {
        transformOrigin = TransformOrigin(.5f, 0f)
        scaleX = size.value
        scaleY = size.value
        alpha = seen.value
      }
      .padding(start = 8.dp, end = 8.dp, top = 14.dp, bottom = 4.dp),
    Alignment.TopCenter,
  ) {
    if (hasTail) Box(Modifier.offset(y = (-7).dp).size(16.dp).graphicsLayer { rotationZ = 45f }.background(shade, RoundedCornerShape(4.dp)))
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(28.dp)).background(shade).padding(horizontal = 20.dp, vertical = 16.dp)) {
      Text(readable(file.name), color = ink, maxLines = 3, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium)
      if (status == Status.Offered) {
        // Only how much it is. The bubble already says who it's from.
        Text(
          file.files?.let { pluralStringResource(R.plurals.files_size, it, it, short(file.size)) } ?: short(file.size),
          Modifier.padding(top = 2.dp),
          color = ink,
          style = MaterialTheme.typography.bodyMedium,
        )
        OfferAnswers(file.id, scheme.surface, 48.dp, Modifier.padding(top = 14.dp)) { bridge.answerOffer(file.id, it) }
      } else {
        Row(Modifier.padding(top = 4.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
          Column(Modifier.weight(1f)) {
            Text(
              if (status is Status.Moving) progress(status.bytes, file.size) else stringResource(R.string.file_next),
              color = ink,
              style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"),
            )
            HowFarWavy(file, Modifier.padding(top = 6.dp), scheme.surface)
          }
          RoundButton(Icons.Close, stringResource(R.string.file_stop, file.name), 48.dp, Color.Transparent, ink) { bridge.cancel(file.id) }
        }
      }
    }
  }
}

/** Material's wavy line for how much of a file has moved. The waves travel while it moves, and it's straight while it waits. */
@Composable
private fun HowFarWavy(file: Transfer, modifier: Modifier, track: Color = MaterialTheme.colorScheme.secondaryContainer) {
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  WavyLine(done, modifier, track = track, isMoving = status is Status.Moving)
}

/**
 * One file or folder in the list: the drawing of its kind in a soft square, its name, an arrow for
 * which way it went with how things stand, and at the end what can be done. One that stopped says
 * why in the error's colour, and has "Try again" on a line of its own when that can help.
 * [touch] opens it, when it [canOpen]. [trouble] is why it didn't open, after a tap.
 */
@Composable
internal fun MaterialFile(file: Transfer, bridge: Bridge, isUp: Boolean, trouble: Int?, canOpen: Boolean, touch: Modifier) {
  val scheme = MaterialTheme.colorScheme
  val status = file.status
  val isBad = status is Status.Stopped
  val canRetry = isBad && isUp && bridge.reach == Reach.Here
  Row(
    Modifier.fillMaxWidth().clip(RoundedCornerShape(16.dp)).then(touch).heightIn(min = 72.dp).padding(start = 16.dp, end = 4.dp, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(16.dp),
    Alignment.CenterVertically,
  ) {
    // What this phone sent is grey, what came from the computer has the soft colour.
    SoftSquare(drawingFor(file), isGrey = isUp)
    Column(Modifier.weight(1f)) {
      Text(readable(file.name), maxLines = 1, overflow = TextOverflow.MiddleEllipsis, style = MaterialTheme.typography.bodyLarge)
      if (isBad || trouble != null) {
        Text(
          trouble?.let { stringResource(it) } ?: (status as? Status.Stopped)?.reason.orEmpty(),
          // What came of the tap is said aloud too.
          if (trouble == null) Modifier else Modifier.semantics { liveRegion = LiveRegionMode.Polite },
          color = scheme.error,
          style = MaterialTheme.typography.bodyMedium,
        )
        if (canRetry && trouble == null) {
          PillButton(
            stringResource(R.string.try_again),
            Modifier.padding(top = 8.dp),
            scheme.secondaryContainer,
            scheme.onSecondaryContainer,
            height = 48.dp,
            side = 20.dp,
            icon = Icons.Retry,
          ) { bridge.resend(file.id) }
        }
      } else {
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
          Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.padding(top = 2.dp).size(16.dp), scheme.onSurfaceVariant)
          Text(
            when (status) {
              is Status.Moving -> progress(status.bytes, file.size)
              Status.Finished -> stringResource(if (isUp) R.string.file_sent else R.string.file_saved)
              else -> stringResource(R.string.file_next)
            },
            color = scheme.onSurfaceVariant,
            style = MaterialTheme.typography.bodyMedium,
          )
        }
        if (status is Status.Moving) HowFarWavy(file, Modifier.padding(top = 6.dp))
      }
    }
    when {
      canOpen -> Text(stringResource(R.string.open), Modifier.padding(horizontal = 12.dp), color = scheme.primary, style = MaterialTheme.typography.labelLarge)
      // It's gone, or can't be opened from here. The line under the name says so.
      trouble != null -> Unit
      status == Status.Finished -> Icon(Icons.Check, null, Modifier.padding(horizontal = 8.dp).size(22.dp), scheme.primary)
      canRetry -> Unit
      else -> {
        val label = stringResource(if (isBad) R.string.file_forget else R.string.file_stop, file.name)
        RoundButton(Icons.Close, label, 48.dp, Color.Transparent, scheme.onSurfaceVariant) { bridge.cancel(file.id) }
      }
    }
  }
}

private val bookend by lazy { PathParser().parsePathString("M62 121V96a5 5 0 0 1 5-5h3v30Z").toPath() }

/**
 * Nothing here yet: an empty shelf, with one bookend waiting for something to hold up. No sentence
 * goes with it. Whoever shows it says so to a screen reader.
 */
@Composable
internal fun Shelf(modifier: Modifier = Modifier) {
  val scheme = MaterialTheme.colorScheme
  Shaped(Form.Cookie12, scheme.surfaceContainer, modifier.size(208.dp)) {
    Canvas(Modifier.size(208.dp)) {
      scale(size.width / 208f, Offset.Zero) {
        for (y in listOf(72f, 122f)) {
          drawRoundRect(scheme.outline, Offset(38f, y), Size(132f, 9f), CornerRadius(4.5f))
          for (x in listOf(56f, 152f)) drawLine(scheme.outlineVariant, Offset(x, y + 9f), Offset(x, y + 27f), 6f, StrokeCap.Round)
        }
        drawPath(bookend, scheme.primary)
        drawRoundRect(scheme.primary, Offset(58f, 117f), Size(30f, 5f), CornerRadius(2.5f))
      }
    }
  }
}
