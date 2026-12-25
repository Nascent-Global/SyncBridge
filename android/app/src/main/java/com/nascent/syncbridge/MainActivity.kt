package com.nascent.syncbridge

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.view.WindowCompat
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.share.sharedFiles
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.share.sharedText
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.THEME_SETTING
import com.nascent.syncbridge.ui.theme.ThemeChoice

private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
private const val ASKED_TO_NOTIFY = "asked_to_notify"

class MainActivity : ComponentActivity() {
  private var access by mutableStateOf(Access.NotAsked)

  /** Chosen in Settings. It's remembered with the other settings. */
  private var theme by mutableStateOf(ThemeChoice.System)

  private val askAccess = registerForActivityResult(RequestPermission()) { granted ->
    access = if (granted) Access.Allowed else Access.Refused
  }

  /** Without it, files still arrive. They just wait in the app instead of asking. */
  private val askToNotify = registerForActivityResult(RequestPermission()) {}

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    useCodeFrom(intent)
    window.isNavigationBarContrastEnforced = false
    val settings = getSharedPreferences(SETTINGS, MODE_PRIVATE)
    theme = ThemeChoice.entries.getOrElse(settings.getInt(THEME_SETTING, 0)) { ThemeChoice.System }
    setContent {
      val isDark = when (theme) {
        ThemeChoice.System -> isSystemInDarkTheme()
        ThemeChoice.Light -> false
        ThemeChoice.Dark -> true
      }
      SyncbridgeTheme(isDark) {
        TryOut((application as SyncBridgeApp).bridge) { bridge ->
          val mayLook = access == Access.Allowed && bridge.computer == null
          LaunchedEffect(bridge, mayLook) { bridge.setLooking(mayLook) }
          // Staying connected by itself comes with a notification, and with one for each file.
          LaunchedEffect(bridge.connectsByItself == true) { if (bridge.connectsByItself == true) askToNotifyOnce() }
          // Until there's a computer, and the question about connecting by itself is answered,
          // the app is all about connecting. After that it's the tabs.
          val isHome = bridge.computer != null && bridge.connectsByItself != null
          val setDark = { isDark: Boolean ->
            WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = !isDark
          }
          AnimatedContent(
            isHome,
            transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
            label = "app",
          ) { home ->
            if (home) {
              Shell(
                bridge,
                theme,
                onTheme = {
                  theme = it
                  settings.edit().putInt(THEME_SETTING, it.ordinal).apply()
                },
                onOpenAppSettings = ::openSettings,
                onDark = setDark,
              )
            } else {
              Stage(
                bridge,
                access,
                // Sharing has its own small screen now, so nothing is ever shared into this one.
                0L,
                Feature.Files,
                onLeave = {},
                onAskAccess = { askAccess.launch(LOCAL_NETWORK) },
                onOpenSettings = ::openSettings,
                onDark = setDark,
              )
            }
          }
        }
      }
    }
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    useCodeFrom(intent)
  }

  private fun askToNotifyOnce() {
    if (Build.VERSION.SDK_INT < 33) return
    val settings = getSharedPreferences(SETTINGS, MODE_PRIVATE)
    if (settings.getBoolean(ASKED_TO_NOTIFY, false)) return
    settings.edit().putBoolean(ASKED_TO_NOTIFY, true).apply()
    if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
      askToNotify.launch(Manifest.permission.POST_NOTIFICATIONS)
    }
  }

  /** The computer's QR code is a link that opens this app, also from the phone's own camera. */
  private fun useCodeFrom(intent: Intent) {
    val code = intent.data?.takeIf { it.scheme == "syncbridge" } ?: return
    intent.data = null
    (application as SyncBridgeApp).bridge.useCode(code.toString())
  }

  /** It may have been changed in Android's settings meanwhile. */
  override fun onResume() {
    super.onResume()
    val isAllowed = Build.VERSION.SDK_INT < 37 || checkSelfPermission(LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
    if (isAllowed) access = Access.Allowed else if (access == Access.Allowed) access = Access.NotAsked
  }

  private fun openSettings() {
    startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
  }
}
