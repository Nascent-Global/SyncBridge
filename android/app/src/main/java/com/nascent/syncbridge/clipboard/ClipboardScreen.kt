package com.nascent.syncbridge.clipboard

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.text.format.DateUtils
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.theme.LocalLook
import kotlinx.coroutines.delay

/**
 * What this phone's clipboard holds. [isPrivate] means it was marked as a password or the like, and
 * [isOurs] that SyncBridge put it there, so the computer has it already.
 */
internal data class Copied(val text: String, val isPrivate: Boolean, val copiedAt: Long, val isOurs: Boolean)

/**
 * While sync is on and the app is in front, what this phone has copied goes up by itself. Android
 * only lets an app read the clipboard then, so that's as automatic as this direction can be.
 * What a password manager marked as private stays here until it's sent by hand.
 */
@Composable
fun SendWhatWasCopied(bridge: Bridge) {
  if (!bridge.syncsClipboard) return
  val context = LocalContext.current
  val clipboard = remember { context.getSystemService(ClipboardManager::class.java) }
  // So the same text doesn't go twice, while the first one is still on its way.
  var sent by remember { mutableStateOf<String?>(null) }
  val send = {
    val held = clipboard.copied(context)
    // Old text stays here too: by now something newer may be on the computer's clipboard.
    val isNew = held != null && !held.isPrivate && !held.isOurs && held.copiedAt > bridge.copiedUpTo
    if (held != null && isNew && held.text != sent && bridge.reach == Reach.Here && bridge.clips.none { it.text == held.text }) {
      sent = held.text
      bridge.sendClip(held.text, held.copiedAt)
    }
  }
  val isInFront = LocalWindowInfo.current.isWindowFocused
  LaunchedEffect(isInFront, bridge.reach) { if (isInFront) send() }
  DisposableEffect(clipboard) {
    val listener = ClipboardManager.OnPrimaryClipChangedListener { send() }
    clipboard.addPrimaryClipChangedListener(listener)
    onDispose { clipboard.removePrimaryClipChangedListener(listener) }
  }
}

/**
 * Everything that was copied lately, on either device, as one list of cards. Darker cards are
 * from the computer and have a copy icon. Lighter ones are from this phone and have a send icon.
 * Sync and clearing the list are two icons in the top row.
 *
 * Android only lets an app read the clipboard while it's on screen and in front, so the phone's
 * own card is read here and nowhere else.
 */
@Composable
fun ClipboardScreen(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  val clipboard = remember { context.getSystemService(ClipboardManager::class.java) }
  val computer = bridge.computer
  val appName = stringResource(R.string.app_name)

  var mine by remember { mutableStateOf<Copied?>(null) }
  val isInFront = LocalWindowInfo.current.isWindowFocused
  // Coming back from another app, something else may have been copied.
  LaunchedEffect(isInFront) { if (isInFront) mine = clipboard.copied(context) }
  DisposableEffect(clipboard) {
    val listener = ClipboardManager.OnPrimaryClipChangedListener { mine = clipboard.copied(context) }
    clipboard.addPrimaryClipChangedListener(listener)
    onDispose { clipboard.removePrimaryClipChangedListener(listener) }
  }
  // Counts the minutes, so "5 min ago" stays true while the screen is open.
  var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
  LaunchedEffect(Unit) {
    while (true) {
      delay(30_000)
      now = System.currentTimeMillis()
    }
  }

  val clips = bridge.clips
  // What this phone holds and the computer doesn't have yet. Once it's in the list, it's there.
  val waiting = mine?.takeIf { held -> !held.isOurs && clips.none { it.text == held.text } }
  val send = stringResource(R.string.clip_send, computer.inWords())
  val canSend = reach != Reach.Away

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings) {
      val isOn = bridge.syncsClipboard
      val sync = stringResource(R.string.clip_sync)
      Box(
        Modifier
          .padding(end = 4.dp)
          .size(40.dp)
          .clip(CircleShape)
          .background(if (isOn) look.accent else Color.Transparent)
          .border(1.5.dp, if (isOn) Color.Transparent else look.text.copy(alpha = .28f), CircleShape)
          .toggleable(isOn, role = Role.Switch, onValueChange = bridge::syncClipboard)
          .semantics { contentDescription = sync },
        Alignment.Center,
      ) {
        Icon(Icons.Sync, null, Modifier.size(20.dp), if (isOn) look.front else look.text.copy(alpha = .7f))
      }
      RoundButton(Icons.Trash, stringResource(R.string.clip_clear), 48.dp, Color.Transparent, look.text.copy(alpha = if (clips.isEmpty()) .3f else 1f), iconSize = 21.dp) {
        bridge.clearClips()
      }
    }
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 24.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
      item { Spacer(Modifier.height(2.dp)) }
      if (waiting != null) {
        item(key = "waiting") {
          Card(false, stringResource(R.string.clip_not_sent), if (waiting.isPrivate) stringResource(R.string.clip_private) else waiting.text, bridge.clipProblem) {
            RoundButton(Icons.Send, send, 44.dp, Color.Transparent, look.softText.copy(alpha = if (canSend) 1f else .35f), iconSize = 21.dp) {
              if (canSend) bridge.sendClip(waiting.text, waiting.copiedAt)
            }
          }
        }
      }
      items(clips, key = { it.id }) { clip ->
        Card(clip.isFromComputer, ago(clip.time, now), clip.text, null) {
          if (clip.isFromComputer) {
            RoundButton(Icons.Copy, stringResource(R.string.clip_copy), 44.dp, Color.Transparent, look.softText, iconSize = 21.dp) {
              clipboard.setPrimaryClip(ClipData.newPlainText(appName, clip.text))
            }
          } else {
            RoundButton(Icons.Send, send, 44.dp, Color.Transparent, look.softText.copy(alpha = if (canSend) 1f else .35f), iconSize = 21.dp) {
              if (canSend) bridge.sendClip(clip.text)
            }
          }
        }
      }
      item {
        if (clips.isEmpty() && waiting == null) {
          Column(Modifier.fillMaxWidth().padding(top = 56.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(stringResource(R.string.clip_empty), style = MaterialTheme.typography.headlineSmall, textAlign = TextAlign.Center)
            Small(stringResource(R.string.clip_empty_detail, computer.inWords()), Modifier.padding(top = 6.dp), TextAlign.Center)
          }
        } else {
          Spacer(Modifier.height(12.dp))
        }
      }
    }
  }
}

/**
 * One thing that was copied. Its shade says which device it's from: darker for the computer,
 * lighter for this phone, with that device's drawing in small. [action] is the one thing that
 * can be done with it, at the side.
 */
@Composable
private fun Card(isFromComputer: Boolean, time: String, text: String, problem: String?, action: @Composable () -> Unit) {
  val look = LocalLook.current
  val shade = when {
    look.isDark -> if (isFromComputer) look.stripe else look.raised
    else -> if (isFromComputer) look.back else look.soft
  }
  val from = if (isFromComputer) stringResource(R.string.clip_from_computer, "") else stringResource(R.string.clip_from_phone)
  Row(
    Modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp)).background(shade).padding(start = 16.dp, end = 6.dp, top = 14.dp, bottom = 14.dp),
    Arrangement.spacedBy(8.dp),
    Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(if (isFromComputer) Drawings.Laptop else Drawings.Phone, from.trim(), Modifier.size(18.dp), look.accent)
        Text(time, color = look.text.copy(alpha = .7f), maxLines = 1, style = MaterialTheme.typography.bodySmall)
      }
      Text(text, Modifier.padding(top = 6.dp), maxLines = 5, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
      if (problem != null) Small(problem, Modifier.padding(top = 6.dp))
    }
    action()
  }
}

@Composable
private fun Small(text: String, modifier: Modifier = Modifier, align: TextAlign = TextAlign.Start) {
  Text(text, modifier, color = LocalLook.current.text.copy(alpha = .74f), style = MaterialTheme.typography.bodySmall, textAlign = align)
}

/** "Just now", or how long ago in the phone's own words. */
@Composable
private fun ago(time: Long, now: Long): String {
  if (now - time < DateUtils.MINUTE_IN_MILLIS) return stringResource(R.string.just_now)
  return DateUtils.getRelativeTimeSpanString(time, now, DateUtils.MINUTE_IN_MILLIS).toString()
}

/** The text on the clipboard, if it holds text. Android shows a note the first time each one is read. */
internal fun ClipboardManager.copied(context: Context): Copied? {
  val clip = runCatching { primaryClip }.getOrNull()?.takeIf { it.itemCount > 0 } ?: return null
  val text = clip.getItemAt(0).coerceToText(context)?.toString()?.takeIf { it.isNotBlank() } ?: return null
  // Password managers set this. Android knows the name from version 13 on, and older ones never set it.
  val isPrivate = clip.description.extras?.getBoolean("android.content.extra.IS_SENSITIVE", false) == true
  val isOurs = clip.description.label == context.getString(R.string.app_name)
  return Copied(text, isPrivate, clip.description.timestamp, isOurs)
}
