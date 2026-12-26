package com.nascent.syncbridge.link

import android.app.ActivityManager
import android.app.ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND_SERVICE
import android.app.ApplicationExitInfo
import android.content.ComponentName
import android.content.Context
import android.service.notification.NotificationListenerService
import androidx.core.content.edit

private const val STOPPED = "stopped"
private const val SEEN_EXIT = "seen_exit"
private const val SWIPED_AT = "swiped_at"

/** When a phone ends the app because it was swiped away, that happens within this time. No person is that quick to stop it as well. */
private const val SOON = 3_000L

/** How the app's last run ended, as Android remembers it. */
data class Ending(val reason: Int, val status: Int, val importance: Int, val description: String, val time: Long)

/**
 * Whether someone stopped the app on purpose: "Force stop", "Stop" in the phone's list of active
 * apps, or a phone maker's own list of what runs in the background. Then it has to stay stopped.
 *
 * Swiping it out of the recent apps isn't that: closing the app is what the background service is
 * for. Neither is an update, a crash, or the phone needing the memory.
 *
 * Phone makers end apps in their own ways, and Android then only says that something killed it.
 * That counts too, but only for an app that was at work in the background: nothing but a person,
 * or a cleaner acting for one, ends those. [swipedAt] is when it was last swiped away, and
 * [tellsMemory] whether this phone says so when it was about memory.
 */
fun wasStopped(ending: Ending, swipedAt: Long, tellsMemory: Boolean): Boolean {
  if (ending.time - swipedAt in 0..SOON) return false
  val wasAtWork = ending.importance <= IMPORTANCE_FOREGROUND_SERVICE
  return when (ending.reason) {
    ApplicationExitInfo.REASON_USER_REQUESTED ->
      // Android files these two under the same reason.
      "remove task" !in ending.description && "installPackage" !in ending.description
    ApplicationExitInfo.REASON_SIGNALED -> ending.status == SIGKILL && wasAtWork && tellsMemory
    ApplicationExitInfo.REASON_OTHER, ApplicationExitInfo.REASON_UNKNOWN -> wasAtWork
    else -> false
  }
}

private const val SIGKILL = 9

/** Remembers that the app was stopped on purpose, until someone opens it again. */
class Stopped(private val context: Context) {
  private val settings = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)

  /** Call this once, when the app starts, for whatever reason it does. */
  fun check(): Boolean {
    val manager = context.getSystemService(ActivityManager::class.java)
    val last = runCatching { manager.getHistoricalProcessExitReasons(context.packageName, 0, 5) }.getOrNull()
      ?.firstOrNull { it.processName == context.packageName }
    // Each ending counts once. Otherwise an old one would stop the app again after it was opened.
    if (last != null && last.timestamp > settings.getLong(SEEN_EXIT, 0)) {
      val ending = Ending(last.reason, last.status, last.importance, last.description.orEmpty(), last.timestamp)
      val isStopped = wasStopped(ending, settings.getLong(SWIPED_AT, 0), ActivityManager.isLowMemoryKillReportSupported())
      settings.edit(commit = true) {
        putLong(SEEN_EXIT, last.timestamp)
        if (isStopped) putBoolean(STOPPED, true)
      }
    }
    return settings.getBoolean(STOPPED, false)
  }

  /** Someone opened the app, so it may stay connected again. */
  fun forget() {
    settings.edit { remove(STOPPED) }
    runCatching { NotificationListenerService.requestRebind(ComponentName(context, AlertListener::class.java)) }
  }

  companion object {
    /** The app was swiped out of the recent apps. Written at once: the phone may end the app right after. */
    fun swiped(context: Context) =
      context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE).edit(commit = true) { putLong(SWIPED_AT, System.currentTimeMillis()) }
  }
}
