package com.nascent.syncbridge.share

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.files.drawingFor
import com.nascent.syncbridge.files.progress
import com.nascent.syncbridge.files.readable
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.EngineBridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import kotlinx.coroutines.delay

/** How long the sheet stays once everything has arrived, so it can be seen that it did. */
private const val ADMIRE = 1600L

/**
 * The small sheet over the app that something was shared from. It shows the files, or the text,
 * on their way to the computer, and closes by itself once they're there. [since] is when the
 * sharing started: everything that was sent from then on belongs to this sheet. A text that
 * [isPrivate] is sent, but not shown. [refusal] says why there's nothing to send at all.
 */
@Composable
fun SendSheet(
  bridge: EngineBridge,
  since: Long,
  text: String?,
  isPrivate: Boolean = false,
  copiedAt: Long? = null,
  refusal: String? = null,
  onClose: () -> Unit,
) {
  val look = LocalLook.current
  val computer = bridge.computer
  val files = bridge.transfers.filter { it.direction == Direction.ToComputer && it.time >= since }.reversed()
  val isTextThere = text != null && bridge.clips.any { !it.isFromComputer && it.text == text && it.time >= since }
  val textProblem = bridge.clipProblem.takeIf { text != null && !isTextThere }
  // Not on the list yet, because the phone is still being asked what they're called.
  val unlisted = if (text == null) bridge.unlistedSince(since) else 0
  val count = (files.size + unlisted).coerceAtLeast(1)
  val hasNoComputer = bridge.isReady && computer == null
  val failed = files.filter { it.status is Status.Stopped }
  val isOver = if (text != null) isTextThere else unlisted == 0 && files.isNotEmpty() && files.all { it.status == Status.Finished }
  val isLost = refusal != null || hasNoComputer || textProblem != null || failed.isNotEmpty() && failed.size == files.size && unlisted == 0
  LaunchedEffect(isOver) {
    if (isOver) {
      delay(ADMIRE)
      onClose()
    }
  }

  // Tapping beside the sheet puts it away. What's on its way keeps going.
  Box(Modifier.fillMaxSize().clickable(null, null, onClick = onClose), Alignment.BottomCenter) {
    Sheet(Modifier.clickable(null, null) {}) {
      Row(Modifier.fillMaxWidth().padding(bottom = 14.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
          Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
        }
        Column(Modifier.weight(1f)) {
          Text(computer?.name ?: stringResource(R.string.app_name), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
          Text(
            when {
              bridge.cannotStart -> stringResource(R.string.no_start)
              hasNoComputer -> stringResource(R.string.sheet_no_computer)
              refusal != null -> bridge.reach.inWords()
              isOver && text != null -> stringResource(R.string.sheet_ready)
              isOver -> pluralStringResource(R.plurals.sheet_arrived, files.size, files.size)
              bridge.reach != Reach.Here -> bridge.reach.inWords()
              text != null -> stringResource(R.string.sheet_sending_text)
              else -> pluralStringResource(R.plurals.sheet_sending, count, count)
            },
            color = look.text.copy(alpha = .7f),
            style = MaterialTheme.typography.bodySmall,
          )
        }
      }

      if (isLost) {
        Text(stringResource(R.string.sheet_nothing_sent), Modifier.fillMaxWidth(), style = MaterialTheme.typography.headlineSmall)
        Text(
          when {
            bridge.cannotStart -> stringResource(R.string.sheet_no_start_detail)
            hasNoComputer -> stringResource(R.string.sheet_no_computer_detail)
            refusal != null -> refusal
            textProblem != null && bridge.reach != Reach.Here -> stringResource(R.string.sheet_away, computer?.name.orEmpty())
            else -> textProblem ?: (failed.first().status as Status.Stopped).reason
          },
          Modifier.fillMaxWidth().padding(top = 4.dp),
          color = look.text.copy(alpha = .7f),
          style = MaterialTheme.typography.bodyLarge,
        )
        Row(Modifier.fillMaxWidth().padding(top = 18.dp), Arrangement.spacedBy(10.dp)) {
          SoftButton(stringResource(R.string.close), Modifier.weight(1f), height = 48.dp, onClick = onClose)
          if (!hasNoComputer && refusal == null) {
            PillButton(stringResource(R.string.try_again), Modifier.weight(1f), height = 48.dp) {
              bridge.tryAgain()
              if (text != null) bridge.sendClip(text, copiedAt, isPrivate) else failed.forEach { bridge.resend(it.id) }
            }
          }
        }
        return@Sheet
      }

      if (text != null) {
        val shown = if (isPrivate) stringResource(R.string.clip_private) else text
        Text(shown, Modifier.fillMaxWidth(), maxLines = 4, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
      }
      for (file in files.take(4)) Going(file, bridge)
      if (files.size > 4) {
        Text(
          pluralStringResource(R.plurals.sheet_more, files.size - 4, files.size - 4),
          Modifier.fillMaxWidth().padding(top = 6.dp),
          color = look.text.copy(alpha = .7f),
          style = MaterialTheme.typography.bodySmall,
        )
      }
      if (text == null && !isOver) {
        SoftButton(stringResource(R.string.sheet_stop), Modifier.padding(top = 14.dp).fillMaxWidth(), height = 48.dp) {
          bridge.stopSendingSince(since)
          onClose()
        }
      }
    }
  }
}

/** One file on its way: its drawing, its name, how far it is, and a tick once it's there. */
@Composable
private fun Going(file: Transfer, bridge: EngineBridge) {
  val look = LocalLook.current
  val status = file.status
  val done by animateFloatAsState(
    if (status is Status.Moving && file.size > 0) status.bytes / file.size.toFloat() else 0f,
    Motion.fade,
    label = "done",
  )
  Row(Modifier.fillMaxWidth().heightIn(min = 60.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
    Icon(drawingFor(file), null, Modifier.size(32.dp), look.accent)
    Column(Modifier.weight(1f)) {
      Text(readable(file.name), maxLines = 1, overflow = TextOverflow.MiddleEllipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
      Text(
        when (status) {
          is Status.Moving -> progress(status.bytes, file.size)
          is Status.Stopped -> status.reason
          Status.Finished -> stringResource(R.string.file_sent)
          Status.Waiting, Status.Offered -> stringResource(R.string.file_next)
        },
        color = if (status is Status.Stopped) look.danger else look.text.copy(alpha = .7f),
        style = MaterialTheme.typography.bodySmall,
      )
      if (status is Status.Moving) {
        Box(Modifier.padding(top = 6.dp).fillMaxWidth().height(3.dp).background(look.soft, CircleShape)) {
          Box(Modifier.fillMaxWidth(done.coerceIn(0f, 1f)).height(3.dp).background(look.accent, CircleShape))
        }
      }
    }
    if (status == Status.Finished) Icon(Icons.Check, null, Modifier.size(20.dp), look.accent)
  }
}
