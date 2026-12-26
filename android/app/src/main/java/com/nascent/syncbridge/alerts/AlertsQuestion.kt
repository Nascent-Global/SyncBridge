package com.nascent.syncbridge.alerts

import android.content.Context
import android.os.SystemClock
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
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook

/** How long the question has to be there before an answer counts. A tap that comes sooner was meant for something else. */
private const val TIME_TO_SEE = 600L

/**
 * The computer would like this phone's alerts. It's the sheet that a file's question uses. When the
 * phone doesn't allow it yet, it says what comes after "Allow", because that opens Android's page.
 */
@Composable
fun AlertsQuestion(bridge: Bridge, modifier: Modifier = Modifier, colour: Color = LocalLook.current.front, onAnswer: (Boolean) -> Unit) {
  val look = LocalLook.current
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  val askedAt = remember { SystemClock.uptimeMillis() }
  // Kept, so that the words stay while the sheet leaves.
  val why = remember { if (bridge.canReadAlerts) R.string.alerts_teach else R.string.perm_read_why }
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
    OfferAnswers(look.soft, 60.dp, Modifier.padding(top = 16.dp), R.string.allow) {
      if (SystemClock.uptimeMillis() - askedAt >= TIME_TO_SEE) onAnswer(it)
    }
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
