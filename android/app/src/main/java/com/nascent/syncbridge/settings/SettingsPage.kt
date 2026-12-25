package com.nascent.syncbridge.settings

import android.content.Intent
import android.provider.Settings
import androidx.compose.foundation.background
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
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Toggle
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.ThemeChoice
import com.nascent.syncbridge.ui.theme.VioletDeep

/** Everything about the computer this phone belongs to. Reached from the settings icon on any screen. */
@Composable
fun SettingsPage(
  bridge: Bridge,
  reach: Reach,
  theme: ThemeChoice,
  onTheme: (ThemeChoice) -> Unit,
  onKeepRunning: () -> Unit,
  onBack: () -> Unit,
) {
  val look = LocalLook.current
  val context = LocalContext.current
  val name = bridge.computer?.name.orEmpty()
  Column(Modifier.fillMaxSize().statusBarsPadding()) {
    Row(Modifier.padding(start = 12.dp, top = 8.dp).height(52.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
      RoundButton(Icons.Back, stringResource(R.string.back), 48.dp, Color.Transparent, look.text, onClick = onBack)
      Text(stringResource(R.string.settings), style = MaterialTheme.typography.labelLarge)
    }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).navigationBarsPadding()) {
      Row(Modifier.padding(top = 10.dp, bottom = 22.dp), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
        Laptop(
          Modifier.size(92.dp, (92f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp),
          lit = { if (reach == Reach.Here) 1f else 0f },
          near = { if (reach == Reach.Away) 0f else 1f },
        )
        Column {
          Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.headlineSmall)
          Text(reach.inWords(), color = look.text.copy(alpha = .7f), style = MaterialTheme.typography.bodyLarge)
        }
      }
      Hairline()

      Text(stringResource(R.string.setting_by_itself), Modifier.padding(top = 20.dp), style = MaterialTheme.typography.bodyLarge)
      Choice(
        listOf(true to R.string.every_time, false to R.string.ask_first),
        bridge.connectsByItself,
        bridge::setConnectsByItself,
      )
      Text(stringResource(R.string.setting_theme), Modifier.padding(top = 14.dp), style = MaterialTheme.typography.bodyLarge)
      Choice(
        listOf(ThemeChoice.System to R.string.theme_system, ThemeChoice.Light to R.string.theme_light, ThemeChoice.Dark to R.string.theme_dark),
        theme,
        onTheme,
      )
      Line(
        stringResource(R.string.setting_take),
        stringResource(R.string.setting_take_detail, name),
        height = 76.dp,
        onClick = { bridge.takeWithoutAsking(!bridge.takesWithoutAsking) },
      ) { Toggle(bridge.takesWithoutAsking) }
      Line(
        stringResource(R.string.setting_alerts),
        stringResource(R.string.setting_alerts_detail, name),
        height = 76.dp,
        onClick = {
          val on = !bridge.showsAlerts
          bridge.showAlerts(on)
          // The phone has to allow it too, on a page of its own settings.
          if (on && !bridge.showsAlerts) {
            context.startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
          }
        },
      ) { Toggle(bridge.showsAlerts) }
      Line(stringResource(R.string.keep_running), stringResource(R.string.keep_running_detail), height = 70.dp, onClick = onKeepRunning) {
        Icon(Icons.Caret, null, Modifier.size(18.dp), look.text.copy(alpha = .6f))
      }
      Line(stringResource(R.string.setting_received), stringResource(R.string.setting_received_detail), height = 70.dp)
      val phone = remember {
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: android.os.Build.MODEL
      }
      Line(stringResource(R.string.setting_phone_name), phone, height = 70.dp)
      val version = remember { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
      Line(stringResource(R.string.setting_about), stringResource(R.string.setting_about_detail, version), height = 70.dp)
    }
  }
}

/** A few choices next to each other, of which one is picked. */
@Composable
private fun <T> Choice(choices: List<Pair<T, Int>>, picked: T?, onPick: (T) -> Unit) {
  val look = LocalLook.current
  Row(Modifier.padding(top = 10.dp, bottom = 8.dp).fillMaxWidth().background(look.soft, CircleShape).padding(4.dp).selectableGroup()) {
    for ((choice, label) in choices) {
      val isOn = choice == picked
      Box(
        Modifier
          .weight(1f)
          .clip(CircleShape)
          .background(if (isOn) VioletDeep else Color.Transparent)
          .selectable(isOn, role = Role.RadioButton) { onPick(choice) }
          .heightIn(min = 48.dp)
          .padding(8.dp),
        contentAlignment = Alignment.Center,
      ) {
        Text(
          stringResource(label),
          color = if (isOn) Color.White else look.softText,
          fontWeight = FontWeight.Medium,
          maxLines = 1,
          style = MaterialTheme.typography.bodyLarge,
          textAlign = TextAlign.Center,
        )
      }
    }
  }
}
