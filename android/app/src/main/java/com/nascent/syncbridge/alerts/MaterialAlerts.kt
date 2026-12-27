package com.nascent.syncbridge.alerts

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
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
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
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.settings.openAlertAccess
import com.nascent.syncbridge.ui.Cell
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.FlatHandset
import com.nascent.syncbridge.ui.FlatLaptop
import com.nascent.syncbridge.ui.Group
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.SwitchLine

// Alerts in the Material theme. How things stand, and what the switches do, is in AlertsScreen.kt
// and AppsScreen.kt for both themes. Here is how the tab and the field on the Apps screen look.

/**
 * The Alerts tab. The question is the heading. Off, or while the phone doesn't allow it yet, the
 * drawing shows what alerts do. The switches are in one group, and the apps have a row of their own
 * that leads to their screen.
 */
@Composable
internal fun MaterialAlerts(
  bridge: Bridge,
  reach: Reach,
  state: Alerts,
  name: String,
  /** The proof that alerts arrive, while they're on. */
  proof: String?,
  onlyLocked: Boolean,
  onLocked: (Boolean) -> Unit,
  /** How many apps are off. */
  off: Int,
  onSettings: () -> Unit,
  onApps: () -> Unit,
) {
  val scheme = MaterialTheme.colorScheme
  val context = LocalContext.current
  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 16.dp)) {
      Text(
        stringResource(R.string.alerts_question, name),
        Modifier.padding(start = 8.dp, end = 8.dp, top = 8.dp, bottom = 16.dp).semantics { heading() },
        style = MaterialTheme.typography.headlineSmall,
      )
      if (state != Alerts.On) {
        MaterialCrossing(Modifier.align(Alignment.CenterHorizontally))
        Text(
          stringResource(R.string.alerts_teach, name),
          Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 20.dp),
          color = scheme.onSurfaceVariant,
          style = MaterialTheme.typography.bodyLarge,
          textAlign = TextAlign.Center,
        )
      }
      Group {
        // If the phone doesn't allow it yet, what's under the switch says so. No page opens before that was read.
        SwitchLine(stringResource(R.string.alerts_show, name), proof, state != Alerts.Off, onChange = bridge::showAlerts)
        when (state) {
          Alerts.Off -> Unit
          Alerts.NotAllowed -> Cell {
            Text(stringResource(R.string.perm_read_why, name), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
            FlowRow(Modifier.fillMaxWidth().padding(top = 10.dp), Arrangement.SpaceBetween, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
              Text(stringResource(R.string.alerts_not_allowed), Modifier.padding(end = 12.dp), style = MaterialTheme.typography.bodyLarge)
              PillButton(stringResource(R.string.allow), height = 48.dp, side = 20.dp) { context.openAlertAccess() }
            }
          }
          Alerts.On -> SwitchLine(stringResource(R.string.alerts_locked), stringResource(R.string.alerts_locked_detail), onlyLocked, onChange = onLocked)
        }
      }
      if (state == Alerts.On) {
        Group(Modifier.padding(top = 12.dp)) {
          Line(
            stringResource(R.string.alerts_apps),
            if (off == 0) stringResource(R.string.alerts_none_off) else pluralStringResource(R.plurals.alerts_off_count, off, off),
            onClick = onApps,
          ) {
            Icon(Icons.Caret, null, Modifier.size(20.dp), scheme.onSurfaceVariant)
          }
        }
      }
    }
  }
}

/** What alerts do, as a drawing on a ground with round ends: the phone, the computer, and a notification that goes across, once. */
@Composable
private fun MaterialCrossing(modifier: Modifier = Modifier) {
  val scheme = MaterialTheme.colorScheme
  var hasCrossed by rememberSaveable { mutableStateOf(false) }
  val along = remember { Animatable(if (hasCrossed || Motion.isStill) 1f else 0f) }
  LaunchedEffect(Unit) {
    along.animateTo(1f, Motion.travel)
    hasCrossed = true
  }
  // Out of the phone and towards the computer, whichever side each is on.
  val way = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1
  Row(
    modifier.widthIn(max = 312.dp).fillMaxWidth().height(200.dp).background(scheme.surfaceContainer, CircleShape).clearAndSetSemantics {},
    Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
  ) {
    FlatHandset(76.dp)
    Row(
      Modifier
        .graphicsLayer {
          // It comes out of the phone.
          translationX = -48.dp.toPx() * (1 - along.value) * way
          alpha = along.value.coerceIn(0f, 1f)
        }
        .background(scheme.tertiaryContainer, CircleShape)
        .height(36.dp)
        .padding(start = 10.dp, end = 14.dp),
      Arrangement.spacedBy(8.dp),
      Alignment.CenterVertically,
    ) {
      Icon(Icons.Alerts, null, Modifier.size(20.dp), scheme.onTertiaryContainer)
      Box(Modifier.size(34.dp, 6.dp).background(scheme.onTertiaryContainer.copy(alpha = .4f), CircleShape))
    }
    FlatLaptop(104.dp)
  }
}

/** The field on the Apps screen. It filters with every letter. A magnifying glass says what it's for, and a cross empties it once something is in it. */
@Composable
internal fun MaterialSearch(typed: String, modifier: Modifier, onType: (String) -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val words = stringResource(R.string.alerts_search)
  BasicTextField(
    typed,
    onType,
    modifier.fillMaxWidth().semantics { contentDescription = words },
    singleLine = true,
    textStyle = MaterialTheme.typography.bodyLarge.copy(color = scheme.onSurface),
    cursorBrush = SolidColor(scheme.primary),
  ) { field ->
    Row(
      Modifier.fillMaxWidth().background(scheme.surfaceContainerHigh, CircleShape).heightIn(min = 56.dp).padding(start = 16.dp, end = 4.dp),
      Arrangement.spacedBy(12.dp),
      Alignment.CenterVertically,
    ) {
      Icon(Icons.Search, null, Modifier.size(24.dp), scheme.onSurface)
      Box(Modifier.weight(1f).padding(vertical = 8.dp), Alignment.CenterStart) {
        if (typed.isEmpty()) Text(words, Modifier.clearAndSetSemantics {}, color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyLarge)
        field()
      }
      // Only while there's something to empty. Its room stays, so the words don't move.
      if (typed.isNotEmpty()) MaterialIconButton(Icons.Close, stringResource(R.string.clip_clear)) { onType("") } else Box(Modifier.size(48.dp))
    }
  }
}
