package com.nascent.syncbridge.link

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import com.nascent.syncbridge.SyncBridgeApp

/** What was tapped on a notification: "Take it" or "No thanks" about a file, "No thanks" about alerts or a web address, or "Stop" while it rings. */
class Answer : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val answer = intent.data ?: return
    val bridge = (context.applicationContext as SyncBridgeApp).bridge
    when (answer.host) {
      ALERTS -> return bridge.answerAlerts(false)
      RING -> return bridge.stopRinging()
      ADDRESS -> return bridge.answerLink(answer.lastPathSegment?.toLongOrNull() ?: return, opens = false)
    }
    val id = answer.host?.toLongOrNull() ?: return
    bridge.answerOffer(id, accept = answer.path == YES)
  }

  companion object {
    private const val YES = "/yes"
    private const val ALERTS = "alerts"
    private const val RING = "ring"
    private const val ADDRESS = "address"

    /** What Android does when the button is tapped. Each file and each answer gets its own. */
    fun to(context: Context, id: Long, accept: Boolean) = send(context, "$id${if (accept) YES else "/no"}")

    /** A yes about alerts may have to open Android's page, which only a screen can: `OfferActivity.allowAlerts`. */
    fun noAlerts(context: Context) = send(context, "$ALERTS/no")

    /** The same about a web address: only a screen can open it. It says which question it's about. */
    fun noLink(context: Context, id: Long) = send(context, "$ADDRESS/no/$id")

    fun stopRinging(context: Context) = send(context, "$RING/stop")

    private fun send(context: Context, what: String): PendingIntent {
      val answer = Uri.parse("syncbridge-offer://$what")
      val intent = Intent(context, Answer::class.java).setData(answer)
      return PendingIntent.getBroadcast(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    }
  }
}
