package com.nascent.syncbridge.link

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import com.nascent.syncbridge.R
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.alerts.AlertsQuestion
import com.nascent.syncbridge.alerts.answerAlerts
import com.nascent.syncbridge.files.OfferAnswers
import com.nascent.syncbridge.files.drawingFor
import com.nascent.syncbridge.files.readable
import com.nascent.syncbridge.files.sizeFrom
import com.nascent.syncbridge.ring.RingScreen
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.WhoAsks
import com.nascent.syncbridge.ui.show
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.chosenIsDark

/**
 * The computer wants to send something, would like this phone's alerts or a web address opened, or
 * rings this phone, and the app isn't on screen. This asks in a small sheet, with two buttons that are easy to hit.
 * It opens when the notification about it is tapped, and by itself while the home screen is showing,
 * if Android allows both things that takes: see `opensByItself`.
 */
class OfferActivity : ComponentActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    val bridge = (application as SyncBridgeApp).bridge
    // "Allow" was tapped on the notification. If nobody waits for that any more, it changes nothing.
    // On one that had only just come up it can't have been read, so then the sheet asks.
    val wasRead = intent.wasRead()
    if (intent.action == ALLOW_ALERTS && (wasRead || !bridge.alertsAsked)) {
      if (bridge.alertsAsked) answerAlerts(bridge, yes = true, isApart = true)
      return finish()
    }
    // The same for "Open". It carries the number of the address that was on the notification.
    if (intent.action == OPEN_LINK) {
      val link = bridge.linkAsked?.takeIf { it.id == intent.data?.host?.toLongOrNull() } ?: return finish()
      if (wasRead) {
        answerLink(bridge, link, yes = true)
        return finish()
      }
    }
    show { SyncbridgeTheme(chosenIsDark()) { OfferSheet(bridge, onClose = ::finish) } }
  }

  companion object {
    private fun intent(context: Context) = Intent(context, OfferActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

    /** What a tap on the notification does. */
    fun tap(context: Context): PendingIntent = PendingIntent.getActivity(context, 1, intent(context), PendingIntent.FLAG_IMMUTABLE)

    /** What "Allow" on the notification about alerts does. It has no sheet: it answers, and opens Android's page if that's still needed. */
    fun allowAlerts(context: Context): PendingIntent =
      PendingIntent.getActivity(context, 2, intent(context).setAction(ALLOW_ALERTS).postedNow(), RENEWED)

    /**
     * What "Open" on the notification about a web address does. Its number is in the address of the
     * intent, so each question has one of its own, and a tap can never count for a newer one.
     */
    fun openLink(context: Context, id: Long): PendingIntent = PendingIntent.getActivity(
      context,
      3,
      intent(context).setAction(OPEN_LINK).setData("syncbridge-address://$id".toUri()).postedNow(),
      RENEWED,
    )

    private const val OPEN_LINK = "com.nascent.syncbridge.OPEN_LINK"
    private const val ALLOW_ALERTS = "com.nascent.syncbridge.ALLOW_ALERTS"

    /** Opens the question right now. Android only allows that from the background with "Display over other apps". */
    fun show(context: Context) = runCatching { context.startActivity(intent(context)) }
  }
}

/** The oldest thing the computer is offering, with "No thanks" and "Take it", and then its questions about a web address and about alerts. While it rings, that comes first and has the whole screen. It closes once nothing is left to answer. */
@Composable
fun OfferSheet(
  bridge: Bridge,
  /** Whether the sheet can be put away without an answer. Where it can't, [onClose] does nothing, and Material's sheet has no handle. */
  canPutAway: Boolean = true,
  onClose: () -> Unit,
) {
  val look = LocalLook.current
  // Putting it away is the answer that changes nothing: the question stays in the notification.
  val putAway = onClose.takeIf { canPutAway }
  val offer = bridge.transfers.lastOrNull { it.status == Status.Offered }
  val link = bridge.linkAsked
  val isOver = offer == null && link == null && !bridge.alertsAsked && !bridge.isRinging
  LaunchedEffect(isOver) { if (isOver) onClose() }
  if (isOver) return
  val context = LocalContext.current
  if (bridge.isRinging) return RingScreen(bridge)

  // Tapping beside the sheet puts it away. The question stays in the notification.
  Box(Modifier.fillMaxSize().clickable(null, null, onClick = onClose), Alignment.BottomCenter) {
    if (offer == null && link != null) {
      OpenQuestion(bridge, link, Modifier.clickable(null, null) {}, onDismiss = putAway) { context.answerLink(bridge, link, it) }
      return@Box
    }
    if (offer == null) {
      AlertsQuestion(bridge, Modifier.clickable(null, null) {}, onDismiss = putAway) { context.answerAlerts(bridge, it, isApart = true) }
      return@Box
    }
    if (isMaterial) {
      val scheme = MaterialTheme.colorScheme
      // The computer and what it wants, the whole name of the file, how much it is, and the two answers.
      Sheet(Modifier.clickable(null, null) {}, onDismiss = putAway) {
        WhoAsks(bridge.computer?.name.orEmpty(), stringResource(R.string.offer_wants), Modifier.padding(bottom = 16.dp))
        Text(readable(offer.name), Modifier.fillMaxWidth(), maxLines = 3, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleLarge)
        Text(sizeFrom(offer, bridge.computer), Modifier.fillMaxWidth().padding(top = 4.dp), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
        OfferAnswers(offer.id, scheme.secondaryContainer, 56.dp, Modifier.padding(top = 24.dp), quietText = scheme.onSecondaryContainer) { bridge.answerOffer(offer.id, it) }
      }
      return@Box
    }
    Sheet(Modifier.clickable(null, null) {}) {
      Row(Modifier.fillMaxWidth().padding(bottom = 14.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Box(Modifier.size(44.dp).background(look.soft, CircleShape), Alignment.Center) {
          Icon(Drawings.Laptop, null, Modifier.size(26.dp), look.accent)
        }
        Column(Modifier.weight(1f)) {
          Text(bridge.computer?.name.orEmpty(), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
          Text(stringResource(R.string.offer_wants), color = look.quiet, style = MaterialTheme.typography.bodySmall)
        }
      }
      Row(Modifier.fillMaxWidth().heightIn(min = 60.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Icon(drawingFor(offer), null, Modifier.size(36.dp), look.accent)
        Column(Modifier.weight(1f)) {
          Text(readable(offer.name), maxLines = 3, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.labelLarge)
          Text(sizeFrom(offer, bridge.computer), color = look.quiet, style = MaterialTheme.typography.bodySmall)
        }
      }
      OfferAnswers(offer.id, look.soft, 60.dp, Modifier.padding(top = 16.dp)) { bridge.answerOffer(offer.id, it) }
    }
  }
}
