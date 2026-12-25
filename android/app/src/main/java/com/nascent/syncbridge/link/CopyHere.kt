package com.nascent.syncbridge.link

import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import com.nascent.syncbridge.R
import com.nascent.syncbridge.SyncBridgeApp

/**
 * "Copy here", tapped on the notification about text from the computer. Putting something on the
 * clipboard is allowed in the background. Only reading it isn't.
 */
class CopyHere : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    // The text isn't in the intent: Android limits how much fits in one.
    val text = (context.applicationContext as SyncBridgeApp).bridge.clip ?: return
    val clipboard = context.getSystemService(ClipboardManager::class.java)
    clipboard.setPrimaryClip(ClipData.newPlainText(context.getString(R.string.app_name), text))
    context.getSystemService(NotificationManager::class.java).cancel(Notices.CLIP_ID)
  }

  companion object {
    fun tap(context: Context): PendingIntent =
      PendingIntent.getBroadcast(context, 0, Intent(context, CopyHere::class.java), PendingIntent.FLAG_IMMUTABLE)
  }
}
