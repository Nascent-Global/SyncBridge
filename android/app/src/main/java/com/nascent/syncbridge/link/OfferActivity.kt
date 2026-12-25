package com.nascent.syncbridge.link

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.files.drawingFor
import com.nascent.syncbridge.home.sizeFrom
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.SoftButton
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.chosenIsDark

/**
 * The computer wants to send something, and the app isn't on screen. This asks in a small sheet
 * over whatever is open, with two buttons that are easy to hit. It opens when the notification
 * about the file is tapped, and by itself if "Ask over other apps" was allowed.
 */
class OfferActivity : ComponentActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    val bridge = (application as SyncBridgeApp).bridge
    setContent { SyncbridgeTheme(chosenIsDark()) { OfferSheet(bridge, onClose = ::finish) } }
  }

  companion object {
    private fun intent(context: Context) = Intent(context, OfferActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

    /** What a tap on the notification does. */
    fun tap(context: Context): PendingIntent = PendingIntent.getActivity(context, 1, intent(context), PendingIntent.FLAG_IMMUTABLE)

    /** Opens the question right now. Android only allows that from the background with "Display over other apps". */
    fun show(context: Context) = runCatching { context.startActivity(intent(context)) }
  }
}

/** The oldest thing the computer is offering, with "No thanks" and "Take it". It closes once nothing is left to answer. */
@Composable
private fun OfferSheet(bridge: Bridge, onClose: () -> Unit) {
  val look = LocalLook.current
  val offer = bridge.transfers.lastOrNull { it.status == Status.Offered }
  LaunchedEffect(offer == null) { if (offer == null) onClose() }
  if (offer == null) return

  // Tapping beside the sheet puts it away. The question stays in the notification.
  Box(Modifier.fillMaxSize().clickable(null, null, onClick = onClose), Alignment.BottomCenter) {
    Sheet(Modifier.clickable(null, null) {}) {
      Row(Modifier.fillMaxWidth().padding(bottom = 14.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
          Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
        }
        Column(Modifier.weight(1f)) {
          Text(bridge.computer?.name.orEmpty(), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
          Text(stringResource(R.string.offer_wants), color = look.text.copy(alpha = .7f), maxLines = 1, style = MaterialTheme.typography.bodySmall)
        }
      }
      Row(Modifier.fillMaxWidth().heightIn(min = 60.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Icon(drawingFor(offer), null, Modifier.size(36.dp), look.accent)
        Column(Modifier.weight(1f)) {
          Text(offer.name, maxLines = 2, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.labelLarge)
          Text(sizeFrom(offer, bridge.computer), color = look.text.copy(alpha = .7f), style = MaterialTheme.typography.bodySmall)
        }
      }
      Row(Modifier.fillMaxWidth().padding(top = 16.dp), Arrangement.spacedBy(10.dp)) {
        SoftButton(stringResource(R.string.no_thanks), Modifier.weight(1f), height = 60.dp) { bridge.answerOffer(offer.id, false) }
        PillButton(stringResource(R.string.take_it), Modifier.weight(1f), height = 60.dp) { bridge.answerOffer(offer.id, true) }
      }
    }
  }
}
