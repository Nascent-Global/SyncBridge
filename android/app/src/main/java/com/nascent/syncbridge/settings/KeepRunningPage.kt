package com.nascent.syncbridge.settings

import android.app.NotificationManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import java.util.Locale

/**
 * What this phone needs so that SyncBridge isn't stopped while it's closed. Each line says
 * whether it's done. The last one is only there on phones whose maker has such a page. Whether
 * it's done can't be checked from here, so it only ever offers the way there.
 */
@Composable
fun KeepRunningPage(bridge: Bridge, onOpenAppSettings: () -> Unit, onBack: () -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  val power = remember { context.getSystemService(PowerManager::class.java) }
  // Asked again whenever this comes back to the front, for instance from Android's own question.
  val isInFront = LocalWindowInfo.current.isWindowFocused
  var staysAwake by remember { mutableStateOf(power.isIgnoringBatteryOptimizations(context.packageName)) }
  var asksOver by remember { mutableStateOf(Settings.canDrawOverlays(context)) }
  val notices = remember { context.getSystemService(NotificationManager::class.java) }
  var notifies by remember { mutableStateOf(notices.areNotificationsEnabled()) }
  val autostart = remember { autostartPages(Build.MANUFACTURER, Build.BRAND) }
  LaunchedEffect(isInFront) {
    staysAwake = power.isIgnoringBatteryOptimizations(context.packageName)
    asksOver = Settings.canDrawOverlays(context)
    notifies = notices.areNotificationsEnabled()
  }

  Column(Modifier.fillMaxSize().statusBarsPadding()) {
    Row(Modifier.padding(start = 12.dp, top = 8.dp).heightIn(min = 52.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
      RoundButton(Icons.Back, stringResource(R.string.back), 48.dp, Color.Transparent, look.text, onClick = onBack)
      Text(stringResource(R.string.settings), style = MaterialTheme.typography.labelLarge)
    }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).navigationBarsPadding()) {
      Text(stringResource(R.string.keep_running), Modifier.padding(top = 10.dp), style = MaterialTheme.typography.headlineSmall)
      Text(
        stringResource(R.string.keep_running_why, bridge.computer.inWords()),
        Modifier.padding(top = 8.dp, bottom = 14.dp),
        color = look.text.copy(alpha = .7f),
        style = MaterialTheme.typography.bodyLarge,
      )
      val runs = bridge.connectsByItself == true
      Step(
        stringResource(R.string.keep_background),
        stringResource(if (runs) R.string.keep_allowed else R.string.keep_background_detail),
        runs,
        stringResource(R.string.keep_turn_on),
      ) { bridge.setConnectsByItself(true) }
      Step(
        stringResource(R.string.keep_notices),
        stringResource(if (notifies) R.string.keep_allowed else R.string.keep_notices_detail),
        notifies,
        stringResource(R.string.keep_turn_on),
      ) { if (!context.openNoticeSettings()) onOpenAppSettings() }
      Step(
        stringResource(R.string.keep_awake),
        stringResource(if (staysAwake) R.string.keep_allowed else R.string.keep_awake_detail),
        staysAwake,
        stringResource(R.string.keep_allow),
      ) { context.askToStayAwake() }
      Step(
        stringResource(R.string.keep_over),
        stringResource(if (asksOver) R.string.keep_allowed else R.string.keep_over_detail),
        asksOver,
        stringResource(R.string.keep_allow),
      ) { context.askToShowOver() }
      if (autostart.isNotEmpty()) {
        Step(stringResource(R.string.keep_autostart), stringResource(R.string.keep_autostart_detail), false, stringResource(R.string.open)) {
          if (!context.openFirst(autostart)) onOpenAppSettings()
        }
      }
    }
  }
}

/** One thing to allow: a tick once it is, or the button that leads there. */
@Composable
private fun Step(title: String, detail: String, isDone: Boolean, button: String, onClick: () -> Unit) {
  Line(title, detail, height = 88.dp) {
    if (isDone) {
      Icon(Icons.Check, null, Modifier.padding(end = 6.dp).size(22.dp), LocalLook.current.accent)
    } else {
      PillButton(button, height = 40.dp, style = MaterialTheme.typography.bodyLarge, onClick = onClick)
    }
  }
}

/** Android's own question about leaving this app out of battery saving. */
private fun Context.askToStayAwake() {
  val ask = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName"))
  runCatching { startActivity(ask) }.onFailure {
    runCatching { startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)) }
  }
}

/** Android's page for this app's notifications. Whether it opened. */
private fun Context.openNoticeSettings() = runCatching {
  startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
}.isSuccess

/** Android's page for letting this app show something over other apps. */
private fun Context.askToShowOver() {
  runCatching { startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName"))) }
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

/** Opens the first of these pages that's there. Whether one was. */
private fun Context.openFirst(pages: List<Pair<String, String>>) = pages.any { (app, page) ->
  runCatching { startActivity(Intent().setComponent(ComponentName(app, page)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }.isSuccess
}
