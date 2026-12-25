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
import com.nascent.syncbridge.ui.theme.ThemeChoice

private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
private const val ASKED_TO_NOTIFY = "asked_to_notify"
private const val THEME = "theme"

class MainActivity : ComponentActivity() {
  private var access by mutableStateOf(Access.NotAsked)

  /** When something was last shared into the app, or 0, and which feature shows it. */
  private var sharedAt by mutableLongStateOf(0)
  private var sharedTo by mutableStateOf(Feature.Files)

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
    // Not again when Android rebuilds the screen: it hands over the same intent then.
    if (savedInstanceState == null) sendWhatWasShared(intent)
    window.isNavigationBarContrastEnforced = false
    val settings = getSharedPreferences(SETTINGS, MODE_PRIVATE)
    theme = ThemeChoice.entries.getOrElse(settings.getInt(THEME, 0)) { ThemeChoice.System }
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
                sharedAt,
                sharedTo,
                theme,
                onTheme = {
                  theme = it
                  settings.edit().putInt(THEME, it.ordinal).apply()
                },
                onLeave = ::finish,
                onDark = setDark,
              )
            } else {
              Stage(
                bridge,
                access,
                sharedAt,
                sharedTo,
                onLeave = ::finish,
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
    sendWhatWasShared(intent)
  }

  /** "Share" in another app leads here. What was shared goes straight to the computer. */
  private fun sendWhatWasShared(intent: Intent) {
    val bridge = (application as SyncBridgeApp).bridge
    val files = intent.sharedFiles(this)
    // Text that isn't a file, like a link, goes up as something to paste.
    val text = if (files.isEmpty()) intent.sharedText() ?: return else null
    if (text == null) bridge.send(files) else bridge.sendClip(text)
    sharedTo = if (text == null) Feature.Files else Feature.Clipboard
    sharedAt = System.nanoTime()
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
