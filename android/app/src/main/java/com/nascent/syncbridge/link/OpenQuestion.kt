package com.nascent.syncbridge.link

import android.content.Context
import android.content.Intent
import android.widget.Toast
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import com.nascent.syncbridge.R
import com.nascent.syncbridge.files.OfferAnswers
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.WhoAsks
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

/** What's said about an address that isn't simply a page out there. */
@get:StringRes
internal val Beware.words
  get() = when (this) {
    Beware.ThisPhone -> R.string.open_this_phone
    Beware.ThisNetwork -> R.string.open_this_network
    Beware.NotEncrypted -> R.string.open_not_encrypted
  }

/**
 * The computer would like this web address opened here. The question names the whole host, and the
 * whole address stands under it as it is: nothing is cut off, and nothing is turned into nicer
 * letters. If it's long, the sheet scrolls.
 */
@Composable
fun OpenQuestion(
  bridge: Bridge,
  link: LinkAsked,
  modifier: Modifier = Modifier,
  colour: Color = LocalLook.current.front,
  /** What putting the sheet away does, where that's possible. In Material it then has a handle to drag it away by. */
  onDismiss: (() -> Unit)? = null,
  onAnswer: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  if (isMaterial) {
    val scheme = MaterialTheme.colorScheme
    // The computer on top, then the question with the whole host in it, then the whole address as it is.
    return Sheet(modifier, onDismiss = onDismiss) {
      WhoAsks(name, null, Modifier.padding(bottom = 16.dp))
      Text(
        stringResource(R.string.open_question, hostIn(link.address), name),
        Modifier.fillMaxWidth().semantics {
          heading()
          liveRegion = LiveRegionMode.Polite
        },
        style = MaterialTheme.typography.titleLarge,
      )
      Text(link.address, Modifier.fillMaxWidth().padding(top = 4.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
      for (what in beware(link.address)) {
        Text(stringResource(what.words), Modifier.fillMaxWidth().padding(top = 6.dp), style = MaterialTheme.typography.labelLarge)
      }
      OfferAnswers(link.id, scheme.secondaryContainer, 56.dp, Modifier.padding(top = 24.dp), R.string.open, scheme.onSecondaryContainer, onAnswer)
    }
  }
  Sheet(modifier, colour) {
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
      Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
        Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
      }
      Column(Modifier.weight(1f)) {
        Text(
          stringResource(R.string.open_question, hostIn(link.address), name),
          Modifier.semantics {
            heading()
            liveRegion = LiveRegionMode.Polite
          },
          fontWeight = FontWeight.Medium,
          style = MaterialTheme.typography.labelLarge,
        )
        Text(link.address, Modifier.padding(top = 4.dp), color = look.quiet, style = MaterialTheme.typography.bodySmall)
        for (what in beware(link.address)) {
          Text(stringResource(what.words), Modifier.padding(top = 6.dp), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodySmall)
        }
      }
    }
    OfferAnswers(link.id, look.soft, 60.dp, Modifier.padding(top = 16.dp), R.string.open, onAnswer = onAnswer)
  }
}

/**
 * Answers exactly the question that was shown as [link]. A yes opens it first, and only if that
 * worked the computer hears yes. If another one took its place meanwhile, nothing happens.
 */
internal fun Context.answerLink(bridge: Bridge, link: LinkAsked, yes: Boolean) {
  if (bridge.linkAsked?.id != link.id) return
  val opened = yes && openInBrowser(link.address)
  if (yes && !opened) Toast.makeText(this, R.string.open_link_nothing, Toast.LENGTH_LONG).show()
  bridge.answerLink(link.id, opened)
}

/**
 * Opens a checked address in the phone's browser. Other apps can claim addresses for themselves, so
 * the browser is found with an address that nobody can claim, and then handed this one.
 */
internal fun Context.openInBrowser(address: String): Boolean {
  fun view(what: String) = Intent(Intent.ACTION_VIEW, what.toUri()).addCategory(Intent.CATEGORY_BROWSABLE)
  val open = view(address).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).apply { selector = view("https:") }
  return runCatching { startActivity(open) }.isSuccess
}
