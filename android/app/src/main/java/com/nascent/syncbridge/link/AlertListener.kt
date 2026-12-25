package com.nascent.syncbridge.link

import android.app.KeyguardManager
import android.app.Notification
import android.os.PowerManager
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import com.nascent.syncbridge.SyncBridgeApp

/**
 * Hears about the notifications that show up on this phone, and passes them to the computer.
 *
 * The phone only starts this once someone has allowed SyncBridge to read notifications, in the
 * phone's own settings. Even then nothing leaves unless it's switched on in SyncBridge's Alerts
 * tab, and what leaves goes only to the paired computer, over the link. The tab also says which
 * apps may pass, and whether only while the phone is locked.
 */
class AlertListener : NotificationListenerService() {
  private val bridge get() = (application as SyncBridgeApp).bridge
  private val choices by lazy { AlertChoices(this) }

  /** What was last passed on for each notification, so that the same thing isn't shown twice. */
  private val said = mutableMapOf<String, String>()

  override fun onListenerConnected() {
    bridge.canReadAlerts = true
  }

  override fun onListenerDisconnected() {
    bridge.canReadAlerts = false
  }

  override fun onNotificationPosted(posted: StatusBarNotification) {
    if (!bridge.showsAlerts) return
    val notification = posted.notification
    // Not our own, not the ones that just sit there (music, a download, a call in progress),
    // not the header of a group, and not what the app itself marked as secret.
    if (posted.packageName == packageName || posted.isOngoing) return
    if (notification.flags and Notification.FLAG_GROUP_SUMMARY != 0) return
    if (notification.visibility == Notification.VISIBILITY_SECRET) return
    if (posted.packageName in choices.quiet) return
    if (choices.onlyLocked && isInUse()) return

    val extras = notification.extras
    val title = extras.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty().trim()
    val text = (extras.getCharSequence(Notification.EXTRA_BIG_TEXT) ?: extras.getCharSequence(Notification.EXTRA_TEXT))
      ?.toString().orEmpty().trim()
    if (title.isEmpty() && text.isEmpty()) return

    // Apps post the same notification again when nothing a person can see has changed.
    val now = "$title\n$text"
    if (said[posted.key] == now) return
    if (said.size >= MOST_REMEMBERED) said.clear()
    said[posted.key] = now

    bridge.sendAlert(posted.key, appName(posted.packageName), title, text)
  }

  override fun onNotificationRemoved(removed: StatusBarNotification) {
    said.remove(removed.key)
  }

  /** Whether someone is using the phone: its screen is on and it isn't locked. */
  private fun isInUse(): Boolean =
    getSystemService(PowerManager::class.java).isInteractive && !getSystemService(KeyguardManager::class.java).isKeyguardLocked

  /** The app's name as the phone shows it, or its package name if the phone won't say. */
  private fun appName(packageName: String): String =
    runCatching { packageManager.getApplicationLabel(packageManager.getApplicationInfo(packageName, 0)).toString() }
      .getOrDefault(packageName)
}

private const val MOST_REMEMBERED = 200
