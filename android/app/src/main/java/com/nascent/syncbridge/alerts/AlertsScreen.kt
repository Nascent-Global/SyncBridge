package com.nascent.syncbridge.alerts

import android.content.Context
import android.content.Intent
import android.provider.Settings
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.graphics.drawable.toBitmap
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.AlertChoices
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Line
import com.nascent.syncbridge.ui.Title
import com.nascent.syncbridge.ui.Toggle
import com.nascent.syncbridge.ui.atStart
import com.nascent.syncbridge.ui.inWords
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** An app on this phone that could have its alerts shown on the computer. */
private class App(val id: String, val name: String, val icon: ImageBitmap)

/**
 * Which of this phone's alerts go to the computer: all of them or none, only while the phone is
 * locked, and app by app. The apps are the ones with an icon on the phone's home screen.
 */
@Composable
fun AlertsScreen(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  val context = LocalContext.current
  val choices = remember { AlertChoices(context) }
  val isOn = bridge.showsAlerts
  var onlyLocked by remember { mutableStateOf(choices.onlyLocked) }
  var quiet by remember { mutableStateOf(choices.quiet) }
  val apps by produceState(emptyList<App>()) { value = withContext(Dispatchers.IO) { appsOn(context) } }
  val computer = bridge.computer

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings)
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 24.dp)) {
      item {
        Title(stringResource(R.string.alerts), Modifier.padding(top = 10.dp, bottom = 6.dp))
        Text(
          stringResource(R.string.alerts_question, computer.inWords()),
          Modifier.padding(bottom = 12.dp),
          style = MaterialTheme.typography.headlineSmall,
        )
        Line(
          stringResource(R.string.alerts_show, computer.inWords()),
          stringResource(R.string.alerts_show_detail),
          onClick = {
            val on = !isOn
            bridge.showAlerts(on)
            // The phone has to allow it too, on a page of its own settings.
            if (on && !bridge.showsAlerts) {
              context.startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
          },
        ) { Toggle(isOn) }
        Line(
          stringResource(R.string.alerts_locked),
          stringResource(R.string.alerts_locked_detail),
          Modifier.alpha(if (isOn) 1f else .45f),
          onClick = {
            onlyLocked = !onlyLocked
            choices.onlyLocked = onlyLocked
          }.takeIf { isOn },
        ) { Toggle(onlyLocked) }
        Label(stringResource(R.string.alerts_apps), Modifier.padding(top = 22.dp, bottom = 2.dp))
      }
      items(apps, key = { it.id }) { app ->
        val rings = app.id !in quiet
        Line(
          app.name,
          null,
          Modifier.alpha(if (isOn) 1f else .45f),
          height = 64.dp,
          onClick = {
            quiet = if (rings) quiet + app.id else quiet - app.id
            choices.quiet = quiet
          }.takeIf { isOn },
          front = { Image(app.icon, null, Modifier.size(40.dp)) },
        ) { Toggle(rings) }
      }
    }
  }
}

/** The apps that have an icon on the phone's home screen, by name. This one is left out. */
private fun appsOn(context: Context): List<App> {
  val launcher = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
  val manager = context.packageManager
  return manager.queryIntentActivities(launcher, 0)
    .distinctBy { it.activityInfo.packageName }
    .filter { it.activityInfo.packageName != context.packageName }
    .map { App(it.activityInfo.packageName, it.loadLabel(manager).toString(), it.loadIcon(manager).toBitmap(96, 96).asImageBitmap()) }
    .sortedBy { it.name.lowercase() }
}
