package com.nascent.syncbridge

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.alerts.AlertsScreen
import com.nascent.syncbridge.clipboard.ClipboardScreen
import com.nascent.syncbridge.clipboard.SendWhatWasCopied
import com.nascent.syncbridge.files.FilesList
import com.nascent.syncbridge.home.HomeTab
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.remote.RemoteScreen
import com.nascent.syncbridge.settings.DisconnectQuestion
import com.nascent.syncbridge.settings.SettingsPage
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.ThemeChoice
import kotlinx.coroutines.delay

/** What the bar at the bottom leads to. [isFinished] ones work. The others only look right so far. */
enum class Tab(@param:StringRes val title: Int, val isFinished: Boolean, icon: Lazy<ImageVector>) {
  Home(R.string.home, true, lazy { Icons.House }),
  Files(R.string.files, true, lazy { Icons.Files }),
  Clipboard(R.string.clipboard, true, lazy { Icons.Clipboard }),
  Alerts(R.string.alerts, false, lazy { Icons.Alerts }),
  Remote(R.string.remote, false, lazy { Icons.Trackpad });

  val icon by icon

  companion object {
    val shown = entries.filter { it.isFinished || SHOW_UNFINISHED }
  }
}

/** Shorter interruptions than this aren't worth mentioning. */
private const val BLINK = 2000L

/** How long after sharing something the app still opens the right tab for it, in nanoseconds. */
private const val SHARE_IS_FRESH = 5_000_000_000L

/**
 * The app once there's a computer: one screen per tab, and a bar at the bottom that is always
 * there and always the same. Connecting, before that, is `Stage`.
 */
@Composable
fun Shell(
  bridge: Bridge,
  /** When something was last shared into the app from another one, or 0, and what shows it. */
  sharedAt: Long,
  sharedTo: Feature,
  theme: ThemeChoice,
  onTheme: (ThemeChoice) -> Unit,
  /** Closes the app, back to where the sharing started. */
  onLeave: () -> Unit,
  onDark: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current
  var tab by rememberSaveable { mutableStateOf(Tab.Home) }
  var inSettings by rememberSaveable { mutableStateOf(false) }
  var isLeaving by rememberSaveable { mutableStateOf(false) }
  var fromShare by rememberSaveable { mutableStateOf(false) }
  var seenShare by rememberSaveable { mutableLongStateOf(0) }

  val reach by produceState(bridge.reach, bridge.reach) {
    if (bridge.reach == Reach.Reconnecting) delay(BLINK)
    value = bridge.reach
  }

  // What's shared skips Home: it shows up where it belongs, on its way.
  LaunchedEffect(sharedAt) {
    if (sharedAt == seenShare) return@LaunchedEffect
    seenShare = sharedAt
    if (System.nanoTime() - sharedAt > SHARE_IS_FRESH) return@LaunchedEffect
    inSettings = false
    tab = if (sharedTo == Feature.Clipboard) Tab.Clipboard else Tab.Files
    fromShare = true
  }
  LaunchedEffect(bridge) {
    // You feel it when a file lands or fails, not when it had already done so.
    var before: Map<Long, Status>? = null
    snapshotFlow { bridge.transfers.associate { it.id to it.status } }.collect { now ->
      val was = before
      before = now
      if (was == null) return@collect
      val changed = now.filter { (id, status) -> was[id] != status }.values
      if (changed.any { it is Status.Stopped }) Touch.Failed.play(view)
      else if (changed.any { it is Status.Finished }) Touch.Landed.play(view)
    }
  }

  // Something the computer offers needs an answer, and Files is where that is.
  val offer = bridge.transfers.firstOrNull { it.status == Status.Offered }?.id
  LaunchedEffect(offer) {
    if (offer != null) {
      inSettings = false
      tab = Tab.Files
    }
  }
  SendWhatWasCopied(bridge)

  BackHandler(inSettings || isLeaving || tab != Tab.Home) {
    when {
      isLeaving -> isLeaving = false
      inSettings -> inSettings = false
      fromShare -> onLeave()
      else -> tab = Tab.Home
    }
  }
  // The clock and battery at the top turn white where the screen behind them is dark.
  val isDarkOnTop = !inSettings && (tab == Tab.Remote || tab == Tab.Home && reach != Reach.Away)
  LaunchedEffect(isDarkOnTop, look.isDark) { onDark(isDarkOnTop || look.isDark) }

  val isNight = tab == Tab.Remote && !inSettings
  Column(Modifier.fillMaxSize().background(if (isNight) Night else look.front)) {
    val open = { inSettings = true }
    AnimatedContent(
      if (inSettings) null else tab,
      Modifier.weight(1f),
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "tab",
    ) { now ->
      when (now) {
        null -> SettingsPage(bridge, reach, theme, onTheme) { inSettings = false }
        Tab.Home -> HomeTab(bridge, reach, open) { isLeaving = true }
        Tab.Files -> FilesList(bridge, reach, open)
        Tab.Clipboard -> ClipboardScreen(bridge, reach, open)
        Tab.Alerts -> AlertsScreen(bridge, reach, open)
        Tab.Remote -> RemoteScreen(bridge, reach, open)
      }
    }
    if (!inSettings) {
      Bar(tab, isNight) {
        fromShare = false
        tab = it
      }
    }
  }

  AnimatedContent(
    isLeaving,
    transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
    label = "leaving",
  ) { asks ->
    Box(Modifier.fillMaxSize()) {
      if (asks) {
        Box(Modifier.fillMaxSize().background(Night.copy(alpha = .45f)).clickable(null, null) { isLeaving = false })
        Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(slideInVertically { it / 3 }, slideOutVertically { it / 3 })) {
          DisconnectQuestion(bridge) { yes ->
            isLeaving = false
            if (yes) bridge.disconnect()
          }
        }
      }
    }
  }
}

/** The bar at the bottom. Nothing turns into it, and it never moves. */
@Composable
private fun Bar(current: Tab, isNight: Boolean, onPick: (Tab) -> Unit) {
  val look = LocalLook.current
  val ink = if (isNight) Color.White else look.text
  val picked = if (isNight) Color.White else look.accent
  Column(Modifier.fillMaxWidth().background(if (isNight) Night else look.front)) {
    Box(Modifier.fillMaxWidth().height(1.dp).background(ink.copy(alpha = .12f)))
    Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 8.dp).height(68.dp)) {
      for (tab in Tab.shown) {
        val isOn = tab == current
        Column(
          Modifier
            .weight(1f)
            .clickable(remember { MutableInteractionSource() }, null, role = Role.Tab) { onPick(tab) }
            .semantics { selected = isOn }
            .padding(top = 10.dp),
          Arrangement.spacedBy(4.dp),
          Alignment.CenterHorizontally,
        ) {
          Box(
            Modifier.size(60.dp, 32.dp).clip(CircleShape).background(if (isOn) picked.copy(alpha = if (isNight) .18f else .14f) else Color.Transparent),
            Alignment.Center,
          ) {
            Icon(tab.icon, null, Modifier.size(23.dp), if (isOn) picked else ink.copy(alpha = .72f))
          }
          Text(
            stringResource(tab.title),
            color = if (isOn) picked else ink.copy(alpha = .72f),
            fontWeight = if (isOn) FontWeight.Medium else FontWeight.Normal,
            maxLines = 1,
            style = MaterialTheme.typography.bodySmall,
          )
        }
      }
    }
  }
}
