package com.nascent.syncbridge

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.KeyEvent
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.core.graphics.drawable.toDrawable
import androidx.core.view.WindowCompat
import androidx.lifecycle.compose.LifecycleStartEffect
import com.nascent.syncbridge.connect.CannotStart
import com.nascent.syncbridge.connect.LinkQuestion
import com.nascent.syncbridge.connect.StillPaired
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.localHostOf
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.show
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.THEME_SETTING
import com.nascent.syncbridge.ui.theme.ThemeChoice
import kotlinx.coroutines.delay

private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
private const val ASKED_TO_NOTIFY = "asked_to_notify"
private const val HELD_CODE = "held_code"

/** A real code is about 100 letters. Something much longer isn't one, and isn't worth keeping. */
private const val LONGEST_CODE = 200

/** How long a question about a link has to be there before a yes counts. */
private const val TIME_TO_READ = 1_000L

/** Longer than any app can keep the opening of another one hidden. */
private const val LONGEST_OPENING = 7_000L

/** What the app is showing. */
private enum class Part { Starting, CannotStart, Connecting, Home }

class MainActivity : ComponentActivity() {
  private var access by mutableStateOf(Access.NotAsked)

  /** Chosen in Settings. It's remembered with the other settings. */
  private var theme by mutableStateOf(ThemeChoice.System)

  private val askAccess = registerForActivityResult(RequestPermission()) { granted ->
    access = if (granted) Access.Allowed else Access.Refused
  }

  /**
   * A pairing link that opened the app, from the camera, a web page or another app. Anyone can
   * make one, so it's only held here: nothing is connected until someone says yes to it.
   */
  private var heldCode by mutableStateOf<String?>(null)

  /** The held link that a yes counts for by now. */
  private var readyFor by mutableStateOf<String?>(null)

  /**
   * This screen is still on its way in. The app that opened it chooses how that looks, and can make
   * it nearly invisible, so that a tap meant for that app lands here.
   */
  private var isOpening by mutableStateOf(true)

  /**
   * What the volume keys do instead of changing the volume. Only the remote's slides set it, and
   * only while they're in front.
   */
  var onVolume: ((isUp: Boolean) -> Unit)? = null

  /** Without it, files still arrive. They just wait in the app instead of asking. */
  private val askToNotify = registerForActivityResult(RequestPermission()) {}

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    // Android hands a rebuilt screen the same intent again. Its link was held or answered before,
    // so only one that's still waiting for its answer comes back.
    if (savedInstanceState == null) holdCodeFrom(intent) else heldCode = savedInstanceState.getString(HELD_CODE)
    window.isNavigationBarContrastEnforced = false
    val settings = getSharedPreferences(SETTINGS, MODE_PRIVATE)
    theme = ThemeChoice.entries.getOrElse(settings.getInt(THEME_SETTING, 0)) { ThemeChoice.System }
    show {
      val isDark = when (theme) {
        ThemeChoice.System -> isSystemInDarkTheme()
        ThemeChoice.Light -> false
        ThemeChoice.Dark -> true
      }
      SyncbridgeTheme(isDark) {
        // What's behind everything, so that no moment without a screen is white in the dark.
        val back = LocalLook.current.front
        LaunchedEffect(back) { window.setBackgroundDrawable(back.toArgb().toDrawable()) }
        TryOut((application as SyncBridgeApp).bridge) { bridge ->
          val mayLook = access == Access.Allowed && bridge.isReady && !bridge.cannotStart && bridge.computer == null
          // Only while this screen can be seen: a phone that looks tells its name to whoever asks.
          LifecycleStartEffect(bridge, mayLook) {
            bridge.setLooking(mayLook)
            onStopOrDispose { bridge.setLooking(false) }
          }
          // Staying connected by itself comes with a notification, and with one for each file.
          LaunchedEffect(bridge.connectsByItself == true) { if (bridge.connectsByItself == true) askToNotifyOnce() }
          // Until there's a computer, and the question about connecting by itself is answered,
          // the app is all about connecting. After that it's the tabs.
          // Nothing is shown before it's known which, or a paired phone would start with connecting.
          val part = when {
            !bridge.isReady -> Part.Starting
            bridge.cannotStart -> Part.CannotStart
            bridge.computer != null && bridge.connectsByItself != null -> Part.Home
            else -> Part.Connecting
          }
          val setDark = { isDark: Boolean ->
            WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = !isDark
          }
          AnimatedContent(
            part,
            transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
            label = "app",
          ) { now ->
            when (now) {
              Part.Starting -> Box(Modifier.fillMaxSize())
              Part.CannotStart -> {
                LaunchedEffect(isDark) { setDark(isDark) }
                CannotStart(bridge::startAgain)
              }
              Part.Home -> Shell(
                bridge,
                theme,
                onTheme = {
                  theme = it
                  settings.edit().putInt(THEME_SETTING, it.ordinal).apply()
                },
                onOpenAppSettings = ::openSettings,
                onDark = setDark,
              )
              Part.Connecting -> Stage(
                bridge,
                access,
                onAskAccess = { askAccess.launch(LOCAL_NETWORK) },
                onOpenSettings = ::openSettings,
                onDark = setDark,
              )
            }
          }
          PairingProblem(bridge)
        }
        ConnectQuestion()
      }
    }
  }

  override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
    val act = onVolume.takeIf { isVolume(keyCode) } ?: return super.onKeyDown(keyCode, event)
    // Held down, it still counts once.
    if (event.repeatCount == 0) act(keyCode == KeyEvent.KEYCODE_VOLUME_UP)
    return true
  }

  /** Or the phone would make its volume sound as the key comes up. */
  override fun onKeyUp(keyCode: Int, event: KeyEvent) = onVolume != null && isVolume(keyCode) || super.onKeyUp(keyCode, event)

  private fun isVolume(keyCode: Int) = keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN

  override fun onStart() {
    super.onStart()
    isOpening = true
  }

  override fun onEnterAnimationComplete() {
    super.onEnterAnimationComplete()
    isOpening = false
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    holdCodeFrom(intent)
  }

  override fun onSaveInstanceState(outState: Bundle) {
    super.onSaveInstanceState(outState)
    outState.putString(HELD_CODE, heldCode)
  }

  /**
   * Asks before a link is used, over whatever the app is showing. It says where the link points,
   * and which computer it would replace. Tapping beside it, or going back, means no.
   */
  @Composable
  private fun ConnectQuestion() {
    // The real one, also while the debug app pretends: the link came from outside.
    val bridge = (application as SyncBridgeApp).bridge
    BackHandler(heldCode != null) { heldCode = null }
    // Whoever made the link may also try to get a tap onto "Connect" that was meant for something
    // else: with a second link just before it, or by covering or hiding this screen. So a yes only
    // counts once this very question has been in plain sight for a moment.
    val isInFront = LocalWindowInfo.current.isWindowFocused
    LaunchedEffect(heldCode, isOpening, isInFront) {
      readyFor = null
      window.setHideOverlayWindows(heldCode != null)
      if (heldCode == null || !isInFront) return@LaunchedEffect
      // Android may not say when the opening is over. Then this waits as long as one can take.
      delay(if (isOpening) LONGEST_OPENING else TIME_TO_READ)
      readyFor = heldCode
    }
    AnimatedContent(
      heldCode,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "link",
    ) { code ->
      Box(Modifier.fillMaxSize()) {
        val host = code?.let(::localHostOf)
        if (code != null && host != null) {
          Box(Modifier.fillMaxSize().background(Night.copy(alpha = .45f)).clickable(null, null) { heldCode = null })
          Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
            LinkQuestion(host, bridge.computer?.name) { yes ->
              // Answered once. A slow second tap finds nothing left to answer.
              if (heldCode != code || yes && readyFor != code) return@LinkQuestion
              heldCode = null
              if (yes) bridge.useCode(code)
            }
          }
        }
      }
    }
  }

  /** Says that another computer couldn't be connected, over whatever the app is showing. Without a computer, `Stage` says so. */
  @Composable
  private fun PairingProblem(bridge: Bridge) {
    val shown = bridge.problem.takeIf { bridge.computer != null }
    BackHandler(shown != null) { bridge.forgetProblem() }
    AnimatedContent(
      shown,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "problem",
    ) { problem ->
      Box(Modifier.fillMaxSize()) {
        if (problem != null) {
          // Kept, so that the words stay while it fades out.
          val name = remember { bridge.problemWith }
          val paired = remember { bridge.computer?.name.orEmpty() }
          Box(Modifier.fillMaxSize().background(Night.copy(alpha = .45f)).clickable(null, null) { bridge.forgetProblem() })
          Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
            StillPaired(problem, name, paired, bridge.reach, bridge::forgetProblem)
          }
        }
      }
    }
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

  /**
   * The computer's QR code is a link that opens this app, also from the phone's own camera. So
   * can any web page and any other app, which is why the link is held and asked about, not used.
   */
  private fun holdCodeFrom(intent: Intent) {
    val code = intent.data?.takeIf { it.scheme == "syncbridge" }?.toString() ?: return
    // Opened again from the list of recent apps. That link is an old one.
    if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return
    // One that points outside the local network, or isn't a code, gets no question at all.
    if (code.length > LONGEST_CODE || localHostOf(code) == null) (application as SyncBridgeApp).bridge.refuseCode() else heldCode = code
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
