package com.nascent.syncbridge.alerts

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.graphics.Bitmap
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.core.graphics.drawable.toBitmap
import java.util.Locale
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** How large an icon is on the Alerts tab, in dp. It's drawn once at just that size. */
internal const val ICON = 40

/** More than fit on one screen. Their icons are ready before the tab is opened. */
private const val FIRST = 14

/**
 * An app on this phone that could have its alerts shown on the computer. [activity] is what opens
 * from the home screen, and [version] changes when the app is updated, or the phone's language.
 */
@Stable
class App(val id: String, val activity: String, val name: String, val version: String) {
  /** Comes a moment after the name. Only the row that shows it is drawn again. */
  var icon by mutableStateOf<ImageBitmap?>(null)
}

/**
 * Puts the list together: what's known already is kept, with its icon, and only what's new or
 * updated is made by [make]. By name, as people look for them.
 */
internal suspend fun <T> renew(known: List<App>, found: List<T>, id: (T) -> String, version: (T) -> String, make: suspend (List<T>) -> List<App>): List<App> {
  val before = known.associateBy { it.id }
  val (same, fresh) = found.partition { before[id(it)]?.version == version(it) }
  return (same.map { before.getValue(id(it)) } + if (fresh.isEmpty()) emptyList() else make(fresh)).sortedBy { it.name.lowercase() }
}

/**
 * The apps that have an icon on the phone's home screen, for the Alerts tab. SyncBridge itself is
 * left out. Asking Android for a hundred names and icons takes seconds, so that happens beside the
 * main thread, once, before anyone opens the tab, and what's found is kept while the app runs.
 */
object PhoneApps {
  private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

  /** A few at a time, so that it doesn't get in the way of anything else. */
  private val work = Dispatchers.IO.limitedParallelism(4)
  private var asking: Job? = null

  /** Null until it's known for the first time. */
  var all by mutableStateOf<List<App>?>(null)
    private set

  /**
   * Looks which apps there are, and gets the icons of the first ones, or of [everyone]. Cheap to
   * call again: then it only gets what's new.
   */
  fun look(context: Context, everyone: Boolean = false) {
    val app = context.applicationContext
    val before = asking
    asking = scope.launch {
      before?.join()
      val manager = app.packageManager
      val apps = withContext(work) { runCatching { renew(all.orEmpty(), found(app), { it.packageName }, ::versionOf) { named(it, manager) } }.getOrNull() } ?: return@launch
      if (apps != all) all = apps
      val size = (ICON * app.resources.displayMetrics.density).toInt()
      for (few in (if (everyone) apps else apps.take(FIRST)).filter { it.icon == null }.chunked(4)) {
        few.map { one -> async(work) { one to iconOf(one, manager, size) } }.awaitAll().forEach { (one, icon) -> one.icon = icon }
      }
    }
  }

  private fun found(context: Context): List<ActivityInfo> =
    context.packageManager.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER), 0)
      .map { it.activityInfo }
      .distinctBy { it.packageName }
      .filter { it.packageName != context.packageName }

  /** An update puts the app into a new place. */
  private fun versionOf(app: ActivityInfo) = "${app.applicationInfo.sourceDir} ${Locale.getDefault()}"

  /** Each name is read from the app's own file, so a few are read at a time. */
  private suspend fun named(apps: List<ActivityInfo>, manager: PackageManager) = withContext(work) {
    apps.map { async { App(it.packageName, it.name, it.loadLabel(manager).toString(), versionOf(it)) } }.awaitAll()
  }

  /** The icon at the size it's shown at, and already where the screen draws from, so that scrolling has nothing left to do. */
  private fun iconOf(app: App, manager: PackageManager, size: Int): ImageBitmap? = runCatching {
    val drawn = manager.getActivityIcon(ComponentName(app.id, app.activity)).toBitmap(size, size)
    (drawn.copy(Bitmap.Config.HARDWARE, false) ?: drawn).asImageBitmap()
  }.getOrNull()
}
