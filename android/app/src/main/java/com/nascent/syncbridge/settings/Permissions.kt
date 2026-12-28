package com.nascent.syncbridge.settings

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.ActivityManager
import android.app.NotificationManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.os.SystemClock
import android.provider.Settings
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.core.content.edit
import androidx.core.net.toUri
import com.nascent.syncbridge.link.AlertListener
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.maySeeWhatIsInFront
import java.util.Locale

/** When the page of the phone's maker was last opened from here. */
private const val AUTOSTART_OPENED = "autostart_opened"

/** What was refused twice, by name. */
private const val REFUSED = "refused_for_good"

/** What someone tapped the button of and then didn't allow, by name. The first start says what's off without each of these. */
internal const val TRIED = "tried"

/** What Android calls the ones that it has a question of its own for. */
private val Need.permission
  @SuppressLint("InlinedApi")
  get() = when (this) {
    Need.Network -> Manifest.permission.ACCESS_LOCAL_NETWORK
    Need.Notices -> Manifest.permission.POST_NOTIFICATIONS
    Need.Camera -> Manifest.permission.CAMERA
    else -> null
  }

/**
 * What this phone allows, and the way to change it. The Permissions page, the page after an update
 * and Home's card all read this one, so they can't say different things. It never asks by itself:
 * [allow] is only called for a tap.
 */
class Permissions internal constructor(private val activity: Activity, private val bridge: Bridge) {
  private val kept = activity.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private val autostart = autostartPages(Build.MANUFACTURER, Build.BRAND)
  private var seen by mutableStateOf(look())

  /**
   * What someone was asked for and didn't allow: a no to Android's question, or one of Android's
   * pages that was opened from here. A question that was only put away isn't one of them.
   */
  internal var tried by mutableStateOf(Need.entries.filter { it.name in kept.getStringSet(TRIED, null).orEmpty() }.toSet())
    private set

  private fun tried(need: Need) {
    if (need in tried) return
    tried = tried + need
    kept.edit { putStringSet(TRIED, tried.map { it.name }.toSet()) }
  }

  /** What the bridge knows is always up to date. The rest was asked the last time the app came to the front. */
  internal val phone
    get() = seen.copy(
      connectsByItself = bridge.connectsByItself == true,
      wantsAlerts = bridge.showsAlerts || bridge.alertsNeedAccess,
      readsAlerts = bridge.canReadAlerts,
    )
  internal val lines get() = permissions(phone)
  internal val afterUpdate get() = afterUpdate(phone)
  internal val missing get() = missing(phone)

  /** Whether Android won't ask about this any more, so that the way through its settings has to be said. */
  internal fun isRefused(need: Need) = need in phone.refused

  /** The maker of this phone, as it writes itself at the start of a sentence. */
  internal val maker = Build.MANUFACTURER.replaceFirstChar { it.titlecase(Locale.getDefault()) }

  /** Shows Android's question. The page puts it here, because only a screen can hear the answer. */
  internal var ask: (String) -> Unit = {}
  private var asking: Need? = null
  private var askedAt = 0L
  private var wasExplained = false

  internal fun lookAgain() {
    seen = look()
  }

  private fun look(): Phone {
    fun has(need: Need) = need.permission?.let { activity.checkSelfPermission(it) == PackageManager.PERMISSION_GRANTED } == true
    val refused = kept.getStringSet(REFUSED, null).orEmpty()
    return Phone(
      android = Build.VERSION.SDK_INT,
      reachesNetwork = Build.VERSION.SDK_INT < ASKS_ABOUT_NETWORK || has(Need.Network),
      connectsByItself = false,
      isRestricted = activity.getSystemService(ActivityManager::class.java).isBackgroundRestricted,
      notifies = activity.getSystemService(NotificationManager::class.java).areNotificationsEnabled(),
      staysAwake = activity.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(activity.packageName),
      hasAutostart = autostart.isNotEmpty(),
      autostartOpened = if (kept.contains(AUTOSTART_OPENED)) kept.getLong(AUTOSTART_OPENED, 0) else null,
      wantsAlerts = false,
      readsAlerts = false,
      hasCamera = activity.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY),
      sees = has(Need.Camera),
      asksOver = Settings.canDrawOverlays(activity),
      seesWhatIsInFront = activity.maySeeWhatIsInFront(),
      refused = Need.entries.filter { it.name in refused }.toSet(),
    )
  }

  /** Someone tapped the button of [need]: this asks, or opens the page where it can be allowed. */
  internal fun allow(need: Need) {
    val permission = need.permission
    if (permission != null && canAsk(need, phone)) {
      asking = need
      wasExplained = activity.shouldShowRequestPermissionRationale(permission)
      askedAt = SystemClock.uptimeMillis()
      ask(permission)
    } else {
      // A switch and a page that can't be checked have no "not allowed" to come back with.
      if (need != Need.ByItself && need != Need.Autostart) tried(need)
      open(need)
    }
  }

  internal fun answered(isAllowed: Boolean) {
    val need = asking ?: return
    asking = null
    val canExplain = need.permission?.let(activity::shouldShowRequestPermissionRationale) == true
    val came = asked(isAllowed, wasExplained, canExplain, SystemClock.uptimeMillis() - askedAt)
    val isForGood = came == Asked.NoForGood || came == Asked.Unseen
    val refused = kept.getStringSet(REFUSED, null).orEmpty()
    kept.edit { putStringSet(REFUSED, if (isForGood) refused + need.name else refused - need.name) }
    if (came == Asked.No || came == Asked.NoForGood) tried(need)
    lookAgain()
    // Android showed nothing, so the page is what the tap was for.
    if (came == Asked.Unseen) open(need)
  }

  private fun open(need: Need) {
    when (need) {
      Need.ByItself -> bridge.setConnectsByItself(true)
      Need.Network, Need.Camera, Need.Background -> activity.openAppPage()
      Need.Notices -> activity.openFirst(
        Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, activity.packageName),
      )
      Need.Battery -> activity.askToStayAwake()
      Need.ReadAlerts -> activity.openAlertAccess()
      Need.Over -> activity.openFirst(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, activity.itself))
      // Its own page for this app, or the list of all apps on a phone without that.
      Need.Usage -> activity.openFirst(
        Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS, activity.itself),
        Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS),
      )
      Need.Autostart -> {
        activity.openFirst(*autostart.map { (app, page) -> Intent().setComponent(ComponentName(app, page)) }.toTypedArray())
        kept.edit { putLong(AUTOSTART_OPENED, System.currentTimeMillis()) }
        lookAgain()
      }
    }
  }
}

/** The one [Permissions] of a screen. It looks again each time the app comes back to the front. */
@Composable
fun rememberPermissions(bridge: Bridge): Permissions {
  val activity = checkNotNull(LocalActivity.current)
  val permissions = remember(bridge) { Permissions(activity, bridge) }
  val launcher = rememberLauncherForActivityResult(RequestPermission()) { permissions.answered(it) }
  permissions.ask = { launcher.launch(it) }
  val isInFront = LocalWindowInfo.current.isWindowFocused
  LaunchedEffect(permissions, isInFront) { if (isInFront) permissions.lookAgain() }
  return permissions
}

private val Context.itself get() = "package:$packageName".toUri()

/** Android's own page about this app. */
internal fun Context.openAppPage() = openFirst()

/** Opens the first of these pages that's there, or else the one that Android has about this app. */
private fun Context.openFirst(vararg pages: Intent) {
  val last = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, itself)
  (pages.toList() + last).any { page -> runCatching { startActivity(page) }.isSuccess }
}

/** Android's own question about leaving this app out of battery saving. */
@SuppressLint("BatteryLife")
private fun Context.askToStayAwake() = openFirst(
  Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, itself),
  Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS),
)

/**
 * Opens the page where the phone may let SyncBridge read notifications: SyncBridge's own one, or the
 * list of all apps on a phone without that. [isApart] opens it as a thing of its own, for a screen
 * that goes away at once.
 */
internal fun Context.openAlertAccess(isApart: Boolean = false) {
  val listener = ComponentName(this, AlertListener::class.java).flattenToString()
  val pages = listOf(
    Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS).putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, listener),
    Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS),
  )
  if (isApart) pages.forEach { it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
  openFirst(*pages.toTypedArray())
}

/**
 * Where the maker of this phone keeps "may this app start by itself", as an app and its page. Empty
 * for a phone that has no such thing. Android doesn't let an app look which others are there, so
 * this goes by the maker. One maker may have moved the page, so there can be more than one to try.
 */
internal fun autostartPages(maker: String, brand: String): List<Pair<String, String>> {
  val names = setOf(maker.lowercase(Locale.ROOT), brand.lowercase(Locale.ROOT))
  fun isOneOf(vararg known: String) = known.any { it in names }
  val coloros = listOf(
    "com.oplus.safecenter" to "com.oplus.safecenter.startupapp.StartupAppListActivity",
    "com.coloros.safecenter" to "com.coloros.safecenter.permission.startup.StartupAppListActivity",
  )
  return when {
    isOneOf("vivo", "iqoo") -> listOf(
      "com.vivo.permissionmanager" to "com.vivo.permissionmanager.activity.BgStartUpManagerActivity",
      "com.iqoo.secure" to "com.iqoo.secure.ui.phoneoptimize.BgStartUpManager",
    )
    isOneOf("xiaomi", "redmi", "poco") -> listOf("com.miui.securitycenter" to "com.miui.permcenter.autostart.AutoStartManagementActivity")
    isOneOf("oppo", "realme", "oneplus") -> coloros
    isOneOf("huawei") -> listOf("com.huawei.systemmanager" to "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity")
    else -> emptyList()
  }
}
