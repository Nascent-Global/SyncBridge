package com.nascent.syncbridge.files

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.AwayNote
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.VioletPale
import kotlinx.coroutines.launch

/**
 * One screen, with no halves and no labels. On top the slot, where files from the computer come
 * out like paper from a printer. In the middle everything that moved, newest first. At the bottom
 * three papers tucked behind "Send files": flick one up, or tap the button. While the computer is
 * away the papers make way for a card that says so.
 */
@Composable
fun FilesList(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  val isAway = reach == Reach.Away
  val pick = filePicker(bridge::send)
  // What the computer is sending right now, or asking to send. Those are in bubbles under the
  // slot until they're here. Then they join the list like everything else.
  val arriving = bridge.transfers.filter {
    it.direction == Direction.ToPhone && (it.status == Status.Offered || it.status == Status.Waiting || it.status is Status.Moving)
  }
  val files = bridge.transfers - arriving.toSet()
  val isEmpty = arriving.isEmpty() && files.isEmpty()

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    Slot(arriving.isNotEmpty(), Modifier.align(Alignment.CenterHorizontally).padding(top = 6.dp))
    Column(
      Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp),
      if (isEmpty) Arrangement.SpaceBetween else Arrangement.Top,
    ) {
      for ((i, file) in arriving.withIndex()) Bubble(file, bridge, hasTail = i == 0)
      for (file in files) File(file, bridge)
      if (isEmpty) {
        // One line at each end, with the arrows that the list uses later.
        Pointing(Icons.Down, stringResource(R.string.files_none_down, bridge.computer.inWords()), Modifier.padding(top = 4.dp, bottom = 24.dp))
        if (!isAway) Pointing(Icons.Up, stringResource(R.string.files_none_up), Modifier.padding(bottom = 14.dp))
      }
    }
    AnimatedContent(
      isAway,
      transitionSpec = {
        (fadeIn(Motion.fade) + Motion.rise) togetherWith (fadeOut(Motion.fade) + Motion.sink) using SizeTransform(clip = false) { _, _ -> Motion.grow }
      },
      contentAlignment = Alignment.BottomCenter,
      label = "sending",
    ) { off ->
      if (off) AwayNote(bridge, Modifier.padding(start = 24.dp, end = 24.dp, top = 10.dp, bottom = 14.dp)) else Papers(pick)
    }
  }
}

/** Says what happens at the slot, or at the papers, before there's anything to list. */
@Composable
private fun Pointing(arrow: ImageVector, words: String, modifier: Modifier) {
  val look = LocalLook.current
  Row(modifier.fillMaxWidth(), Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally), Alignment.CenterVertically) {
    Icon(arrow, null, Modifier.size(14.dp), look.accent)
    Text(words, color = look.text.copy(alpha = .7f), style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
  }
}

/**
 * Where files from the computer come out. The paper is only just visible while nothing happens,
 * and comes a little further out while the computer is saying something.
 */
@Composable
private fun Slot(isBusy: Boolean, modifier: Modifier = Modifier) {
  val look = LocalLook.current
  val out by animateFloatAsState(if (isBusy) 1f else 0f, Motion.pop, label = "paper")
  Box(modifier.size(132.dp, 44.dp), Alignment.TopCenter) {
    Box(
      Modifier
        .padding(top = 6.dp)
        .size(96.dp, 20.dp + 10.dp * out)
        .clip(RoundedCornerShape(bottomStart = 16.dp, bottomEnd = 16.dp))
        .background(if (look.isDark) look.raised else look.soft)
        .border(1.5.dp, look.accent.copy(alpha = .45f), RoundedCornerShape(bottomStart = 16.dp, bottomEnd = 16.dp)),
    )
    Box(Modifier.size(132.dp, 12.dp).background(look.body, CircleShape), Alignment.CenterEnd) {
      Box(Modifier.padding(end = 5.dp).size(6.dp).background(look.accent.takeIf { look.isDark } ?: VioletPale, CircleShape))
    }
  }
}

/**
 * Something the computer is saying: "take this?", and then how far it is. A rounded rectangle
 * with a small tail that points up at the slot, in the darker shade that belongs to the computer.
 * The name has the whole width, because it's what the answer depends on.
 */
@Composable
private fun Bubble(file: Transfer, bridge: Bridge, hasTail: Boolean) {
  val look = LocalLook.current
  val shade = if (look.isDark) look.stripe else look.back
  val status = file.status
  val isOffered = status == Status.Offered
  Box(Modifier.fillMaxWidth().padding(top = 6.dp, bottom = 10.dp), Alignment.TopCenter) {
    if (hasTail) {
      Box(Modifier.offset(y = (-7).dp).size(18.dp).graphicsLayer { rotationZ = 45f }.background(shade, RoundedCornerShape(4.dp)))
    }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(shade).padding(start = 16.dp, end = 14.dp, top = 14.dp, bottom = 14.dp)) {
      Row(Modifier.heightIn(min = 48.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Icon(drawingFor(file), null, Modifier.size(34.dp), look.accent)
        Column(Modifier.weight(1f)) {
          Text(
            readable(file.name),
            maxLines = 3,
            overflow = TextOverflow.Ellipsis,
            fontWeight = FontWeight.Medium,
            style = MaterialTheme.typography.bodyLarge,
          )
          Text(
            when (status) {
              is Status.Moving -> progress(status.bytes, file.size)
              // Only how much it is. The bubble already says who it's from.
              Status.Offered -> file.files?.let { pluralStringResource(R.plurals.files_size, it, it, short(file.size)) } ?: short(file.size)
              else -> stringResource(R.string.file_next)
            },
            color = look.text.copy(alpha = .7f),
            style = MaterialTheme.typography.bodySmall,
          )
        }
        if (!isOffered) {
          RoundButton(Icons.Close, stringResource(R.string.file_stop, file.name), 48.dp, Color.Transparent, look.text) { bridge.cancel(file.id) }
        }
      }
      if (isOffered) {
        OfferAnswers(look.front, 48.dp, Modifier.padding(top = 12.dp)) { bridge.answerOffer(file.id, it) }
      } else {
        HowFar(file, look.front, Modifier.padding(top = 8.dp, bottom = 4.dp))
      }
    }
  }
}

/** A thin bar for how much of a file has moved. */
@Composable
private fun HowFar(file: Transfer, back: Color, modifier: Modifier) {
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Box(modifier.fillMaxWidth().height(3.dp).background(back, CircleShape)) {
    Box(Modifier.fillMaxWidth(done.coerceIn(0f, 1f)).height(3.dp).background(LocalLook.current.accent, CircleShape))
  }
}

/** How far a paper has to be flicked up before it counts. */
private val FAR_ENOUGH = 56.dp

/**
 * Three papers close together, standing behind the send button so that their lower part is
 * hidden. Flicking them up sends, and so does the button.
 */
@Composable
private fun Papers(onSend: () -> Unit) {
  val look = LocalLook.current
  val view = LocalView.current
  val scope = rememberCoroutineScope()
  val lift = remember { Animatable(0f) }
  val far = with(LocalDensity.current) { FAR_ENOUGH.toPx() }
  val paper = if (look.isDark) look.raised else VioletPale
  Box(Modifier.fillMaxWidth(), Alignment.TopCenter) {
    // Nothing shows below the middle of the button.
    Box(
      Modifier
        .size(220.dp, 104.dp)
        .clipToBounds()
        .pointerInput(Unit) {
          detectVerticalDragGestures(
            onDragEnd = {
              if (lift.value > far) {
                Touch.PastThePoint.play(view)
                onSend()
              }
              scope.launch { lift.animateTo(0f, Motion.pop) }
            },
            onDragCancel = { scope.launch { lift.animateTo(0f, Motion.pop) } },
          ) { _, dragged -> scope.launch { lift.snapTo((lift.value - dragged).coerceIn(0f, far * 1.6f)) } }
        },
      Alignment.BottomCenter,
    ) {
      for ((x, turn, drawing) in listOf(Triple(-38, -13f, Drawings.Text), Triple(38, 13f, Drawings.Image))) {
        Paper(
          drawing,
          Modifier.offset(x.dp, 6.dp).graphicsLayer {
            rotationZ = turn
            translationY = -lift.value * .55f
          }.size(60.dp, 74.dp),
          paper.copy(alpha = .75f),
          look.accent,
        )
      }
      Paper(Drawings.Film, Modifier.graphicsLayer { translationY = -lift.value }.size(68.dp, 84.dp), paper, look.accent)
    }
    PillButton(
      stringResource(R.string.send_files),
      Modifier.padding(start = 24.dp, end = 24.dp, top = 76.dp, bottom = 20.dp),
      height = 56.dp,
      side = 26.dp,
      icon = Icons.Send,
      onClick = onSend,
    )
  }
}

/**
 * One file or folder in the list: which way it went, how far it is, and what can be done about it.
 * One that came from the computer opens with a tap, unless it would install something.
 */
@Composable
private fun File(file: Transfer, bridge: Bridge) {
  val look = LocalLook.current
  val context = LocalContext.current
  val scope = rememberCoroutineScope()
  val status = file.status
  val isUp = file.direction == Direction.ToComputer
  val isBad = status is Status.Stopped
  // Why it didn't open, after a tap. Some reasons mean that another tap can't help either.
  var trouble by remember(file.id) { mutableStateOf<Int?>(null) }
  var isOpening by remember { mutableStateOf(false) }
  val canOpen = !isUp && status == Status.Finished && (file.files != null || file.saved != null && !installs(file.name)) &&
    (trouble == null || trouble == R.string.open_nothing)
  val touch = if (!canOpen) Modifier else Modifier.clickable(onClickLabel = stringResource(R.string.open), role = Role.Button) {
    if (isOpening) return@clickable
    isOpening = true
    scope.launch {
      trouble = open(context, file)
      isOpening = false
    }
  }
  Row(Modifier.fillMaxWidth().then(touch).heightIn(min = 72.dp).padding(vertical = 8.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
    Icon(drawingFor(file), null, Modifier.size(32.dp), look.accent)
    Column(Modifier.weight(1f)) {
      Text(readable(file.name), maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      val ink = if (isBad || trouble != null) look.danger else look.text.copy(alpha = .7f)
      Row(horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.padding(top = 2.5.dp).size(13.dp), ink)
        Text(
          trouble?.let { stringResource(it) } ?: when (status) {
            is Status.Moving -> progress(status.bytes, file.size)
            is Status.Stopped -> status.reason
            Status.Finished -> stringResource(if (isUp) R.string.file_sent else R.string.file_saved)
            Status.Waiting, Status.Offered -> stringResource(R.string.file_next)
          },
          // What came of the tap is said aloud too.
          if (trouble == null) Modifier else Modifier.semantics { liveRegion = LiveRegionMode.Polite },
          color = ink,
          style = MaterialTheme.typography.bodySmall,
        )
      }
      if (status is Status.Moving) HowFar(file, look.soft, Modifier.padding(top = 6.dp))
    }
    when {
      canOpen -> Text(
        stringResource(R.string.open),
        Modifier.padding(horizontal = 2.dp),
        color = look.softText,
        fontWeight = FontWeight.Medium,
        style = MaterialTheme.typography.bodyLarge,
      )
      // It's gone, or can't be opened from here. The line under the name says so.
      trouble != null -> Unit
      status == Status.Finished -> Icon(Icons.Check, null, Modifier.padding(end = 14.dp).size(20.dp), look.accent)
      isBad && isUp && bridge.reach == Reach.Here ->
        RoundButton(Icons.Retry, stringResource(R.string.try_again), 48.dp, Color.Transparent, look.text) { bridge.resend(file.id) }
      else -> {
        val label = stringResource(if (isBad) R.string.file_forget else R.string.file_stop, file.name)
        RoundButton(Icons.Close, label, 48.dp, Color.Transparent, look.text) { bridge.cancel(file.id) }
      }
    }
  }
  Hairline()
}
