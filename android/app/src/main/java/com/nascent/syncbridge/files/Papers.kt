package com.nascent.syncbridge.files

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.Trail
import com.nascent.syncbridge.ui.press
import androidx.compose.foundation.shape.CircleShape
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.Lilac
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.VioletDark
import com.nascent.syncbridge.ui.theme.VioletDeep
import com.nascent.syncbridge.ui.theme.VioletPale
import kotlin.math.abs
import kotlin.math.exp
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch

val PAPER_WIDTH = 92.dp

/** How far the middle paper can be pulled, in dp. It gets harder the closer it comes. */
private const val MOST_UP = 100f
private const val MOST_DOWN = 18f

/** Pulled further up than this, letting go sends. */
private const val POINT_OF_NO_RETURN = 90f
private val PAPER_HEIGHT = 113.dp

/** A sheet with its corner cut off. */
private val PaperShape: Shape = androidx.compose.foundation.shape.GenericShape { size, _ ->
  val round = size.width / 6
  val cut = size.width * .3f
  moveTo(round, 0f)
  lineTo(size.width - cut, 0f)
  lineTo(size.width, cut)
  lineTo(size.width, size.height - round)
  quadraticTo(size.width, size.height, size.width - round, size.height)
  lineTo(round, size.height)
  quadraticTo(0f, size.height, 0f, size.height - round)
  lineTo(0f, round)
  quadraticTo(0f, 0f, round, 0f)
}

/** The drawing that fits a folder, or a file's name. */
fun drawingFor(file: Transfer): ImageVector = if (file.files != null) Drawings.Folder else drawingFor(file.name)

fun drawingFor(name: String): ImageVector = when (name.substringAfterLast('.', "").lowercase()) {
  "jpg", "jpeg", "png", "gif", "webp", "heic", "avif", "svg", "bmp", "raw", "dng" -> Drawings.Image
  "mp4", "mov", "mkv", "webm", "avi", "m4v", "3gp" -> Drawings.Film
  "mp3", "m4a", "flac", "wav", "ogg", "opus", "aac" -> Drawings.Music
  "zip", "gz", "tar", "7z", "rar", "xz", "apk", "dmg" -> Drawings.Zip
  else -> Drawings.Text
}

@Composable
fun Paper(drawing: ImageVector, modifier: Modifier = Modifier, back: Color = Color.White, tint: Color = VioletDeep) {
  Box(
    modifier.size(PAPER_WIDTH, PAPER_HEIGHT).background(back, PaperShape),
    Alignment.Center,
  ) {
    Icon(drawing, null, Modifier.size(44.dp), tint)
  }
}

/**
 * Three papers to flick up, and a button for the same. Both open Android's file picker. When
 * there's little room, as [isTight] says, only the papers and the button stay.
 */
@Composable
fun Fan(isAway: Boolean, isTight: Boolean, computer: Computer?, onPick: () -> Unit) {
  val look = LocalLook.current
  val view = LocalView.current
  val scope = rememberCoroutineScope()
  val lift = remember { Animatable(0f) }
  var isPast by remember { mutableStateOf(false) }
  val density = view.resources.displayMetrics.density
  // How far the thumb has gone, which is further than the paper follows.
  var pulled by remember { mutableFloatStateOf(0f) }
  val drag = rememberDraggableState { step ->
    pulled += step
    // Like a rubber band: easy at first, then harder, and it never leaves its half of the screen.
    val reach = (if (pulled < 0) MOST_UP else MOST_DOWN) * density
    val stretched = reach * (1 - exp(-abs(pulled) / reach))
    // Undispatched, so each step lands before the next one or the letting go.
    scope.launch(start = CoroutineStart.UNDISPATCHED) { lift.snapTo(if (pulled < 0) -stretched else stretched) }
    val past = pulled < -POINT_OF_NO_RETURN * density
    if (past && !isPast) Touch.PastThePoint.play(view)
    isPast = past
  }
  Column(
    Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(24.dp, if (isTight) 8.dp else 24.dp),
    Arrangement.Center,
    Alignment.CenterHorizontally,
  ) {
    val source = remember { MutableInteractionSource() }
    val gestures = if (isAway) {
      Modifier.alpha(.45f)
    } else {
      Modifier
        .draggable(
          drag,
          Orientation.Vertical,
          onDragStopped = { speed ->
            val flicked = isPast || speed < -900f * density
            isPast = false
            pulled = 0f
            if (flicked) onPick()
            // Straight back to its place and no further. A bouncy spring made it dip below.
            lift.animateTo(0f, Motion.settle)
          },
        )
        .clickable(source, null, onClickLabel = stringResource(R.string.choose_files), role = Role.Button, onClick = onPick)
    }
    if (!isAway && !isTight) Trail(isUp = true, Color.White, Modifier.padding(bottom = 4.dp))
    Box(Modifier.size(250.dp, 134.dp).then(gestures), Alignment.TopCenter) {
      val side = if (isAway) look.screenAway else Lilac
      val tint = if (isAway) look.bodyAway else VioletDeep
      // They fan out a little more while the middle one is lifted.
      for ((sign, drawing) in listOf(-1 to Drawings.Music, 1 to Drawings.Film)) {
        Paper(
          drawing,
          Modifier.offset(y = 12.dp).graphicsLayer {
            val spread = 1 + (-lift.value / 160.dp.toPx()).coerceIn(0f, 1f) * .12f
            translationX = sign * 62.dp.toPx() * spread
            rotationZ = sign * 15f * spread
          },
          side,
          tint,
        )
      }
      Paper(
        Drawings.Image,
        Modifier.graphicsLayer {
          translationY = lift.value
          shadowElevation = if (isAway) 0f else 10.dp.toPx()
          shape = PaperShape
          ambientShadowColor = Night
          spotShadowColor = Night
        },
        if (isAway && look.isDark) Color(0xFF5A5189) else Color.White,
        tint,
      )
    }
    if (isAway) {
      Detail(stringResource(R.string.opens_up, computer.inWords()), Modifier.padding(top = 18.dp), look.greyText)
    } else {
      ChooseFiles(Modifier.padding(top = 14.dp), onPick)
      if (!isTight) Detail(stringResource(R.string.or_flick), Modifier.padding(top = 12.dp), Color.White)
    }
  }
}

/** The plain way to send: a button that looks like one. */
@Composable
fun ChooseFiles(modifier: Modifier = Modifier, onPick: () -> Unit) {
  Row(
    modifier
      .press(CircleShape, Color.White, onPick)
      .heightIn(min = 56.dp)
      .padding(start = 20.dp, end = 26.dp, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(10.dp),
    Alignment.CenterVertically,
  ) {
    Icon(Icons.Plus, null, Modifier.size(20.dp), VioletDark)
    Text(stringResource(R.string.choose_files), color = VioletDark, style = MaterialTheme.typography.labelLarge)
  }
}

/** The slot that files come out of. [peek] is how far the paper sticks out, from 0 to 1. */
@Composable
fun Slot(drawing: ImageVector?, isOff: Boolean, peek: Float) {
  val look = LocalLook.current
  val out by animateFloatAsState(peek, Motion.pop, label = "paper")
  val sheet = if (look.isDark) Color(0xFF3A2F70) else Color(0xFFEAE4FB)
  val line = if (look.isDark) Color(0xFF6B5BB0) else Color(0xFFB9A4FF)
  val shape = RoundedCornerShape(bottomStart = 18.dp, bottomEnd = 18.dp)
  Box(Modifier.alpha(if (isOff) .4f else 1f), Alignment.TopCenter) {
    // While it waits, arrowheads come out of it. A paper takes their place.
    if (drawing == null && !isOff) Trail(isUp = false, look.accent, Modifier.padding(top = 12.dp))
    Box(
      Modifier.padding(top = 7.dp).size(112.dp, 128.dp * out.coerceIn(0f, 1.1f)).clipToBounds(),
      Alignment.BottomCenter,
    ) {
      Box(
        Modifier.wrapContentHeight(Alignment.Bottom, unbounded = true).height(128.dp).fillMaxWidth().background(sheet, shape).border(1.5.dp, line, shape),
        Alignment.Center,
      ) {
        if (drawing != null) Icon(drawing, null, Modifier.size(50.dp), look.accent)
      }
    }
    Canvas(Modifier.size(168.dp, 14.dp)) {
      drawRoundRect(look.body, cornerRadius = CornerRadius(size.height / 2))
      drawCircle(if (look.isDark) VioletDeep else line, 3.dp.toPx(), Offset(size.width - 9.dp.toPx(), center.y))
    }
  }
}

/** One file on its way up. */
@Composable
fun Item(file: Transfer, bridge: Bridge) {
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(20.dp))
      .background(Color.White.copy(alpha = .14f))
      .drawBehind {
        val width = size.width * done.coerceIn(0f, 1f)
        if (width > 0f) drawRoundRect(Color.White.copy(alpha = .2f), Offset.Zero, Size(width, size.height), CornerRadius(20.dp.toPx()))
      }
      .heightIn(min = 66.dp)
      .padding(start = 18.dp, end = 9.dp, top = 8.dp, bottom = 8.dp),
    Arrangement.spacedBy(14.dp),
    Alignment.CenterVertically,
  ) {
    Icon(drawingFor(file), null, Modifier.size(30.dp), Color.White)
    Column(Modifier.weight(1f)) {
      Text(file.name, color = Color.White, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
      Text(
        when (status) {
          is Status.Moving -> progress(status.bytes, file.size)
          is Status.Stopped -> status.reason
          Status.Finished -> stringResource(R.string.file_sent, bridge.computer.inWords())
          Status.Waiting, Status.Offered -> stringResource(R.string.file_next)
        },
        color = VioletPale,
        style = MaterialTheme.typography.bodySmall,
      )
    }
    if (status is Status.Stopped && bridge.reach == com.nascent.syncbridge.link.Reach.Here) {
      PillButton(
        stringResource(R.string.try_again),
        colour = Color.White,
        textColour = VioletDark,
        height = 48.dp,
        style = MaterialTheme.typography.bodyLarge,
      ) { bridge.resend(file.id) }
    } else {
      val isOver = status is Status.Finished || status is Status.Stopped
      val label = stringResource(if (isOver) R.string.file_forget else R.string.file_stop, file.name)
      RoundButton(Icons.Close, label, 48.dp, Color.Transparent, Color.White) { bridge.cancel(file.id) }
    }
  }
}
