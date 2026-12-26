package com.nascent.syncbridge.settings

import android.provider.Settings
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.Detail
import com.nascent.syncbridge.ui.Heading
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.VioletDeep

@Composable
fun SettingsScreen(bridge: Bridge, reach: Reach, nameHeight: Dp, onDisconnect: () -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  Column(Modifier.fillMaxSize()) {
    Column(Modifier.fillMaxHeight(.375f).fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
      Spacer(Modifier.fillMaxHeight(.67f))
      Spacer(Modifier.height(nameHeight))
      Detail(
        stringResource(
          when (reach) {
            Reach.Here -> R.string.connected
            Reach.Reconnecting -> R.string.reconnecting
            Reach.Away -> R.string.away_detail
          },
        ),
      )
    }
    Column(
      Modifier
        .fillMaxSize()
        .clip(RoundedCornerShape(topStart = 36.dp, topEnd = 36.dp))
        .background(look.front)
        .verticalScroll(rememberScrollState())
        .padding(26.dp)
        .navigationBarsPadding(),
    ) {
      Text(stringResource(R.string.setting_by_itself), style = MaterialTheme.typography.bodyLarge)
      Row(
        Modifier.padding(vertical = 14.dp).fillMaxWidth().background(look.soft, CircleShape).padding(4.dp).selectableGroup(),
      ) {
        for ((always, label) in listOf(true to R.string.every_time, false to R.string.ask_first)) {
          val isOn = bridge.connectsByItself == always
          Box(
            Modifier
              .weight(1f)
              .clip(CircleShape)
              .background(if (isOn) VioletDeep else Color.Transparent)
              .selectable(isOn, role = Role.RadioButton) { bridge.setConnectsByItself(always) }
              .heightIn(min = 48.dp)
              .padding(8.dp),
            contentAlignment = Alignment.Center,
          ) {
            Text(
              stringResource(label),
              color = if (isOn) Color.White else look.softText,
              style = MaterialTheme.typography.bodyLarge,
              textAlign = TextAlign.Center,
            )
          }
        }
      }
      Line(stringResource(R.string.setting_received), stringResource(R.string.setting_received_detail))
      val phone = remember {
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: android.os.Build.MODEL
      }
      Line(stringResource(R.string.setting_phone_name), phone)
      val version = remember { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
      Line(stringResource(R.string.setting_about), stringResource(R.string.setting_about_detail, version))
      PillButton(
        stringResource(R.string.disconnect),
        Modifier.padding(top = 20.dp).fillMaxWidth(),
        look.soft,
        look.danger,
        onClick = onDisconnect,
      )
    }
  }
}

@Composable
private fun Line(title: String, detail: String) {
  Column(Modifier.fillMaxWidth().heightIn(min = 68.dp).padding(vertical = 8.dp), Arrangement.Center) {
    Text(title, style = MaterialTheme.typography.bodyLarge)
    Text(detail, color = LocalLook.current.text.copy(alpha = .74f), style = MaterialTheme.typography.bodySmall)
  }
}

@Composable
fun DisconnectQuestion(bridge: Bridge, onAnswer: (Boolean) -> Unit) {
  val name = bridge.computer?.name ?: bridge.computer.inWords()
  SheetQuestion(
    stringResource(R.string.disconnect_question, name),
    stringResource(R.string.disconnect_detail),
    stringResource(R.string.stay),
    stringResource(R.string.disconnect),
    onAnswer,
  )
}

/**
 * A question before something that can't be taken back. [leave] is the answer that changes
 * nothing, and it's the big button. [change] is the other one, and [onAnswer] hears true for it.
 */
@Composable
fun SheetQuestion(title: String, detail: String, leave: String, change: String, onAnswer: (Boolean) -> Unit) =
  // It scrolls if it has to: with large text, a long question is taller than a small screen.
  Sheet(Modifier.verticalScroll(rememberScrollState()), colour = LocalLook.current.raised) {
    Heading(title)
    Detail(detail, Modifier.padding(top = 12.dp, bottom = 28.dp))
    PillButton(leave, Modifier.fillMaxWidth()) { onAnswer(false) }
    val look = LocalLook.current
    PillButton(
      change,
      Modifier.padding(top = 10.dp).fillMaxWidth(),
      look.soft,
      look.danger,
    ) { onAnswer(true) }
  }
