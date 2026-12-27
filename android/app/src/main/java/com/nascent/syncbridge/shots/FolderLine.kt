package com.nascent.syncbridge.shots

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenDocumentTree
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.ui.Cell
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.Label
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.Sheet
import com.nascent.syncbridge.ui.Touch
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial

/**
 * The last line on the Permissions page: the folder that new screenshots are offered from. It isn't
 * one of Android's permissions, but like them it's something the phone lets this app see, and it can
 * be given and taken back here. [onChoose] first says where to look, and then Android's picker opens.
 */
@Composable
internal fun FolderLine(onChoose: () -> Unit) {
  val folder = ShotsFolder.of(LocalContext.current)
  val view = LocalView.current
  var state by remember { mutableStateOf<Chosen?>(null) }
  // Asked again whenever this comes back to the front, because the folder can go at any time.
  val isInFront = LocalWindowInfo.current.isWindowFocused
  LaunchedEffect(folder.tree, isInFront) {
    val before = state
    state = folder.state()
    // Felt when one has just been chosen, as for any permission.
    if (before != null && before != state && state is Chosen.There) Touch.PastThePoint.play(view)
  }
  val name = stringResource(R.string.shots_folder)
  // In Material it's a place in a group, like every line on this page.
  val all: @Composable (@Composable ColumnScope.() -> Unit) -> Unit =
    if (isMaterial) { inside -> Cell(content = inside) } else { inside -> Column(Modifier.fillMaxWidth().padding(vertical = 14.dp), content = inside) }
  all {
    Text(name, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
    Label(stringResource(R.string.shots_why), Modifier.padding(top = 2.dp))
    AnimatedContent(
      state,
      Modifier.padding(top = 10.dp),
      transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) using SizeTransform(clip = false) { _, _ -> Motion.grow } },
      label = "folder",
    ) { now ->
      when (now) {
        null -> Box(Modifier.fillMaxWidth().heightIn(min = 48.dp))
        is Chosen.There -> Column(Modifier.fillMaxWidth()) {
          Row(Modifier.heightIn(min = 24.dp).semantics { liveRegion = LiveRegionMode.Polite }, Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
            Icon(Icons.Check, null, Modifier.size(20.dp), LocalLook.current.accent)
            Text(stringResource(R.string.shots_chosen, now.name), maxLines = 2, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodySmall)
          }
          if (!now.isOwn) Label(stringResource(R.string.shots_what_counts), Modifier.padding(top = 6.dp))
          FlowRow(Modifier.padding(top = 12.dp), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(8.dp)) {
            Quiet(stringResource(R.string.shots_change), name, onChoose)
            Quiet(stringResource(R.string.shots_remove), name, folder::remove)
          }
        }
        Chosen.None, Chosen.Gone -> FlowRow(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
          Text(
            stringResource(if (now == Chosen.Gone) R.string.shots_gone else R.string.shots_none),
            Modifier.padding(end = 12.dp).semantics { liveRegion = LiveRegionMode.Polite },
            fontWeight = FontWeight.Medium,
            style = MaterialTheme.typography.bodySmall,
          )
          PillButton(stringResource(if (now == Chosen.Gone) R.string.shots_again else R.string.shots_choose), height = 48.dp, side = 20.dp, onClick = onChoose)
        }
      }
    }
  }
}

/** Read aloud, it says what it's about too. */
@Composable
private fun Quiet(words: String, about: String, onClick: () -> Unit) {
  val look = LocalLook.current
  val label = stringResource(R.string.perm_label, words, about)
  // Material's soft button has its own colour for words.
  val ink = if (isMaterial) MaterialTheme.colorScheme.onSecondaryContainer else look.text
  PillButton(words, Modifier.semantics { contentDescription = label }, look.soft, ink, height = 48.dp, side = 20.dp, onClick = onClick)
}

/**
 * Before Android's picker opens, which this app can't draw in: where to go there, as a path and not
 * as a paragraph. Beside the sheet, or back, leaves without choosing.
 */
@Composable
internal fun BeforePicker(isAsking: Boolean, onDone: () -> Unit) {
  val context = LocalContext.current
  val folder = ShotsFolder.of(context)
  val picker = rememberLauncherForActivityResult(OpenDocumentTree()) { chosen: Uri? -> chosen?.let(folder::choose) }
  BackHandler(isAsking, onDone)
  AnimatedContent(isAsking, transitionSpec = { fadeIn(Motion.fade) togetherWith fadeOut(Motion.fade) }, label = "where") { asks ->
    Box(Modifier.fillMaxSize()) {
      if (asks) {
        Box(Modifier.fillMaxSize().background(LocalLook.current.shade).clickable(null, null, onClick = onDone))
        Box(Modifier.align(Alignment.BottomCenter).animateEnterExit(Motion.rise, Motion.sink)) {
          Where(onLeave = onDone) {
            onDone()
            // Every phone has one. If this one doesn't, the line goes on saying that nothing was chosen.
            runCatching { picker.launch(folder.likely) }
          }
        }
      }
    }
  }
}

@Composable
private fun Where(onLeave: () -> Unit, onContinue: () -> Unit) {
  val look = LocalLook.current
  // Leaving without choosing changes nothing, so in Material the sheet can be dragged away for that.
  Sheet(colour = look.raised, onDismiss = onLeave) {
    Text(stringResource(R.string.shots_where), Modifier.fillMaxWidth().semantics { heading() }, style = MaterialTheme.typography.headlineSmall)
    Text(stringResource(R.string.shots_where_detail), Modifier.fillMaxWidth().padding(top = 8.dp), color = look.quiet, style = MaterialTheme.typography.bodyLarge)
    FlowRow(
      Modifier.padding(top = 16.dp).fillMaxWidth().background(look.soft, RoundedCornerShape(if (isMaterial) 20.dp else 16.dp)).padding(16.dp, 14.dp).semantics(mergeDescendants = true) {},
      Arrangement.spacedBy(8.dp),
      Arrangement.spacedBy(8.dp),
      Alignment.CenterVertically,
    ) {
      Step(stringResource(R.string.shots_step_pictures))
      Icon(Icons.Caret, null, Modifier.size(14.dp), look.quiet)
      Step(stringResource(R.string.shots_step_shots))
      Icon(Icons.Caret, null, Modifier.size(14.dp), look.quiet)
      Text(stringResource(R.string.shots_step_use), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
    }
    Label(stringResource(R.string.shots_where_else), Modifier.fillMaxWidth().padding(top = 10.dp))
    PillButton(stringResource(R.string.go_on), Modifier.padding(top = 20.dp).fillMaxWidth(), onClick = onContinue)
  }
}

@Composable
private fun Step(words: String) {
  Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
    Icon(Drawings.Folder, null, Modifier.size(22.dp), LocalLook.current.accent)
    Text(words, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
  }
}
