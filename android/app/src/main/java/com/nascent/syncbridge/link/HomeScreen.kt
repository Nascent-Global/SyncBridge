package com.nascent.syncbridge.link

import android.app.AppOpsManager
import android.app.KeyguardManager
import android.app.usage.UsageEvents
import android.app.usage.UsageStatsManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.PowerManager
import android.os.Process
import android.provider.Settings
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** What the person has in front of them. */
internal enum class InFront { HomeScreen, AnotherApp, Unknown }

/** What a screen of an app did: it came to the front, something came in front of it, or it can't be seen any more. */
internal enum class Moved { Resumed, Paused, Stopped }

/**
 * Follows what comes to the front, from what Android tells of each app's screens, and says whether
 * the phone's home screen, the app [home], is there now.
 *
 * Android only tells about apps of this person. One in a work profile, a private space or a cloned
 * app never shows up here. But whatever comes in front of the home screen pauses it, and that does.
 * So the home screen is only in front when that's the last thing that happened to it. An app that
 * was just tapped counts as in front already, while it's still starting.
 */
internal class Following(private val home: String?) {
  var inFront = InFront.Unknown
    private set

  /** Which of the home screen's own screens came to the front last. */
  private var screen: String? = null

  fun moved(app: String?, screen: String?, how: Moved) {
    if (home == null) return
    when (how) {
      Moved.Resumed -> {
        inFront = if (app == home) InFront.HomeScreen else InFront.AnotherApp
        if (app == home) this.screen = screen
      }
      Moved.Paused -> if (app == home) inFront = InFront.AnotherApp
      // One of its screens stops only after the next one is there, as when its list of recent apps
      // goes. That's not the one in front.
      Moved.Stopped -> if (app == home && screen == this.screen && inFront == InFront.HomeScreen) inFront = InFront.AnotherApp
    }
  }
}

/**
 * The phone's home screen, if there's one. When nobody has chosen between several, Android names
 * the screen that asks which, and that isn't one of [all] that can be. It's Android itself, whose
 * dialogs would then look like a home screen.
 */
internal fun homeScreen(named: String?, all: Collection<String>) = named?.takeIf { it in all && it != "android" }

/**
 * Whether a question opens its sheet by itself while the app is closed. That's only over the home
 * screen: over another app it would be in the way of what someone is doing. Everything else, also
 * when the app can't tell, is a notification. This is the one place that decides, for every question
 * that has a sheet.
 */
internal fun opensByItself(
  inFront: InFront,
  /** Android lets the app show something over others, which it needs to open anything while it's closed. */
  mayOpen: Boolean,
  /** Android lets the app see what's in front. */
  mayLook: Boolean,
  isScreenOn: Boolean,
  isLocked: Boolean,
) = mayOpen && mayLook && isScreenOn && !isLocked && inFront == InFront.HomeScreen

/** How far back to look for what happened to the home screen last. Mostly the first is enough: the home screen comes to the front anew whenever the screen goes on. */
private val WINDOWS = listOf(60_000L, 10 * 60_000L, 60 * 60_000L)

/** Whether Android lets this app see which app is in front ("Usage access"). */
// Android 17 calls this one old, but has no other that works on the phones before it.
@Suppress("DEPRECATION")
internal fun Context.maySeeWhatIsInFront(): Boolean {
  val mode = getSystemService(AppOpsManager::class.java)
    .unsafeCheckOpNoThrow(AppOpsManager.OPSTR_GET_USAGE_STATS, Process.myUid(), packageName)
  return mode == AppOpsManager.MODE_ALLOWED ||
    mode == AppOpsManager.MODE_DEFAULT && checkSelfPermission(android.Manifest.permission.PACKAGE_USAGE_STATS) == PackageManager.PERMISSION_GRANTED
}

/** Whether both things are allowed that a question needs to open by itself. */
internal fun Context.mayAskByItself() = Settings.canDrawOverlays(this) && maySeeWhatIsInFront()

/**
 * Looks at the phone and decides with [opensByItself]. What's in front is only asked for when all
 * the rest is fine. It's compared with the home screen here and then forgotten: it's kept nowhere,
 * and it's in no log.
 */
internal suspend fun Context.isTimeToAsk(): Boolean = withContext(Dispatchers.IO) {
  fun decide(inFront: InFront) = opensByItself(
    inFront,
    mayOpen = Settings.canDrawOverlays(this@isTimeToAsk),
    mayLook = maySeeWhatIsInFront(),
    isScreenOn = getSystemService(PowerManager::class.java).isInteractive,
    isLocked = getSystemService(KeyguardManager::class.java).isKeyguardLocked,
  )
  decide(InFront.HomeScreen) && decide(whatIsInFront())
}

private fun Context.whatIsInFront(): InFront = runCatching {
  val home = homeScreen() ?: return InFront.Unknown
  val usage = getSystemService(UsageStatsManager::class.java)
  val now = System.currentTimeMillis()
  WINDOWS.firstNotNullOfOrNull { window ->
    val events = usage.queryEvents(now - window, now) ?: return@firstNotNullOfOrNull null
    val following = Following(home)
    val event = UsageEvents.Event()
    while (events.getNextEvent(event)) {
      val how = when (event.eventType) {
        UsageEvents.Event.ACTIVITY_RESUMED -> Moved.Resumed
        UsageEvents.Event.ACTIVITY_PAUSED -> Moved.Paused
        UsageEvents.Event.ACTIVITY_STOPPED -> Moved.Stopped
        else -> continue
      }
      following.moved(event.packageName, event.className, how)
    }
    following.inFront.takeIf { it != InFront.Unknown }
  }
}.getOrNull() ?: InFront.Unknown

private fun Context.homeScreen(): String? {
  val home = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME)
  val all = packageManager.queryIntentActivities(home, PackageManager.MATCH_DEFAULT_ONLY).mapNotNull { it.activityInfo?.packageName }
  return homeScreen(packageManager.resolveActivity(home, PackageManager.MATCH_DEFAULT_ONLY)?.activityInfo?.packageName, all)
}
