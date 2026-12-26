package com.nascent.syncbridge

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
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
import androidx.compose.foundation.layout.heightIn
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.alerts.AlertsScreen
import com.nascent.syncbridge.alerts.PhoneApps
import com.nascent.syncbridge.clipboard.ClipboardScreen
import com.nascent.syncbridge.clipboard.SendWhatWasCopied
import com.nascent.syncbridge.files.FilesList
import com.nascent.syncbridge.files.readable
import com.nascent.syncbridge.home.HomeTab
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.remote.RemoteScreen
import com.nascent.syncbridge.settings.KeepRunningPage
import com.nascent.syncbridge.settings.SettingsPage
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.SheetQuestion
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Night
import com.nascent.syncbridge.ui.theme.ThemeChoice
import kotlinx.coroutines.delay

/** What the bar at the bottom leads to. [isFinished] ones work. The others only look right so far. */
enum class Tab(@param:StringRes val title: Int, val isFinished: Boolean, icon: Lazy<ImageVector>) {
  Home(R.string.home, true, lazy { Icons.House }),
  Files(R.string.files, true, lazy { Icons.Files }),
  Clipboard(R.string.clipboard, true, lazy { Icons.Clipboard }),
  Alerts(R.string.alerts, true, lazy { Icons.Alerts }),
  Remote(R.string.remote, false, lazy { Icons.Trackpad });

  val icon by icon

  companion object {
    val shown = entries.filter { it.isFinished || SHOW_UNFINISHED }
  }
}

/** Shorter interruptions than this aren't worth mentioning. */
private const val BLINK = 2000L

/**
 * The app once there's a computer: one screen per tab, and a bar at the bottom that is always
 * there and always the same. Connecting, before that, is `Stage`.
 */
@Composable
fun Shell(
  bridge: Bridge,
  theme: ThemeChoice,
  onTheme: (ThemeChoice) -> Unit,
  /** Opens Android's own page about this app. */
  onOpenAppSettings: () -> Unit,
  onDark: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current
  var tab by rememberSaveable { mutableStateOf(Tab.Home) }
  var inSettings by rememberSaveable { mutableStateOf(false) }
  var isLeaving by rememberSaveable { mutableStateOf(false) }
  var inKeepRunning by rememberSaveable { mutableStateOf(false) }

  val reach by produceState(bridge.reach, bridge.reach) {
    // After "Try again" it wasn't here before, and what the tap did has to show at once.
    if (bridge.reach == Reach.Reconnecting && value == Reach.Here) delay(BLINK)
    value = bridge.reach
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
  val offer = bridge.transfers.firstOrNull { it.status == Status.Offered }
  LaunchedEffect(offer?.id) {
    if (offer != null) {
      inSettings = false
      tab = Tab.Files
    }
  }
  SendWhatWasCopied(bridge)
  // So that the list on the Alerts tab is there at once when someone goes there.
  val context = LocalContext.current
  LaunchedEffect(Unit) { PhoneApps.look(context) }

  BackHandler(inSettings || isLeaving || tab != Tab.Home) {
    when {
      isLeaving -> isLeaving = false
      inKeepRunning -> inKeepRunning = false
      inSettings -> inSettings = false
      else -> tab = Tab.Home
    }
  }
  // The clock and battery at the top turn white where the screen behind them is dark.
  // Leaving Settings also leaves the page inside it.
  LaunchedEffect(inSettings) { if (!inSettings) inKeepRunning = false }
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
        null -> if (inKeepRunning) {
          KeepRunningPage(bridge, onOpenAppSettings) { inKeepRunning = false }
        } else {
          SettingsPage(bridge, reach, theme, onTheme, onKeepRunning = { inKeepRunning = true }) { inSettings = false }
        }
        Tab.Home -> HomeTab(bridge, reach, open) { isLeaving = true }
        Tab.Files -> FilesList(bridge, reach, open)
        Tab.Clipboard -> ClipboardScreen(bridge, reach, open)
        Tab.Alerts -> AlertsScreen(bridge, reach, open)
        Tab.Remote -> RemoteScreen(bridge, reach, open)
      }
    }
    if (!inSettings) {
      Bar(tab, isNight) { tab = it }
    }
  }
  // On top of the rest: what's covered isn't read aloud.
  Aloud(bridge, reach, offer)

  AnimatedContent(
    isLeaving,
    transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
    label = "leaving",
  ) { asks ->
    Box(Modifier.fillMaxSize()) {
      if (asks) {
        Box(Modifier.fillMaxSize().background(Night.copy(alpha = .45f)).clickable(null, null) { isLeaving = false })
        Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
          DisconnectQuestion(bridge) { yes ->
            isLeaving = false
            if (yes) bridge.disconnect()
          }
        }
      }
    }
  }
}

/**
 * Says to a screen reader when the computer comes or goes, and when it offers something. It has
 * nothing to see, and it's in one place that never goes away: what's said is what changes in it.
 */
@Composable
private fun Aloud(bridge: Bridge, reach: Reach, offer: Transfer?) {
  val name = bridge.computer?.name.orEmpty()
  val words = when {
    offer != null -> stringResource(R.string.aloud_offer, name, readable(offer.name))
    reach == Reach.Away -> stringResource(R.string.is_away, name)
    else -> stringResource(R.string.aloud_reach, name, reach.inWords())
  }
  Box(
    Modifier.size(1.dp).semantics {
      liveRegion = LiveRegionMode.Polite
      contentDescription = words
    },
  )
}

@Composable
private fun DisconnectQuestion(bridge: Bridge, onAnswer: (Boolean) -> Unit) {
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  SheetQuestion(
    stringResource(R.string.disconnect_question, name),
    stringResource(R.string.stay),
    stringResource(R.string.disconnect),
    onAnswer,
  ) {
    Detail(stringResource(R.string.disconnect_detail, name), Modifier.padding(top = 12.dp))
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
    val words = wordsThatFit()
    Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 8.dp).heightIn(min = 68.dp)) {
      for (tab in Tab.shown) {
        val isOn = tab == current
        Column(
          Modifier
            .weight(1f)
            .clickable(remember { MutableInteractionSource() }, null, role = Role.Tab) { onPick(tab) }
            .semantics { selected = isOn }
            .padding(top = 10.dp, bottom = 8.dp),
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
            softWrap = false,
            style = words,
          )
        }
      }
    }
  }
}

/**
 * The style of the words in the bar. The bar grows with large text, but there's
 * only so much room beside each other: from there on all of them get smaller together, instead of
 * one being cut off.
 */
@Composable
private fun wordsThatFit(): TextStyle {
  val style = MaterialTheme.typography.bodySmall
  val measurer = rememberTextMeasurer()
  val titles = Tab.shown.map { stringResource(it.title) }
  val density = LocalDensity.current
  val widest = remember(titles, density, style) {
    titles.maxOf { measurer.measure(it, style.copy(fontWeight = FontWeight.Medium), softWrap = false).size.width }
  }
  val room = with(density) { (LocalWindowInfo.current.containerSize.width - 16.dp.toPx()) / titles.size - 4.dp.toPx() }
  val share = (room / widest).coerceIn(.4f, 1f)
  return style.copy(fontSize = style.fontSize * share, lineHeight = style.lineHeight * share)
}
