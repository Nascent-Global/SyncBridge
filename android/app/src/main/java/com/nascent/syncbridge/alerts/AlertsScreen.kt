package com.nascent.syncbridge.alerts

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.text.format.DateFormat
import android.text.format.DateUtils
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.AlertChoices
import com.nascent.syncbridge.link.AlertListener
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.LastAlert
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Handset
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.SwitchLine
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook

/** How things stand on the Alerts tab. */
internal enum class Alerts {
  /** It teaches: what alerts do, and the switch. */
  Off,

  /** Switched on here, but the phone doesn't let SyncBridge read notifications. The same, with the way to allow it. */
  NotAllowed,

  /** The proof that it works, and what can be chosen. Only now: a switch that can't be used is noise. */
  On,
}

internal fun alerts(shows: Boolean, needAccess: Boolean) = if (shows) Alerts.On else if (needAccess) Alerts.NotAllowed else Alerts.Off

/** How many of the apps on this phone are off. One that was switched off and then taken off the phone doesn't count. */
internal fun howManyOff(quiet: Set<String>, installed: Collection<String>?) = if (installed == null) quiet.size else installed.count { it in quiet }

/**
 * Which of this phone's alerts go to the computer. Off, it shows what they do. On, it proves that
 * they arrive, and leads to the apps, which have a page of their own.
 */
@Composable
fun AlertsScreen(bridge: Bridge, reach: Reach, onSettings: () -> Unit, onApps: () -> Unit) {
  val context = LocalContext.current
  val view = LocalView.current
  val choices = remember { AlertChoices(context) }
  var onlyLocked by remember { mutableStateOf(choices.onlyLocked) }
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  val state = alerts(bridge.showsAlerts, bridge.alertsNeedAccess)

  // Back from Android's page with a yes, the switch turns on by itself. That's felt too.
  var before by remember { mutableStateOf(state) }
  LaunchedEffect(state) {
    if (before == Alerts.NotAllowed && state == Alerts.On) Touch.Connected.play(view)
    before = state
  }

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).padding(bottom = 16.dp)) {
      Text(
        stringResource(R.string.alerts_question, name),
        Modifier.padding(top = 12.dp, bottom = 8.dp).semantics { heading() },
        style = MaterialTheme.typography.headlineSmall,
      )
      if (state != Alerts.On) {
        Crossing()
        Text(
          stringResource(R.string.alerts_teach, name),
          Modifier.fillMaxWidth().padding(start = 8.dp, end = 8.dp, bottom = 16.dp),
          color = LocalLook.current.quiet,
          style = MaterialTheme.typography.bodyLarge,
          textAlign = TextAlign.Center,
        )
      }
      SwitchLine(
        stringResource(R.string.alerts_show, name),
        if (state == Alerts.On) proof(bridge.lastAlert) else null,
        state == Alerts.On,
        hasLine = state != Alerts.NotAllowed,
      ) { on ->
        bridge.showAlerts(on)
        // The phone has to allow it too, on a page of its own settings.
        if (on && !bridge.showsAlerts) context.openAlertAccess()
      }
      when (state) {
        Alerts.Off -> Unit
        Alerts.NotAllowed -> FlowRow(
          Modifier.fillMaxWidth().padding(top = 4.dp, bottom = 12.dp),
          Arrangement.SpaceBetween,
          Arrangement.spacedBy(8.dp),
          Alignment.CenterVertically,
        ) {
          Text(stringResource(R.string.alerts_not_allowed), Modifier.padding(end = 12.dp), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodySmall)
          PillButton(stringResource(R.string.keep_allow), height = 48.dp) { context.openAlertAccess() }
        }
        Alerts.On -> {
          SwitchLine(stringResource(R.string.alerts_locked), stringResource(R.string.alerts_locked_detail), onlyLocked) {
            onlyLocked = it
            choices.onlyLocked = it
          }
          val off = howManyOff(choices.quiet, PhoneApps.all?.map { it.id })
          Line(
            stringResource(R.string.alerts_apps),
            if (off == 0) stringResource(R.string.alerts_none_off) else pluralStringResource(R.plurals.alerts_off_count, off, off),
            onClick = onApps,
          ) {
            Icon(Icons.Caret, null, Modifier.size(18.dp), LocalLook.current.quiet)
          }
        }
      }
    }
  }
}

/** "The last one went at 14:02, from Messages". It proves that alerts arrive, without anyone having to try it. */
@Composable
private fun proof(last: LastAlert?): String {
  if (last == null) return stringResource(R.string.alerts_none_yet)
  val context = LocalContext.current
  val time = DateFormat.getTimeFormat(context).format(last.time)
  val at = if (DateUtils.isToday(last.time)) {
    stringResource(R.string.alerts_at, time)
  } else {
    stringResource(R.string.alerts_on_day, DateUtils.formatDateTime(context, last.time, DateUtils.FORMAT_SHOW_DATE), time)
  }
  return if (last.app.isEmpty()) stringResource(R.string.alerts_last, at) else stringResource(R.string.alerts_last_from, at, last.app)
}

/** What alerts do, as a drawing: the phone, the computer, and a notification that goes across, once. */
@Composable
private fun Crossing() {
  val look = LocalLook.current
  var hasCrossed by rememberSaveable { mutableStateOf(false) }
  val along = remember { Animatable(if (hasCrossed || Motion.isStill) 1f else 0f) }
  LaunchedEffect(Unit) {
    along.animateTo(1f, Motion.travel)
    hasCrossed = true
  }
  Row(
    Modifier.fillMaxWidth().padding(top = 24.dp, bottom = 20.dp).clearAndSetSemantics {},
    Arrangement.spacedBy(14.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    Handset(92.dp)
    Row(
      Modifier
        .graphicsLayer {
          // It comes out of the phone.
          translationX = -48.dp.toPx() * (1 - along.value)
          alpha = along.value.coerceIn(0f, 1f)
        }
        .background(look.soft, CircleShape)
        .height(36.dp)
        .padding(start = 10.dp, end = 14.dp),
      Arrangement.spacedBy(8.dp),
      Alignment.CenterVertically,
    ) {
      Icon(Icons.Alerts, null, Modifier.size(20.dp), look.accent)
      Box(Modifier.size(38.dp, 6.dp).background(look.accent.copy(alpha = .45f), CircleShape))
    }
    Laptop(Modifier.size(132.dp, (132f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp))
  }
}

/**
 * Opens the page where the phone may let SyncBridge read notifications: SyncBridge's own one, the
 * list of all apps on a phone without that, or else what Android has about this app.
 */
private fun Context.openAlertAccess() {
  val listener = ComponentName(this, AlertListener::class.java).flattenToString()
  listOf(
    Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS).putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, listener),
    Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS),
    Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)),
  ).any { page -> runCatching { startActivity(page) }.isSuccess }
}
