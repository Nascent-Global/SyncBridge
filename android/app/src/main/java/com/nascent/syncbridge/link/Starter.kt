package com.nascent.syncbridge.link

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import com.nascent.syncbridge.SyncBridgeApp

/** Connects again after the phone restarted or the app was updated, if that was chosen. */
class Starter : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    if (intent.action != Intent.ACTION_BOOT_COMPLETED && intent.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
    // Someone stopped it, and that also holds after a restart.
    if ((context.applicationContext as SyncBridgeApp).isStopped) return
    // "Connect by itself" is only ever on while there's a computer.
    val settings = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
    if (!settings.getBoolean(BY_ITSELF, false)) return
    runCatching { context.startForegroundService(Intent(context, LinkService::class.java)) }
      .onFailure { Log.w("SyncBridge", "Couldn't start with the phone", it) }
  }
}
