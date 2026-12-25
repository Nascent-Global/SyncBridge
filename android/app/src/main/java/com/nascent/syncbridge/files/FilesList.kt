package com.nascent.syncbridge.files

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.offset
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.press
import com.nascent.syncbridge.ui.theme.VioletPale
import kotlinx.coroutines.launch
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.home.sizeFrom
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Title
import com.nascent.syncbridge.ui.atStart
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.VioletDeep

/**
 * One screen, with no halves and no labels. On top the slot, where files from the computer come
 * out like paper from a printer. In the middle everything that moved, newest first. At the bottom
 * three papers tucked behind the send button: flick one up, or tap the button.
 */
@Composable
fun FilesList(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  val look = LocalLook.current
  val isAway = reach == Reach.Away
  val picker = rememberLauncherForActivityResult(OpenMultipleDocuments()) { files ->
    if (files.isNotEmpty()) bridge.send(files)
  }
  // What the computer is sending right now, or asking to send. Those are in bubbles under the
  // slot until they're here. Then they join the list like everything else.
  val arriving = bridge.transfers.filter {
    it.direction == Direction.ToPhone && (it.status == Status.Offered || it.status == Status.Waiting || it.status is Status.Moving)
  }
  val files = bridge.transfers - arriving.toSet()

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    Slot(arriving.isNotEmpty(), Modifier.align(Alignment.CenterHorizontally).padding(top = 6.dp))
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp)) {
      for ((i, file) in arriving.withIndex()) Bubble(file, bridge, hasTail = i == 0)
      for (file in files) File(file, bridge)
      if (arriving.isEmpty() && files.isEmpty()) {
        Text(
          stringResource(R.string.files_none_detail, bridge.computer.inWords()),
          Modifier.fillMaxWidth().padding(top = 96.dp, start = 16.dp, end = 16.dp),
          color = look.text.copy(alpha = .7f),
          style = MaterialTheme.typography.bodyLarge,
          textAlign = TextAlign.Center,
        )
      }
    }
    Papers(isAway, stringResource(R.string.choose_files)) { picker.launch(arrayOf("*/*")) }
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
 */
@Composable
private fun Bubble(file: Transfer, bridge: Bridge, hasTail: Boolean) {
  val look = LocalLook.current
  val shade = if (look.isDark) look.stripe else look.back
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Box(Modifier.fillMaxWidth().padding(top = 6.dp, bottom = 10.dp), Alignment.TopCenter) {
    if (hasTail) {
      Box(Modifier.offset(y = (-7).dp).size(18.dp).graphicsLayer { rotationZ = 45f }.background(shade, RoundedCornerShape(4.dp)))
    }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(24.dp)).background(shade).padding(start = 18.dp, end = 10.dp, top = 12.dp, bottom = 12.dp)) {
      Row(Modifier.heightIn(min = 48.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Icon(drawingFor(file), null, Modifier.size(34.dp), look.accent)
        Column(Modifier.weight(1f)) {
          Text(file.name, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
          Text(
            when (status) {
              is Status.Moving -> progress(status.bytes, file.size)
              // Only how much it is. The bubble already says who it's from.
              Status.Offered -> file.files?.let { pluralStringResource(R.plurals.files_size, it, it, short(file.size)) } ?: short(file.size)
              else -> stringResource(R.string.file_next)
            },
            color = look.text.copy(alpha = .7f),
            maxLines = 2,
            style = MaterialTheme.typography.bodySmall,
          )
        }
        if (status == Status.Offered) {
          PillButton(stringResource(R.string.no), colour = look.front, textColour = look.softText, height = 40.dp) { bridge.answerOffer(file.id, false) }
          PillButton(stringResource(R.string.take_it), Modifier.padding(end = 6.dp), height = 40.dp) { bridge.answerOffer(file.id, true) }
        } else {
          RoundButton(Icons.Close, stringResource(R.string.file_stop, file.name), 44.dp, Color.Transparent, look.text) { bridge.cancel(file.id) }
        }
      }
      if (status != Status.Offered) {
        Box(Modifier.padding(top = 8.dp, end = 8.dp, bottom = 4.dp).fillMaxWidth().height(3.dp).background(look.front, CircleShape)) {
          Box(Modifier.fillMaxWidth(done.coerceIn(0f, 1f)).height(3.dp).background(look.accent, CircleShape))
        }
      }
    }
  }
}

/** How far a paper has to be flicked up before it counts. */
private val FAR_ENOUGH = 56.dp

/**
 * Three papers close together, standing behind the send button so that their lower part is
 * hidden. Flicking them up sends, and so does the button.
 */
@Composable
private fun Papers(isOff: Boolean, label: String, onSend: () -> Unit) {
  val look = LocalLook.current
  val view = LocalView.current
  val scope = rememberCoroutineScope()
  val lift = remember { Animatable(0f) }
  val far = with(LocalDensity.current) { FAR_ENOUGH.toPx() }
  val paper = if (look.isDark) look.raised else VioletPale
  Box(Modifier.fillMaxWidth().height(152.dp).alpha(if (isOff) .4f else 1f), Alignment.TopCenter) {
    // Nothing shows below the middle of the button.
    Box(
      Modifier
        .size(220.dp, 104.dp)
        .clipToBounds()
        .pointerInput(isOff) {
          if (isOff) return@pointerInput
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
    Box(
      Modifier.padding(top = 70.dp).size(68.dp).press(CircleShape, if (isOff) look.grey else VioletDeep) { if (!isOff) onSend() }.semantics { contentDescription = label },
      Alignment.Center,
    ) {
      Icon(Icons.Send, null, Modifier.size(30.dp), Color.White)
    }
  }
}

/** One file or folder in the list: which way it went, how far it is, and what can be done about it. */
@Composable
private fun File(file: Transfer, bridge: Bridge) {
  val look = LocalLook.current
  val status = file.status
  val isUp = file.direction == Direction.ToComputer
  val isBad = status is Status.Stopped
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Row(Modifier.fillMaxWidth().heightIn(min = 72.dp).padding(vertical = 8.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
    Icon(drawingFor(file), null, Modifier.size(32.dp), look.accent)
    Column(Modifier.weight(1f)) {
      Text(file.name, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      val ink = if (isBad) look.danger else look.text.copy(alpha = .7f)
      Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.size(13.dp), ink)
        Text(
          when (status) {
            is Status.Moving -> progress(status.bytes, file.size)
            is Status.Stopped -> status.reason
            Status.Finished -> if (isUp) stringResource(R.string.file_sent, bridge.computer.inWords()) else stringResource(R.string.file_saved)
            Status.Waiting, Status.Offered -> stringResource(R.string.file_next)
          },
          color = ink,
          maxLines = 2,
          style = MaterialTheme.typography.bodySmall,
        )
      }
      if (status is Status.Moving) {
        Box(Modifier.padding(top = 6.dp).fillMaxWidth().height(3.dp).background(look.soft, CircleShape)) {
          Box(Modifier.fillMaxWidth(done.coerceIn(0f, 1f)).height(3.dp).background(look.accent, CircleShape))
        }
      }
    }
    when {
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
