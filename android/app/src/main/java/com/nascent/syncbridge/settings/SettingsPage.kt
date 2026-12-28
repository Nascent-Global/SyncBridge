package com.nascent.syncbridge.settings

import android.provider.Settings
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.PointerSpeed
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.SwitchLine
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.theme.Colours
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.CLASSIC_IS_OFFERED
import com.nascent.syncbridge.ui.theme.Theme
import com.nascent.syncbridge.ui.theme.ThemeChoice
import com.nascent.syncbridge.ui.theme.themesOffered
import com.nascent.syncbridge.ui.theme.isMaterial

/** Everything about the computer this phone belongs to. Reached from the settings icon on any screen. */
@Composable
fun SettingsPage(
  bridge: Bridge,
  reach: Reach,
  permissions: Permissions,
  theme: ThemeChoice,
  onTheme: (ThemeChoice) -> Unit,
  /** Classic or Material, and which of Material's colours. A change shows in the whole app at once. */
  kind: Theme,
  onKind: (Theme) -> Unit,
  colours: Colours,
  onColours: (Colours) -> Unit,
  /** Opens with "Take files without asking" in sight, when something led there. */
  atTaking: Boolean,
  onPermissions: () -> Unit,
  onBack: () -> Unit,
) {
  val look = LocalLook.current
  val context = LocalContext.current
  val name = bridge.computer?.name.orEmpty()
  InPlainSight()
  val taking = remember { BringIntoViewRequester() }
  LaunchedEffect(Unit) { if (atTaking) taking.bringIntoView() }
  // One for both themes, so the page stays where it is when the other theme is chosen.
  val scroll = rememberScrollState()
  if (isMaterial) return MaterialSettings(bridge, reach, permissions, theme, onTheme, kind, onKind, colours, onColours, taking, scroll, onPermissions, onBack)
  Column(Modifier.fillMaxSize().statusBarsPadding()) {
    Row(Modifier.padding(start = 12.dp, top = 8.dp).heightIn(min = 52.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
      RoundButton(Icons.Back, stringResource(R.string.back), 48.dp, Color.Transparent, look.text, onClick = onBack)
      Text(stringResource(R.string.settings), style = MaterialTheme.typography.labelLarge)
    }
    Column(Modifier.fillMaxSize().verticalScroll(scroll).padding(horizontal = 24.dp).navigationBarsPadding()) {
      Row(Modifier.padding(top = 10.dp, bottom = 22.dp), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
        Laptop(
          Modifier.size(92.dp, (92f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp),
          lit = { if (reach == Reach.Here) 1f else 0f },
          near = { if (reach == Reach.Away) 0f else 1f },
        )
        Column {
          Text(name, maxLines = 3, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.headlineSmall)
          Text(reach.inWords(), color = look.quiet, style = MaterialTheme.typography.bodyLarge)
        }
      }
      Hairline()

      Text(stringResource(R.string.setting_by_itself), Modifier.padding(top = 20.dp), style = MaterialTheme.typography.bodyLarge)
      Choice(
        listOf(true to R.string.every_time, false to R.string.only_open),
        bridge.connectsByItself,
        bridge::setConnectsByItself,
      )
      // The way to the other theme, while there is one to choose. Its colours belong to Material, so they're only offered there.
      val themes = themesOffered(CLASSIC_IS_OFFERED)
      if (themes.size > 1) {
        Text(stringResource(R.string.setting_kind), Modifier.padding(top = 14.dp), style = MaterialTheme.typography.bodyLarge)
        Choice(themes.map { it to if (it == Theme.Classic) R.string.theme_classic else R.string.theme_material }, kind, onKind)
      }
      Text(stringResource(R.string.setting_theme), Modifier.padding(top = 14.dp), style = MaterialTheme.typography.bodyLarge)
      Choice(
        listOf(ThemeChoice.System to R.string.theme_system, ThemeChoice.Light to R.string.theme_light, ThemeChoice.Dark to R.string.theme_dark),
        theme,
        onTheme,
      )
      SwitchLine(
        stringResource(R.string.setting_take),
        stringResource(R.string.setting_take_detail, name),
        bridge.takesWithoutAsking,
        Modifier.bringIntoViewRequester(taking),
        height = 76.dp,
        onChange = bridge::takeWithoutAsking,
      )
      SwitchLine(
        stringResource(R.string.setting_ring, name),
        if (bridge.mayRing) stringResource(R.string.setting_ring_on) else stringResource(R.string.setting_ring_off, name),
        bridge.mayRing,
        height = 76.dp,
        onChange = bridge::letRing,
      )
      Label(stringResource(R.string.setting_remote), Modifier.padding(top = 24.dp, bottom = 4.dp).semantics { heading() })
      SwitchLine(
        stringResource(R.string.setting_scroll),
        stringResource(if (bridge.scrollsNaturally) R.string.setting_scroll_on else R.string.setting_scroll_off),
        bridge.scrollsNaturally,
        hasLine = false,
        onChange = bridge::scrollNaturally,
      )
      Text(stringResource(R.string.setting_speed), Modifier.padding(top = 14.dp), style = MaterialTheme.typography.bodyLarge)
      Choice(
        listOf(PointerSpeed.Slow to R.string.speed_slow, PointerSpeed.Medium to R.string.speed_medium, PointerSpeed.Fast to R.string.speed_fast),
        bridge.pointerSpeed,
        bridge::choosePointerSpeed,
      )
      Hairline(Modifier.padding(top = 16.dp))
      val (allowed, all) = count(permissions.lines)
      Line(stringResource(R.string.permissions), stringResource(R.string.permissions_count, allowed, all), height = 70.dp, onClick = onPermissions) {
        Icon(Icons.Caret, null, Modifier.size(18.dp), look.quiet)
      }
      Line(stringResource(R.string.setting_received), stringResource(R.string.setting_received_detail), height = 70.dp)
      val phone = remember {
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: android.os.Build.MODEL
      }
      Line(stringResource(R.string.setting_phone_name), phone, height = 70.dp)
      val version = remember { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
      Line(stringResource(R.string.setting_about), stringResource(R.string.setting_about_detail, version), height = 70.dp)
      UpdateLine(version)
    }
  }
}

/** A few choices next to each other, of which one is picked. With large text they're below each other. */
@Composable
private fun <T> Choice(choices: List<Pair<T, Int>>, picked: T?, onPick: (T) -> Unit) {
  val look = LocalLook.current
  val shape = RoundedCornerShape(28.dp)
  val group = Modifier.padding(top = 10.dp, bottom = 8.dp).fillMaxWidth().background(look.soft, shape).padding(4.dp).selectableGroup()
  val options = @Composable { room: Modifier ->
    for ((choice, label) in choices) {
      val isOn = choice == picked
      Box(
        room
          .clip(RoundedCornerShape(24.dp))
          .background(if (isOn) look.fill else Color.Transparent)
          .selectable(isOn, role = Role.RadioButton) { onPick(choice) }
          .heightIn(min = 48.dp)
          .padding(10.dp, 8.dp),
        contentAlignment = Alignment.Center,
      ) {
        Text(
          stringResource(label),
          color = if (isOn) look.onFill else look.text,
          fontWeight = FontWeight.Medium,
          style = MaterialTheme.typography.bodyLarge,
          textAlign = TextAlign.Center,
        )
      }
    }
  }
  if (isTextLarge(1.3f)) {
    Column(group) { options(Modifier.fillMaxWidth()) }
  } else {
    // All as tall as the one with the most lines.
    Row(group.height(IntrinsicSize.Min)) { options(Modifier.weight(1f).fillMaxHeight()) }
  }
}
