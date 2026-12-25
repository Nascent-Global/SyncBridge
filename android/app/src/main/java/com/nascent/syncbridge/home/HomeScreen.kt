package com.nascent.syncbridge.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import android.text.format.DateUtils
import android.text.format.Formatter
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.ui.Alignment
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.R
import com.nascent.syncbridge.connect.Under
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook

/** Room for the features under it. */
val FEATURE_ROOM = 160.dp

/**
 * What's under the computer on Home: how things stand, a plain way to disconnect, and the latest
 * files. The computer itself, its name and the features are in Stage.
 */
@Composable
fun HomeWords(bridge: Bridge, reach: Reach, nameHeight: Dp, onDisconnect: () -> Unit, onOpenFiles: () -> Unit) =
  Under(.455f, FEATURE_ROOM) {
    val look = LocalLook.current
    Spacer(Modifier.height(nameHeight + 4.dp))
    Detail(
      stringResource(
        when (reach) {
          Reach.Here -> R.string.connected
          Reach.Reconnecting -> R.string.reconnecting
          Reach.Away -> R.string.away_detail
        },
      ),
    )
    Row(Modifier.padding(top = 16.dp), Arrangement.spacedBy(8.dp)) {
      if (reach == Reach.Away) {
        PillButton(stringResource(R.string.try_again), height = 44.dp, style = MaterialTheme.typography.bodyLarge, onClick = bridge::tryAgain)
      }
      PillButton(
        stringResource(R.string.disconnect),
        colour = look.circle,
        textColour = look.danger,
        height = 44.dp,
        style = MaterialTheme.typography.bodyLarge,
        onClick = onDisconnect,
      )
    }
    Latest(bridge, onOpenFiles)
  }

/** The last few files that went either way. It only ever shows real ones. */
@Composable
private fun Latest(bridge: Bridge, onOpenFiles: () -> Unit) {
  val look = LocalLook.current
  val files = bridge.transfers.filter { it.status == Status.Finished }.take(3)
  Column(
    Modifier
      .padding(top = 26.dp)
      .fillMaxWidth()
      .clip(RoundedCornerShape(26.dp))
      .background(if (look.isDark) Color.White.copy(alpha = .07f) else look.front)
      .clickable(onClick = onOpenFiles)
      .padding(18.dp, 16.dp),
    horizontalAlignment = Alignment.CenterHorizontally,
  ) {
    if (files.isEmpty()) {
      Text(stringResource(R.string.nothing_shared), style = MaterialTheme.typography.bodyLarge)
      Text(
        stringResource(R.string.nothing_shared_detail),
        Modifier.padding(top = 2.dp),
        color = look.text.copy(alpha = .7f),
        style = MaterialTheme.typography.bodySmall,
        textAlign = TextAlign.Center,
      )
      return@Column
    }
    Text(
      stringResource(R.string.latest),
      Modifier.fillMaxWidth().padding(bottom = 4.dp),
      color = look.text.copy(alpha = .7f),
      style = MaterialTheme.typography.bodySmall,
    )
    for (file in files) {
      val isUp = file.direction == Direction.ToComputer
      val way = stringResource(if (isUp) R.string.sent_to else R.string.received_from, bridge.computer.inWords())
      Row(
        // Read as one thing: which way it went, its name, and when.
        Modifier.heightIn(min = 44.dp).semantics(mergeDescendants = true) { contentDescription = way },
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
      ) {
        Box(Modifier.size(32.dp).background(look.soft, CircleShape), Alignment.Center) {
          Icon(if (isUp) Icons.Up else Icons.Down, null, Modifier.size(16.dp), look.accent)
        }
        Text(file.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.MiddleEllipsis, style = MaterialTheme.typography.bodyLarge)
        Text(howLongAgo(file.time), color = look.text.copy(alpha = .65f), style = MaterialTheme.typography.bodySmall)
      }
    }
  }
}

@Composable
private fun howLongAgo(time: Long): String {
  val now = System.currentTimeMillis()
  if (now - time < DateUtils.MINUTE_IN_MILLIS) return stringResource(R.string.just_now)
  return DateUtils.getRelativeTimeSpanString(time, now, DateUtils.MINUTE_IN_MILLIS).toString()
}

@Composable
fun HomeOffer(offer: Transfer, computer: Computer?, onAnswer: (Boolean) -> Unit) = Under(.53f, FEATURE_ROOM) {
  Heading(offer.name)
  Detail(sizeFrom(offer, computer), Modifier.padding(top = 6.dp))
  OfferButtons(Modifier.padding(top = 20.dp), onAnswer = onAnswer)
}

@Composable
fun sizeFrom(offer: Transfer, computer: Computer?): String {
  val size = Formatter.formatShortFileSize(LocalContext.current, offer.size)
  // A folder also says how much is in it.
  val files = offer.files ?: return stringResource(R.string.size_from, size, computer.inWords())
  return pluralStringResource(R.plurals.files_size_from, files, files, size, computer.inWords())
}

@Composable
fun OfferButtons(modifier: Modifier = Modifier, quiet: Color = LocalLook.current.circle, onAnswer: (Boolean) -> Unit) {
  val look = LocalLook.current
  Row(modifier, Arrangement.spacedBy(10.dp)) {
    PillButton(stringResource(R.string.no_thanks), Modifier, quiet, look.text) { onAnswer(false) }
    PillButton(stringResource(R.string.take_it)) { onAnswer(true) }
  }
}
