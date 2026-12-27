package com.nascent.syncbridge.share

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.EngineBridge
import com.nascent.syncbridge.link.LinkOffer
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.hostIn
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.SoftSquare
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.WhoAsks
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import kotlinx.coroutines.delay

/** How long the sheet stays once it opened there, so it can be seen that it did. */
private const val ADMIRE = 1600L

/** What a refusal says: what happened, and what that means for the link. Null while there's none. */
internal data class Refusal(@param:StringRes val heading: Int, @param:StringRes val detail: Int, val canTryAgain: Boolean = false)

internal fun refusal(offer: LinkOffer?): Refusal? = when (offer) {
  null, LinkOffer.Waiting, LinkOffer.Opened -> null
  LinkOffer.SaidNo -> Refusal(R.string.remote_said_no, R.string.open_there_not)
  LinkOffer.Unanswered -> Refusal(R.string.remote_unanswered, R.string.open_there_not)
  LinkOffer.TooOld -> Refusal(R.string.sheet_nothing_sent, R.string.open_there_too_old)
  LinkOffer.Away -> Refusal(R.string.sheet_nothing_sent, R.string.sheet_away, canTryAgain = true)
}

/**
 * The small sheet over the app that a web address was shared from, while the computer asks its
 * person. Closing it doesn't take the question back, so it doesn't say "Stop".
 */
@Composable
fun OpenSheet(bridge: EngineBridge, address: String, onClose: () -> Unit) {
  val look = LocalLook.current
  val name = bridge.computer?.name ?: stringResource(R.string.your_computer)
  val offer = bridge.linkOffer
  val refusal = refusal(offer)
  val isOver = offer == LinkOffer.Opened
  LaunchedEffect(isOver) {
    if (isOver) {
      delay(ADMIRE)
      onClose()
    }
  }
  Box(Modifier.fillMaxSize().clickable(null, null, onClick = onClose), Alignment.BottomCenter) {
    val material = isMaterial
    // Dragging it down puts it away too, in Material. The question isn't taken back by that.
    Sheet(Modifier.clickable(null, null) {}, onDismiss = onClose) {
      val says = when {
        isOver -> stringResource(R.string.open_there_opened, name)
        refusal != null || bridge.reach != Reach.Here -> bridge.reach.inWords()
        else -> stringResource(R.string.remote_asked, name)
      }
      if (material) {
        WhoAsks(name, says, Modifier.padding(bottom = 16.dp), isAway = bridge.reach == Reach.Away, saying = Modifier.semantics { liveRegion = LiveRegionMode.Polite })
      } else {
        Row(Modifier.fillMaxWidth().padding(bottom = 14.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
          Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
            Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
          }
          Column(Modifier.weight(1f)) {
            Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
            Text(says, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, color = look.quiet, style = MaterialTheme.typography.bodySmall)
          }
        }
      }
      if (refusal != null) {
        Column(Modifier.fillMaxWidth().semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite }) {
          Text(stringResource(refusal.heading, name), style = MaterialTheme.typography.headlineSmall)
          Text(stringResource(refusal.detail, name), Modifier.padding(top = 4.dp), color = look.quiet, style = MaterialTheme.typography.bodyLarge)
        }
      } else {
        Row(Modifier.fillMaxWidth().heightIn(min = 60.dp), Arrangement.spacedBy(if (material) 12.dp else 14.dp), Alignment.CenterVertically) {
          if (material) {
            // The link in a soft square, as a file has its kind.
            SoftSquare(Drawings.Link)
          } else {
            Icon(Drawings.Link, null, Modifier.size(32.dp), look.accent)
          }
          Column(Modifier.weight(1f)) {
            Text(hostIn(address), fontWeight = if (material) FontWeight.Normal else FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
            Text(address, color = look.quiet, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall)
          }
          if (isOver) Icon(Icons.Check, null, Modifier.size(if (material) 22.dp else 20.dp), look.accent)
        }
      }
      if (!isOver) {
        Row(Modifier.fillMaxWidth().padding(top = if (refusal == null) 14.dp else 18.dp), Arrangement.spacedBy(10.dp)) {
          SoftButton(stringResource(R.string.close), Modifier.weight(1f), height = 48.dp, onClick = onClose)
          if (refusal?.canTryAgain == true) {
            PillButton(stringResource(R.string.try_again), Modifier.weight(1f), height = 48.dp) {
              bridge.tryAgain()
              bridge.offerLink(address)
            }
          }
        }
      }
    }
  }
}
