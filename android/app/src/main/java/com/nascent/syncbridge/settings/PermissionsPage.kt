package com.nascent.syncbridge.settings

import android.text.format.DateUtils
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.shots.BeforePicker
import com.nascent.syncbridge.shots.FolderLine
import com.nascent.syncbridge.shots.ShotsFolder
import com.nascent.syncbridge.ui.Cell
import com.nascent.syncbridge.ui.Group
import com.nascent.syncbridge.ui.Hairline
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.InPlainSight
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.BackBar
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

/**
 * Everything the phone may have to allow, in groups by what it's for. Each line has one sentence of
 * why, how it stands, and one button that asks or opens the exact page. Nothing here asks by itself.
 * [name] is the computer.
 */
@Composable
fun PermissionsPage(permissions: Permissions, name: String, onBack: () -> Unit) = Box {
  var asksForFolder by remember { mutableStateOf(false) }
  if (isMaterial) {
    // The page's name is in the bar on top. Each group is one container, and the folder has one of its own.
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
      BackBar(stringResource(R.string.permissions), onBack)
      Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).navigationBarsPadding().padding(bottom = 32.dp)) {
        Groups(permissions, name, permissions.lines)
        Group(Modifier.padding(top = 20.dp)) { FolderLine { asksForFolder = true } }
      }
    }
  } else {
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
      Row(Modifier.padding(start = 12.dp, top = 8.dp).heightIn(min = 52.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
        RoundButton(Icons.Back, stringResource(R.string.back), 48.dp, Color.Transparent, LocalLook.current.text, onClick = onBack)
        Text(stringResource(R.string.settings), style = MaterialTheme.typography.labelLarge)
      }
      Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).navigationBarsPadding().padding(bottom = 24.dp)) {
        Text(stringResource(R.string.permissions), Modifier.padding(top = 10.dp).semantics { heading() }, style = MaterialTheme.typography.headlineSmall)
        Groups(permissions, name, permissions.lines)
        Hairline()
        FolderLine { asksForFolder = true }
      }
    }
  }
  BeforePicker(asksForFolder) { asksForFolder = false }
}

/**
 * The same page once, for someone who had a computer before SyncBridge asked for everything at
 * the start: only the lines that this phone doesn't allow yet, the Screenshots folder if none is
 * chosen, and "Done" from the first moment. Which lines those are is settled when the page opens,
 * so a line that's allowed meanwhile stays, with its tick. If there's nothing to list, it's read
 * at once and nothing shows. A phone that went through the first start never sees it.
 */
@Composable
fun AfterUpdate(permissions: Permissions, name: String, onDone: () -> Unit) = Box {
  val listed = remember { permissions.afterUpdate.map { it.need }.toSet() }
  val folder = ShotsFolder.of(LocalContext.current)
  val asksFolder = remember { folder.tree == null }
  if (listed.isEmpty() && !asksFolder) {
    LaunchedEffect(Unit) { onDone() }
    return@Box
  }
  var asksForFolder by remember { mutableStateOf(false) }
  // Material's groups reach nearer to the sides, and their names and the heading stand in from them.
  val material = isMaterial
  Column(Modifier.fillMaxSize().background(LocalLook.current.front).statusBarsPadding().navigationBarsPadding()) {
    Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = if (material) 16.dp else 24.dp)) {
      val inset = if (material) 8.dp else 0.dp
      Text(stringResource(R.string.permissions), Modifier.padding(start = inset, end = inset, top = 24.dp).semantics { heading() }, style = MaterialTheme.typography.headlineSmall)
      Text(stringResource(R.string.after_update), Modifier.padding(start = inset, end = inset, top = 6.dp), color = LocalLook.current.quiet, style = MaterialTheme.typography.bodyLarge)
      Groups(permissions, name, permissions.lines.filter { it.need in listed })
      if (asksFolder) {
        if (material) Group(Modifier.padding(top = 20.dp)) { FolderLine { asksForFolder = true } } else FolderLine { asksForFolder = true }
      }
      Label(stringResource(R.string.perm_later), Modifier.padding(start = inset * 2, end = inset * 2, top = 16.dp, bottom = 16.dp))
    }
    PillButton(stringResource(R.string.done), Modifier.padding(start = 24.dp, end = 24.dp, top = 8.dp, bottom = 24.dp).fillMaxWidth(), onClick = onDone)
  }
  BeforePicker(asksForFolder) { asksForFolder = false }
}

@Composable
private fun Groups(permissions: Permissions, name: String, lines: List<Permission>) {
  InPlainSight()
  val view = LocalView.current
  // Felt when one has just been allowed, not when it already was.
  val allowed = lines.filter { it.answer == Allowance.Allowed }.map { it.need }.toSet()
  var before by remember { mutableStateOf(allowed) }
  LaunchedEffect(allowed) {
    if ((allowed - before).isNotEmpty()) Touch.PastThePoint.play(view)
    before = allowed
  }
  val material = isMaterial
  for ((purpose, group) in lines.groupBy { it.need.purpose }) {
    val named = if (material) Modifier.padding(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 8.dp) else Modifier.padding(top = 24.dp)
    Label(stringResource(purpose.title, name), named.semantics { heading() }, isName = true)
    if (material) {
      // One container for the group. Its lines are apart by themselves, so no line is drawn between them.
      Group { for (line in group) One(line, permissions, name) }
    } else {
      for (line in group) {
        One(line, permissions, name)
        if (line != group.last()) Hairline()
      }
    }
  }
}

/** One line: the name, why, how it stands as an icon and a word, and the one button while there's something to do. */
@Composable
private fun One(line: Permission, permissions: Permissions, name: String) {
  val need = line.need
  val all: @Composable (@Composable ColumnScope.() -> Unit) -> Unit =
    if (isMaterial) { inside -> Cell(content = inside) } else { inside -> Column(Modifier.fillMaxWidth().padding(vertical = 14.dp), content = inside) }
  all {
    Text(stringResource(need.title), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
    Label(permissions.why(need, name), Modifier.padding(top = 2.dp))
    // Android's page about the app doesn't lead there, so its two names are said.
    if (need == Need.Network && line.answer != Allowance.Allowed && permissions.isRefused(need)) Label(stringResource(R.string.perm_network_where))
    AnimatedContent(
      line,
      Modifier.padding(top = 10.dp),
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
      label = "state",
    ) { now ->
      FlowRow(Modifier.fillMaxWidth().heightIn(min = 24.dp), Arrangement.SpaceBetween, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        State(now.answer)
        if (now.button != null) {
          val words = stringResource(now.button)
          // Several lines have the same word on their button. Read aloud, it says which one it is.
          val label = stringResource(R.string.perm_label, words, stringResource(need.title))
          PillButton(words, Modifier.semantics { contentDescription = label }, height = 48.dp, side = 20.dp) { permissions.allow(need) }
        }
      }
    }
  }
}

/** For what the app can't check it says when the page was opened, and before that nothing. */
@Composable
private fun State(answer: Allowance) {
  val words = when (answer) {
    Allowance.Allowed -> stringResource(R.string.allowed)
    Allowance.NotYet -> stringResource(R.string.not_allowed_yet)
    is Allowance.Opened -> answer.at?.let {
      stringResource(R.string.perm_opened, DateUtils.formatDateTime(LocalContext.current, it, DateUtils.FORMAT_SHOW_DATE))
    }.orEmpty()
  }
  Row(Modifier.padding(end = 12.dp).semantics { liveRegion = LiveRegionMode.Polite }, Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
    if (answer == Allowance.Allowed) Icon(Icons.Check, null, Modifier.size(20.dp), LocalLook.current.accent)
    Text(words, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodySmall)
  }
}

/** The sentence of why, with the name of the computer or of the phone's maker in it. */
@Composable
internal fun Permissions.why(need: Need, name: String) = stringResource(need.why, if (need == Need.Autostart) maker else name)
