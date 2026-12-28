package com.nascent.syncbridge

import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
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
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.core.content.edit
import androidx.core.graphics.drawable.toDrawable
import androidx.core.view.WindowCompat
import androidx.lifecycle.compose.LifecycleStartEffect
import com.nascent.syncbridge.alerts.AlertsQuestion
import com.nascent.syncbridge.alerts.answerAlerts
import com.nascent.syncbridge.connect.CannotStart
import com.nascent.syncbridge.connect.LinkQuestion
import com.nascent.syncbridge.connect.StillPaired
import com.nascent.syncbridge.first.FirstStart
import com.nascent.syncbridge.first.FirstStartPages
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.OfferSheet
import com.nascent.syncbridge.link.OpenQuestion
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.answerLink
import com.nascent.syncbridge.link.localHostOf
import com.nascent.syncbridge.ring.RingScreen
import com.nascent.syncbridge.first.seesPageAfterUpdate
import com.nascent.syncbridge.settings.AfterUpdate
import com.nascent.syncbridge.shots.ShotsFolder
import com.nascent.syncbridge.settings.openAppPage
import com.nascent.syncbridge.settings.rememberPermissions
import com.nascent.syncbridge.ui.CoversTheRest
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OnLayer
import com.nascent.syncbridge.ui.show
import com.nascent.syncbridge.ui.theme.COLOURS_SETTING
import com.nascent.syncbridge.ui.theme.Colours
import com.nascent.syncbridge.ui.theme.KIND_SETTING
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.THEME_SETTING
import com.nascent.syncbridge.ui.theme.Theme
import com.nascent.syncbridge.ui.theme.ThemeChoice
import com.nascent.syncbridge.ui.theme.colours
import com.nascent.syncbridge.ui.theme.theme
import kotlinx.coroutines.delay

private const val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
private const val HELD_CODE = "held_code"
private const val HELD_AT = "held_at"

/** A real code is about 100 letters. Something much longer isn't one, and isn't worth keeping. */
private const val LONGEST_CODE = 200

/** How long a question about a link has to be there before a yes counts. */
private const val TIME_TO_READ = 1_000L

/** Longer than any app can keep the opening of another one hidden. */
private const val LONGEST_OPENING = 7_000L

/** What the app is showing. */
internal enum class Part { Starting, CannotStart, First, Connecting, Updated, Home }

/**
 * Whether a link from outside has to wait: while it isn't known yet what the app shows, and
 * while that's the first start. Its question, or the word that it was refused, comes when the
 * first start is over, where connecting begins. So a yes can't cut the first start off.
 */
internal fun linkWaits(showing: Part?) = showing == null || showing == Part.Starting || showing == Part.First

/** How long the computer's code works, in milliseconds: `CODE_LASTS` in the engine. A link is that code. */
internal const val CODE_LASTS = 5 * 60_000L

/**
 * The link to ask about once its wait is over, [now]. One that [arrived] longer ago than a code
 * works is dropped without a word: its question would come up long after it was fired, where it
 * reads as the next step, and a yes to it couldn't connect anything any more. Both are on the
 * clock that counts since the phone started.
 */
internal fun stillAsked(link: String?, arrived: Long, now: Long) = link.takeIf { now - arrived in 0..CODE_LASTS }

class MainActivity : ComponentActivity() {
  private var access by mutableStateOf(Access.NotAsked)

  /** Chosen in Settings. It's remembered with the other settings. */
  private var theme by mutableStateOf(ThemeChoice.System)

  /** Classic or Material, and which of Material's colours. Both are remembered with the other settings too. */
  private var kind by mutableStateOf(Theme.Classic)
  private var colours by mutableStateOf(Colours.SoftViolet)

  private val askAccess = registerForActivityResult(RequestPermission()) { granted ->
    access = if (granted) Access.Allowed else Access.Refused
  }

  /**
   * A pairing link that opened the app, from the camera, a web page or another app. Anyone can
   * make one, so it's only held here: nothing is connected until someone says yes to it.
   */
  private var heldCode by mutableStateOf<String?>(null)

  /** When the held link arrived, on the clock that counts since the phone started. */
  private var heldAt = 0L

  /**
   * A link came that points outside the network, or isn't a code, and when. That's said like a held
   * one is asked about: not before the first start is over, and not at all if that was too long ago.
   */
  private var refusedAt by mutableStateOf<Long?>(null)

  /** What the app is showing, once that's decided. A link from outside goes by it. */
  private var showing by mutableStateOf<Part?>(null)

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

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    // Android hands a rebuilt screen the same intent again. Its link was held or answered before,
    // so only one that's still waiting for its answer comes back.
    if (savedInstanceState == null) {
      holdCodeFrom(intent)
    } else {
      heldCode = savedInstanceState.getString(HELD_CODE)
      heldAt = savedInstanceState.getLong(HELD_AT)
    }
    window.isNavigationBarContrastEnforced = false
    val settings = getSharedPreferences(SETTINGS, MODE_PRIVATE)
    theme = ThemeChoice.entries.getOrElse(settings.getInt(THEME_SETTING, 0)) { ThemeChoice.System }
    kind = settings.theme()
    colours = settings.colours()
    show {
      val isDark = when (theme) {
        ThemeChoice.System -> isSystemInDarkTheme()
        ThemeChoice.Light -> false
        ThemeChoice.Dark -> true
      }
      SyncbridgeTheme(isDark, kind, colours) {
        // What's behind everything, so that no moment without a screen is white in the dark.
        val back = LocalLook.current.front
        LaunchedEffect(back) { window.setBackgroundDrawable(back.toArgb().toDrawable()) }
        val first = remember { FirstStart(this) }
        TryOut((application as SyncBridgeApp).bridge, first) { bridge ->
          // Not before the first start is over: until then nobody is looking for a computer.
          val mayLook = access == Access.Allowed && bridge.isReady && !bridge.cannotStart && bridge.computer == null && first.isDone
          // Only while this screen can be seen: a phone that looks tells its name to whoever asks.
          LifecycleStartEffect(bridge, mayLook) {
            bridge.setLooking(mayLook)
            onStopOrDispose { bridge.setLooking(false) }
          }
          val permissions = rememberPermissions(bridge)
          // Someone who has a computer without having finished the first start made their choices
          // before there was one. They never get it. What this phone doesn't allow yet is on one
          // page for them, once.
          val hasComputer = bridge.isReady && bridge.computer != null
          val isMissing = permissions.afterUpdate.isNotEmpty() || ShotsFolder.of(this).tree == null
          val seesPage = hasComputer && seesPageAfterUpdate(first.isDone, first.owesPage, isMissing)
          LaunchedEffect(hasComputer) { if (hasComputer) first.metComputer(isMissing) }
          // A phone that never had a computer starts with the first start: everything it may have to
          // allow, and every switch. Then, until there's a computer, the app is all about connecting,
          // and after that it's the tabs: nothing is asked in between.
          // Nothing is shown before it's known which, or a paired phone would start with connecting.
          val part = when {
            !bridge.isReady -> Part.Starting
            bridge.cannotStart -> Part.CannotStart
            seesPage -> Part.Updated
            bridge.computer != null -> Part.Home
            !first.isDone -> Part.First
            else -> Part.Connecting
          }
          SideEffect { showing = part }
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
              Part.Updated -> {
                LaunchedEffect(isDark) { setDark(isDark) }
                BackHandler { first.pageRead() }
                // Kept, so that the name stays while it fades out after a disconnect.
                val name = remember { bridge.computer?.name.orEmpty() }
                Box {
                  AfterUpdate(permissions, name, first::pageRead)
                  FileQuestion(bridge)
                }
              }
              Part.First -> {
                LaunchedEffect(isDark) { setDark(isDark) }
                FirstStartPages(first, permissions)
              }
              Part.Home -> Shell(
                bridge,
                permissions,
                theme,
                onTheme = {
                  theme = it
                  settings.edit().putInt(THEME_SETTING, it.ordinal).apply()
                },
                kind,
                onKind = {
                  kind = it
                  settings.edit { putString(KIND_SETTING, it.name) }
                },
                colours,
                onColours = {
                  colours = it
                  settings.edit { putString(COLOURS_SETTING, it.name) }
                },
                onDark = setDark,
              )
              Part.Connecting -> Stage(
                bridge,
                access,
                onAskAccess = { askAccess.launch(LOCAL_NETWORK) },
                onOpenSettings = ::openAppPage,
                onDark = setDark,
              )
            }
          }
          // Each lies over the ones before it. `Shell` has one of its own on layer 1.
          OnLayer(2) { PairingProblem(bridge) }
          OnLayer(3) { AlertsAsked(bridge) }
          OnLayer(4) { LinkAskedFor(bridge) }
          OnLayer(5) { Ringing(bridge) }
        }
        OnLayer(6) { ConnectQuestion() }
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
    // A link that waits for the first start to end is kept for a screen that's only drawn anew.
    // If Android ends the app meanwhile, it's gone: nobody should be asked about it days later.
    outState.putString(HELD_CODE, heldCode.takeIf { !linkWaits(showing) || isChangingConfigurations })
    outState.putLong(HELD_AT, heldAt)
  }

  /**
   * Asks before a link is used, over whatever the app is showing. It says where the link points,
   * and which computer it would replace. Tapping beside it, or going back, means no.
   */
  @Composable
  private fun ConnectQuestion() {
    // The real one, also while the debug app pretends: the link came from outside.
    val bridge = (application as SyncBridgeApp).bridge
    // While the first start shows, the link is kept and nothing is asked. Only the newest one is kept.
    val waits = linkWaits(showing)
    // When the wait is over, only a link that could still connect is asked about, or spoken of.
    // That's decided once for a link, so a question that's showing doesn't go away by itself.
    val asked = remember(heldCode, waits) { if (waits) null else stillAsked(heldCode, heldAt, SystemClock.elapsedRealtime()) }
    // One that isn't asked about is let go of, or it would hold up every other question.
    LaunchedEffect(asked, waits) { if (!waits && asked == null) heldCode = null }
    LaunchedEffect(refusedAt, waits) {
      val at = refusedAt
      if (at != null && !waits) {
        refusedAt = null
        if (stillAsked("", at, SystemClock.elapsedRealtime()) != null) bridge.refuseCode()
      }
    }
    BackHandler(asked != null) { heldCode = null }
    // Whoever made the link may also try to get a tap onto "Connect" that was meant for something
    // else: with a second link just before it, or by covering or hiding this screen. So a yes only
    // counts once this very question has been in plain sight for a moment.
    if (asked != null) InPlainSight()
    val isInFront = LocalWindowInfo.current.isWindowFocused
    LaunchedEffect(asked, isOpening, isInFront) {
      readyFor = null
      if (asked == null || !isInFront) return@LaunchedEffect
      // Android may not say when the opening is over. Then this waits as long as one can take.
      delay(if (isOpening) LONGEST_OPENING else TIME_TO_READ)
      readyFor = asked
    }
    AnimatedContent(
      asked,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "link",
    ) { code ->
      Box(Modifier.fillMaxSize()) {
        val host = code?.let(::localHostOf)
        if (code != null && host != null) {
          CoversTheRest()
          Box(Modifier.fillMaxSize().background(LocalLook.current.shade).clickable(null, null) { heldCode = null })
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

  /**
   * The computer would like this phone's alerts. Asked over whatever the app is showing, one
   * question at a time. Like for a link, a yes only counts once it has been in plain sight for a moment.
   */
  @Composable
  private fun AlertsAsked(bridge: Bridge) {
    val isAsked = bridge.alertsAsked && bridge.computer != null && bridge.problem == null && heldCode == null
    // Beside it, or back, means no, like for a link.
    BackHandler(isAsked) { answerAlerts(bridge, yes = false) }
    var isInSight by remember { mutableStateOf(false) }
    val isInFront = LocalWindowInfo.current.isWindowFocused
    LaunchedEffect(isAsked, isOpening, isInFront) {
      isInSight = false
      if (!isAsked || !isInFront) return@LaunchedEffect
      delay(if (isOpening) LONGEST_OPENING else TIME_TO_READ)
      isInSight = true
    }
    AnimatedContent(
      isAsked,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "alerts",
    ) { asks ->
      Box(Modifier.fillMaxSize()) {
        if (asks) {
          CoversTheRest()
          Box(Modifier.fillMaxSize().background(LocalLook.current.shade).clickable(null, null) { answerAlerts(bridge, yes = false) })
          Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
            // Dragging it away is a no, like beside it and back.
            AlertsQuestion(bridge, colour = LocalLook.current.raised, onDismiss = { answerAlerts(bridge, yes = false) }) { yes ->
              if (!yes || isInSight) answerAlerts(bridge, yes)
            }
          }
        }
      }
    }
  }

  /** The computer would like a web address opened here. Asked like the one about alerts, after a problem or that one was dealt with. */
  @Composable
  private fun LinkAskedFor(bridge: Bridge) {
    val asked = bridge.linkAsked.takeIf { bridge.computer != null && bridge.problem == null && heldCode == null && !bridge.alertsAsked }
    BackHandler(asked != null) { asked?.let { answerLink(bridge, it, yes = false) } }
    AnimatedContent(
      asked,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "address",
    ) { link ->
      Box(Modifier.fillMaxSize()) {
        if (link != null) {
          CoversTheRest()
          Box(Modifier.fillMaxSize().background(LocalLook.current.shade).clickable(null, null) { answerLink(bridge, link, yes = false) })
          Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
            OpenQuestion(bridge, link, colour = LocalLook.current.raised, onDismiss = { answerLink(bridge, link, yes = false) }) { yes ->
              answerLink(bridge, link, yes)
            }
          }
        }
      }
    }
  }

  /** The computer rings this phone. That's over everything else, for as long as it rings. */
  @Composable
  private fun Ringing(bridge: Bridge) {
    AnimatedContent(
      bridge.isRinging,
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "ringing",
    ) { rings -> if (rings) RingScreen(bridge) else Box(Modifier.fillMaxSize()) }
  }

  /** While the page after an update is open there's no Files to answer in, so a file's question comes up here. */
  @Composable
  private fun FileQuestion(bridge: Bridge) {
    if (bridge.transfers.none { it.status == Status.Offered }) return
    // It stays until it's answered, so there's no way to put it away.
    Box(Modifier.fillMaxSize().background(LocalLook.current.shade)) { OfferSheet(bridge, canPutAway = false) {} }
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
          CoversTheRest()
          // Kept, so that the words stay while it fades out.
          val name = remember { bridge.problemWith }
          val paired = remember { bridge.computer?.name.orEmpty() }
          Box(Modifier.fillMaxSize().background(LocalLook.current.shade).clickable(null, null) { bridge.forgetProblem() })
          Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
            StillPaired(problem, name, paired, bridge.reach, bridge::forgetProblem)
          }
        }
      }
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
    val now = SystemClock.elapsedRealtime()
    if (code.length > LONGEST_CODE || localHostOf(code) == null) {
      refusedAt = now
    } else {
      heldCode = code
      heldAt = now
    }
  }

  /** It may have been changed in Android's settings meanwhile. */
  override fun onResume() {
    super.onResume()
    val isAllowed = Build.VERSION.SDK_INT < 37 || checkSelfPermission(LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
    if (isAllowed) access = Access.Allowed else if (access == Access.Allowed) access = Access.NotAsked
    // Reading notifications is allowed or taken back on a page of Android's settings, and the
    // listener can have been set aside while the access stayed given.
    (application as SyncBridgeApp).bridge.lookAtAlertAccess()
  }
}
