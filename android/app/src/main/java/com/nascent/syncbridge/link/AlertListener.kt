package com.nascent.syncbridge.link

import android.app.KeyguardManager
import android.app.Notification
import android.content.ComponentName
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import androidx.core.os.BundleCompat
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
  private val app get() = application as SyncBridgeApp
  private val bridge get() = app.bridge
  private val choices by lazy { AlertChoices(this) }

  /** What was passed on, so that the same thing isn't shown twice, and what's gone goes there too. */
  private val passed by lazy {
    val main = Handler(Looper.getMainLooper())
    PassedAlerts(
      later = { wait, then ->
        val task = Runnable(then)
        main.postDelayed(task, wait)
        val stop = { main.removeCallbacks(task) }
        stop
      },
      // Switched off while it was waiting: then it's not for the computer any more.
      onGone = { key -> if (bridge.showsAlerts) bridge.sendAlertGone(key) },
    )
  }

  override fun onListenerConnected() {
    // Android starts the app for this, also after someone stopped it. Then it lets go, until it's opened.
    if (app.isStopped) return letGo()
    bridge.listenerChanged(isAttached = true)
    bridge.closeAlert = ::close
  }

  /**
   * The computer's person closed this one there. Only what this phone sent to that computer can be
   * closed that way, whatever the computer names. It's forgotten first, so it isn't reported back
   * as gone.
   */
  private fun close(key: String) {
    passed.belongTo(bridge.computer?.id)
    if (!passed.isPassedOn(key)) return
    passed.drop(key)
    runCatching { cancelNotification(key) }
  }

  /**
   * Android ignores the wish to let go if it heard it before, even when it attached the listener
   * again since. So this takes the earlier one back first.
   */
  private fun letGo() {
    runCatching { requestRebind(ComponentName(this, AlertListener::class.java)) }
    runCatching { requestUnbind() }
  }

  override fun onListenerDisconnected() {
    if (app.isStopped) return
    bridge.closeAlert = null
    bridge.listenerChanged(isAttached = false)
    passed.forget()
  }

  override fun onDestroy() {
    passed.forget()
    super.onDestroy()
  }

  override fun onNotificationPosted(posted: StatusBarNotification) {
    if (app.isStopped) return
    // Also for one that isn't passed on this time: it's on the phone, so it isn't gone.
    passed.isHere(posted.key)
    if (!bridge.showsAlerts) return
    passed.belongTo(bridge.computer?.id)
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

    val words = "$title\n$text"
    if (!passed.isNew(posted.key, words)) return
    passed.say(posted.key, words, isPassedOn = bridge.sendAlert(posted.key, appName(posted), title, text))
  }

  override fun onNotificationRemoved(removed: StatusBarNotification) {
    if (app.isStopped) return
    passed.belongTo(bridge.computer?.id)
    if (bridge.showsAlerts) passed.remove(removed.key) else passed.drop(removed.key)
  }

  /** Whether someone is using the phone: its screen is on and it isn't locked. */
  private fun isInUse(): Boolean =
    getSystemService(PowerManager::class.java).isInteractive && !getSystemService(KeyguardManager::class.java).isKeyguardLocked

  /**
   * The app's name as the phone shows it above the notification. The notification carries it
   * itself: a name that stands in for the app's own, and what Android knows about the app, which
   * it adds to each one. That also works for apps without an icon on the home screen, which this
   * app can't look up. If neither says, it's nothing: a package name tells nobody anything.
   */
  private fun appName(posted: StatusBarNotification): String {
    val extras = posted.notification.extras
    // Any app can write a stand-in name into its notification, to pass for another app. Android
    // only believes the few it gave the right to, and so does this.
    val mayStandIn = packageManager.checkPermission(SUBSTITUTE_PERMISSION, posted.packageName) == PackageManager.PERMISSION_GRANTED
    val standIn = if (mayStandIn) runCatching { extras.getString(SUBSTITUTE_APP_NAME) }.getOrNull()?.trim() else null
    if (!standIn.isNullOrEmpty()) return standIn
    val label = runCatching {
      val app = BundleCompat.getParcelable(extras, APP_INFO, ApplicationInfo::class.java)
        ?: packageManager.getApplicationInfo(posted.packageName, 0)
      packageManager.getApplicationLabel(app).toString().trim()
    }.getOrNull()
    // An app without a name of its own is given its package name as its label.
    return label.takeUnless { it == posted.packageName }.orEmpty()
  }
}

/** Android's own names for these. They aren't in the list an app can use by name. */
private const val SUBSTITUTE_APP_NAME = "android.substName"
private const val SUBSTITUTE_PERMISSION = "android.permission.SUBSTITUTE_NOTIFICATION_APP_NAME"
private const val APP_INFO = "android.appInfo"
