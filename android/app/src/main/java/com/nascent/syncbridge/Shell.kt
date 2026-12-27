package com.nascent.syncbridge

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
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
import com.nascent.syncbridge.alerts.AppsScreen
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
import com.nascent.syncbridge.settings.Permissions
import com.nascent.syncbridge.settings.PermissionsPage
import com.nascent.syncbridge.settings.SettingsPage
import com.nascent.syncbridge.ui.CoversTheRest
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.OnLayer
import com.nascent.syncbridge.ui.SheetQuestion
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.theme.AlwaysDark
import com.nascent.syncbridge.ui.theme.Colours
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.Theme
import com.nascent.syncbridge.ui.theme.ThemeChoice
import com.nascent.syncbridge.ui.theme.isMaterial
import com.nascent.syncbridge.ui.theme.nightLook
import kotlinx.coroutines.delay

/** What the bar at the bottom leads to. All of them work: a tab isn't added before it does. */
enum class Tab(@param:StringRes val title: Int, icon: Lazy<ImageVector>) {
  Home(R.string.home, lazy { Icons.House }),
  Files(R.string.files, lazy { Icons.Files }),
  Clipboard(R.string.clipboard, lazy { Icons.Clipboard }),
  Alerts(R.string.alerts, lazy { Icons.Alerts }),
  Remote(R.string.remote, lazy { Icons.Trackpad });

  val icon by icon
}

/** Shorter interruptions than this aren't worth mentioning. */
private const val BLINK = 2000L

/** How long a question has to be there before an answer counts. */
private const val TIME_TO_SEE = 600L

/**
 * The app once there's a computer: one screen per tab, and a bar at the bottom that is always
 * there and always the same. Connecting, before that, is `Stage`.
 */
@Composable
fun Shell(
  bridge: Bridge,
  permissions: Permissions,
  theme: ThemeChoice,
  onTheme: (ThemeChoice) -> Unit,
  /** Classic or Material, and which of Material's colours. Chosen in Settings. */
  kind: Theme,
  onKind: (Theme) -> Unit,
  colours: Colours,
  onColours: (Colours) -> Unit,
  onDark: (Boolean) -> Unit,
) {
  val look = LocalLook.current
  val view = LocalView.current
  var tab by rememberSaveable { mutableStateOf(Tab.Home) }
  var inSettings by rememberSaveable { mutableStateOf(false) }
  var isLeaving by rememberSaveable { mutableStateOf(false) }
  // Where Settings opens, when something led to one line in it.
  var atTaking by rememberSaveable { mutableStateOf(false) }
  var inPermissions by rememberSaveable { mutableStateOf(false) }
  // The apps whose alerts may ring, which is a page of its own inside of Alerts.
  var inApps by rememberSaveable { mutableStateOf(false) }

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
      inPermissions -> inPermissions = false
      inSettings -> inSettings = false
      inApps -> inApps = false
      else -> tab = Tab.Home
    }
  }
  // The clock and battery at the top turn white where the screen behind them is dark.
  // Leaving Settings also leaves the page inside it.
  LaunchedEffect(inSettings) {
    if (!inSettings) {
      inPermissions = false
      atTaking = false
    }
  }
  // The page with the apps goes when its tab does, and when there's nothing left to choose.
  val hasApps = tab == Tab.Alerts && bridge.showsAlerts
  LaunchedEffect(hasApps) { if (!hasApps) inApps = false }
  // Home's header has the live colour, which is a dark one in the classic theme, and in Material while the look is light.
  val isHomeDarkOnTop = reach != Reach.Away && (!isMaterial || !look.isDark)
  val isDarkOnTop = !inSettings && (tab == Tab.Remote || tab == Tab.Home && isHomeDarkOnTop)
  LaunchedEffect(isDarkOnTop, look.isDark) { onDark(isDarkOnTop || look.isDark) }

  val isNight = tab == Tab.Remote && !inSettings
  Column(Modifier.fillMaxSize().background(if (isNight) nightLook.front else look.front)) {
    val open = { inSettings = true }
    val isInApps = inApps && hasApps
    AnimatedContent(
      // No tab is Settings. The second one says whether it's the page inside of Alerts.
      (if (inSettings) null else tab) to (isInApps && !inSettings),
      Modifier.weight(1f),
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) },
      label = "tab",
    ) { (now, isApps) ->
      when (now) {
        null -> if (inPermissions) {
          PermissionsPage(permissions, bridge.computer?.name.orEmpty()) { inPermissions = false }
        } else {
          SettingsPage(bridge, reach, permissions, theme, onTheme, kind, onKind, colours, onColours, atTaking, onPermissions = { inPermissions = true }) { inSettings = false }
        }
        Tab.Home -> HomeTab(
          bridge,
          reach,
          permissions,
          onMissing = {
            inPermissions = true
            inSettings = true
          },
          open,
        ) { isLeaving = true }
        Tab.Files -> FilesList(
          bridge,
          reach,
          onTaking = {
            atTaking = true
            inSettings = true
          },
          // It takes two things, and both have their line there.
          onAskOver = {
            inPermissions = true
            inSettings = true
          },
          open,
        )
        Tab.Clipboard -> ClipboardScreen(bridge, reach, open)
        // The choices on both are the computer's, and another one has its own.
        Tab.Alerts -> key(bridge.computer?.id) {
          if (isApps) AppsScreen { inApps = false } else AlertsScreen(bridge, reach, open) { inApps = true }
        }
        // It's still there for a moment while it fades out, but it's not in use any more.
        Tab.Remote -> AlwaysDark { RemoteScreen(bridge, reach, isInUse = tab == Tab.Remote && !inSettings, open) }
      }
    }
    if (!inSettings && !isInApps) {
      if (isNight) AlwaysDark { Bar(tab) { tab = it } } else Bar(tab) { tab = it }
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
        Box(Modifier.fillMaxSize().background(look.shade).clickable(null, null) { isLeaving = false })
        OnLayer(1) { CoversTheRest() }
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
  // An answer that comes sooner was a tap meant for something else.
  val askedAt = remember { SystemClock.uptimeMillis() }
  SheetQuestion(
    stringResource(R.string.disconnect_question, name),
    stringResource(R.string.stay),
    stringResource(R.string.disconnect),
    { yes -> if (SystemClock.uptimeMillis() - askedAt >= TIME_TO_SEE) onAnswer(yes) },
  ) {
    Detail(stringResource(R.string.disconnect_detail, name), Modifier.padding(top = 12.dp))
  }
}

/** The bar at the bottom. Nothing turns into it, and it never moves. */
@Composable
private fun Bar(current: Tab, onPick: (Tab) -> Unit) {
  val look = LocalLook.current
  if (isMaterial) return MaterialBar(current, onPick)
  Box(Modifier.fillMaxWidth().background(look.front)) {
    val words = wordsThatFit()
    Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 8.dp).heightIn(min = 64.dp)) {
      for (tab in Tab.entries) {
        val isOn = tab == current
        Column(
          Modifier
            .weight(1f)
            .clickable(remember { MutableInteractionSource() }, null, role = Role.Tab) { onPick(tab) }
            .semantics { selected = isOn }
            .padding(vertical = 6.dp),
          Arrangement.spacedBy(4.dp),
          Alignment.CenterHorizontally,
        ) {
          Box(
            Modifier.size(56.dp, 32.dp).background(if (isOn) look.accent.copy(alpha = .14f) else Color.Transparent, CircleShape),
            Alignment.Center,
          ) {
            Icon(tab.icon, null, Modifier.size(24.dp), if (isOn) look.accent else look.text.copy(alpha = .72f))
          }
          Text(
            stringResource(tab.title),
            color = if (isOn) look.accent else look.text.copy(alpha = .72f),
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
 * The bar in the Material theme: Material's navigation bar. Each place is its icon with its word
 * under it. Behind the chosen icon is a pill, and the chosen word is bold, so which one is chosen
 * never rests on colour alone. The pill grows from its middle while it fades in.
 */
@Composable
private fun MaterialBar(current: Tab, onPick: (Tab) -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val words = wordsThatFit(FontWeight.Bold)
  Row(Modifier.fillMaxWidth().background(scheme.surfaceContainer).navigationBarsPadding().padding(horizontal = 4.dp).heightIn(min = 80.dp)) {
    for (tab in Tab.entries) {
      val isOn = tab == current
      val source = remember { MutableInteractionSource() }
      val shown by animateFloatAsState(if (isOn) 1f else 0f, Motion.fade, label = "pill")
      val grown by animateFloatAsState(if (isOn) 1f else 0f, Motion.swell, label = "grown")
      Column(
        Modifier
          .weight(1f)
          .clickable(source, null, role = Role.Tab) { onPick(tab) }
          .semantics { selected = isOn }
          .padding(top = 12.dp, bottom = 16.dp),
        Arrangement.spacedBy(4.dp),
        Alignment.CenterHorizontally,
      ) {
        Box(
          Modifier
            .size(64.dp, 32.dp)
            .clip(CircleShape)
            .drawBehind {
              val wide = size.width * mix(.4f, 1f, grown)
              drawRoundRect(scheme.secondaryContainer, Offset((size.width - wide) / 2, 0f), Size(wide, size.height), CornerRadius(size.height / 2), alpha = shown)
            }
            .indication(source, ripple()),
          Alignment.Center,
        ) {
          Icon(tab.icon, null, Modifier.size(24.dp), if (isOn) scheme.onSecondaryContainer else scheme.onSurfaceVariant)
        }
        Text(
          stringResource(tab.title),
          color = if (isOn) scheme.onSurface else scheme.onSurfaceVariant,
          fontWeight = if (isOn) FontWeight.Bold else FontWeight.Medium,
          maxLines = 1,
          softWrap = false,
          style = words,
        )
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
private fun wordsThatFit(heaviest: FontWeight = FontWeight.Medium): TextStyle {
  val style = MaterialTheme.typography.labelSmall
  val measurer = rememberTextMeasurer()
  val titles = Tab.entries.map { stringResource(it.title) }
  val density = LocalDensity.current
  val widest = remember(titles, density, style) {
    titles.maxOf { measurer.measure(it, style.copy(fontWeight = heaviest), softWrap = false).size.width }
  }
  val room = with(density) { (LocalWindowInfo.current.containerSize.width - 16.dp.toPx()) / titles.size - 4.dp.toPx() }
  val share = (room / widest).coerceIn(.4f, 1f)
  return style.copy(fontSize = style.fontSize * share, lineHeight = style.lineHeight * share)
}
