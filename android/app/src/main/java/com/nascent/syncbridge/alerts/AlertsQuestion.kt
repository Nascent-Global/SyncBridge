package com.nascent.syncbridge.alerts

import android.content.Context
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
import androidx.compose.runtime.remember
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
import com.nascent.syncbridge.R
import com.nascent.syncbridge.files.OfferAnswers
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.settings.openAlertAccess
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.WhoAsks
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

/**
 * The computer would like this phone's alerts. It's the sheet that a file's question uses. When the
 * phone doesn't allow it yet, it says what comes after "Allow", because that opens Android's page.
 */
@Composable
fun AlertsQuestion(
  bridge: Bridge,
  modifier: Modifier = Modifier,
  colour: Color = LocalLook.current.front,
  /** What putting the sheet away does, where that's possible. In Material it then has a handle to drag it away by. */
  onDismiss: (() -> Unit)? = null,
  onAnswer: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  // Kept, so that the words stay while the sheet leaves.
  val why = remember { if (bridge.canReadAlerts) R.string.alerts_teach else R.string.perm_read_why }
  if (isMaterial) {
    val scheme = MaterialTheme.colorScheme
    return Sheet(modifier, onDismiss = onDismiss) {
      WhoAsks(name, null, Modifier.padding(bottom = 16.dp))
      Text(
        stringResource(R.string.alerts_asked, name),
        Modifier.fillMaxWidth().semantics {
          heading()
          liveRegion = LiveRegionMode.Polite
        },
        style = MaterialTheme.typography.titleLarge,
      )
      Text(stringResource(why, name), Modifier.fillMaxWidth().padding(top = 4.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
      OfferAnswers("alerts", scheme.secondaryContainer, 56.dp, Modifier.padding(top = 24.dp), R.string.allow, scheme.onSecondaryContainer, onAnswer)
    }
  }
  Sheet(modifier, colour) {
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
      Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
        Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
      }
      Column(Modifier.weight(1f)) {
        Text(
          stringResource(R.string.alerts_asked, name),
          Modifier.semantics {
            heading()
            liveRegion = LiveRegionMode.Polite
          },
          fontWeight = FontWeight.Medium,
          style = MaterialTheme.typography.labelLarge,
        )
        Text(stringResource(why, name), Modifier.padding(top = 4.dp), color = look.quiet, style = MaterialTheme.typography.bodySmall)
      }
    }
    OfferAnswers("alerts", look.soft, 60.dp, Modifier.padding(top = 16.dp), R.string.allow, onAnswer = onAnswer)
  }
}

/**
 * Answers it, and after a yes leads straight to Android's page if that's still needed. A tap on a
 * question that's gone, or just leaving, does nothing at all.
 */
internal fun Context.answerAlerts(bridge: Bridge, yes: Boolean, isApart: Boolean = false) {
  if (!bridge.alertsAsked) return
  bridge.answerAlerts(yes)
  if (yes && !bridge.canReadAlerts) openAlertAccess(isApart)
}
