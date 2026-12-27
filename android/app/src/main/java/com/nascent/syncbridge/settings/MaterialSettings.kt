package com.nascent.syncbridge.settings

import android.provider.Settings
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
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
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.PointerSpeed
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Cell
import com.nascent.syncbridge.ui.Group
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.MaterialIconButton
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.Segments
import com.nascent.syncbridge.ui.SmallComputer
import com.nascent.syncbridge.ui.SwitchLine
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.theme.Colours
import com.nascent.syncbridge.ui.theme.Theme
import com.nascent.syncbridge.ui.theme.ThemeChoice

/**
 * Settings in the Material theme. It holds what the classic page holds, in Material's parts: lines
 * that belong together share one container, a choice among a few is a row of joined buttons, and a
 * group's name is in the live colour. "How it looks" has the theme, Material's colours, and light
 * or dark.
 */
@Composable
internal fun MaterialSettings(
  bridge: Bridge,
  reach: Reach,
  permissions: Permissions,
  look: ThemeChoice,
  onLook: (ThemeChoice) -> Unit,
  theme: Theme,
  onTheme: (Theme) -> Unit,
  colours: Colours,
  onColours: (Colours) -> Unit,
  /** Brings "Take files without asking" into sight. */
  taking: BringIntoViewRequester,
  scroll: ScrollState,
  onPermissions: () -> Unit,
  onBack: () -> Unit,
) {
  val scheme = MaterialTheme.colorScheme
  val context = LocalContext.current
  val name = bridge.computer?.name.orEmpty()
  val named = Modifier.padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 8.dp).semantics { heading() }
  Column(Modifier.fillMaxSize().statusBarsPadding()) {
    Row(Modifier.padding(horizontal = 4.dp).heightIn(min = 64.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
      MaterialIconButton(Icons.Back, stringResource(R.string.back), ink = scheme.onSurface, onClick = onBack)
      Text(stringResource(R.string.settings), style = MaterialTheme.typography.titleLarge)
    }
    Column(Modifier.fillMaxSize().verticalScroll(scroll).padding(horizontal = 16.dp).navigationBarsPadding().padding(bottom = 32.dp)) {
      Row(Modifier.padding(start = 8.dp, end = 8.dp, top = 8.dp, bottom = 20.dp), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
        SmallComputer(64.dp, reach == Reach.Away)
        Column {
          Text(name, maxLines = 3, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleLarge)
          Text(reach.inWords(), color = scheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
        }
      }
      Group {
        Named(R.string.setting_by_itself) {
          Segments(listOf(true to R.string.every_time, false to R.string.only_open), bridge.connectsByItself, onPick = bridge::setConnectsByItself)
        }
      }

      Label(stringResource(R.string.setting_looks), named, isName = true)
      Group {
        Named(R.string.setting_kind) {
          Segments(listOf(Theme.Classic to R.string.theme_classic, Theme.Material to R.string.theme_material), theme, onPick = onTheme)
        }
        // The colours belong to Material. With the classic theme chosen, this whole page is the classic one, which doesn't offer them.
        Named(R.string.setting_colours) { ColourChoice(colours, onColours) }
        Named(R.string.setting_theme) {
          Segments(
            listOf(ThemeChoice.System to R.string.theme_system, ThemeChoice.Light to R.string.theme_light, ThemeChoice.Dark to R.string.theme_dark),
            look,
            onPick = onLook,
          )
        }
      }

      Group(Modifier.padding(top = 20.dp)) {
        SwitchLine(
          stringResource(R.string.setting_take),
          stringResource(R.string.setting_take_detail, name),
          bridge.takesWithoutAsking,
          Modifier.bringIntoViewRequester(taking),
          onChange = bridge::takeWithoutAsking,
        )
        SwitchLine(
          stringResource(R.string.setting_ring, name),
          if (bridge.mayRing) stringResource(R.string.setting_ring_on) else stringResource(R.string.setting_ring_off, name),
          bridge.mayRing,
          onChange = bridge::letRing,
        )
      }

      Label(stringResource(R.string.setting_remote), named, isName = true)
      Group {
        SwitchLine(
          stringResource(R.string.setting_scroll),
          stringResource(if (bridge.scrollsNaturally) R.string.setting_scroll_on else R.string.setting_scroll_off),
          bridge.scrollsNaturally,
          onChange = bridge::scrollNaturally,
        )
        Named(R.string.setting_speed) {
          Segments(
            listOf(PointerSpeed.Slow to R.string.speed_slow, PointerSpeed.Medium to R.string.speed_medium, PointerSpeed.Fast to R.string.speed_fast),
            bridge.pointerSpeed,
            onPick = bridge::choosePointerSpeed,
          )
        }
      }

      Group(Modifier.padding(top = 20.dp)) {
        val (allowed, all) = count(permissions.lines)
        Line(stringResource(R.string.permissions), stringResource(R.string.permissions_count, allowed, all), onClick = onPermissions) {
          Icon(Icons.Caret, null, Modifier.size(20.dp), scheme.onSurfaceVariant)
        }
        Line(stringResource(R.string.setting_received), stringResource(R.string.setting_received_detail))
        val phone = remember {
          Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: android.os.Build.MODEL
        }
        Line(stringResource(R.string.setting_phone_name), phone)
        val version = remember { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
        UpdateLine(version)
        Line(stringResource(R.string.setting_about), stringResource(R.string.setting_about_detail, version))
      }
    }
  }
}

/** One place in a group: the name of what's chosen there, and under it the choices. */
@Composable
private fun Named(name: Int, choices: @Composable () -> Unit) = Cell {
  Text(stringResource(name), Modifier.padding(bottom = 10.dp), style = MaterialTheme.typography.bodyLarge)
  choices()
}

private val Colours.title
  get() = when (this) {
    Colours.Violet -> R.string.colours_violet
    Colours.SoftViolet -> R.string.colours_soft_violet
    Colours.Indigo -> R.string.colours_indigo
    Colours.Plum -> R.string.colours_plum
  }

/**
 * Material's four sets of colours, to choose from. Each shows its own colour and its name, and the
 * chosen one has a tick, a ring and a ground, so it doesn't rest on colour alone. With large text
 * they're two by two, so the names keep their room.
 */
@Composable
private fun ColourChoice(picked: Colours, onPick: (Colours) -> Unit) {
  val one = @Composable { colours: Colours, room: Modifier -> Hue(colours, colours == picked, room) { onPick(colours) } }
  if (isTextLarge(1.3f)) {
    Column(Modifier.fillMaxWidth().selectableGroup(), Arrangement.spacedBy(4.dp)) {
      for (pair in Colours.entries.chunked(2)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(4.dp)) { for (colours in pair) one(colours, Modifier.weight(1f)) }
      }
    }
  } else {
    Row(Modifier.fillMaxWidth().selectableGroup(), Arrangement.spacedBy(4.dp)) { for (colours in Colours.entries) one(colours, Modifier.weight(1f)) }
  }
}

/** One set of colours: a round swatch, its live colour over the colour of its cards, and its name. */
@Composable
private fun Hue(colours: Colours, isOn: Boolean, modifier: Modifier, onPick: () -> Unit) {
  val scheme = MaterialTheme.colorScheme
  val ground by animateColorAsState(scheme.secondaryContainer.copy(alpha = if (isOn) 1f else 0f), Motion.tint, label = "ground")
  // A set is shown in its light colours, in light and in dark, so it's always told by the same two.
  val live = colours.light.primary
  val card = colours.light.primaryContainer
  Column(
    modifier
      .clip(RoundedCornerShape(16.dp))
      .background(ground)
      .selectable(isOn, role = Role.RadioButton, onClick = onPick)
      .padding(start = 2.dp, end = 2.dp, top = 10.dp, bottom = 8.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterHorizontally,
  ) {
    Box(
      Modifier.size(40.dp).drawBehind {
        val round = size.minDimension / 2
        // Around the chosen one, a ring in this theme's live colour, apart from the swatch.
        if (isOn) drawCircle(scheme.primary, round + 4.dp.toPx())
        drawCircle(scheme.surface, round + 2.dp.toPx())
        drawCircle(card)
        clipRect(bottom = size.height / 2) { drawCircle(live) }
      },
      Alignment.Center,
    ) {
      if (isOn) {
        val onLive = colours.light.onPrimary
        Box(Modifier.size(26.dp).background(onLive, CircleShape).padding(2.dp).background(live, CircleShape), Alignment.Center) {
          Icon(Icons.Check, null, Modifier.size(14.dp), onLive)
        }
      }
    }
    Text(
      stringResource(colours.title),
      color = if (isOn) scheme.onSecondaryContainer else scheme.onSurfaceVariant,
      style = MaterialTheme.typography.labelMedium,
      textAlign = TextAlign.Center,
    )
  }
}
