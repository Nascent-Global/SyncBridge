package com.nascent.syncbridge.clipboard

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.text.format.DateUtils
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import com.nascent.syncbridge.R
import com.nascent.syncbridge.files.short
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.AwayNote
import com.nascent.syncbridge.ui.ComputerChip
import com.nascent.syncbridge.ui.Drawings
import com.nascent.syncbridge.ui.Handset
import com.nascent.syncbridge.ui.Icons
import com.nascent.syncbridge.ui.LAPTOP_HEIGHT
import com.nascent.syncbridge.ui.LAPTOP_WIDTH
import com.nascent.syncbridge.ui.Laptop
import com.nascent.syncbridge.ui.Motion
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.RoundButton
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.isTextLarge
import com.nascent.syncbridge.ui.theme.LocalLook
import com.nascent.syncbridge.ui.theme.isMaterial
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
  SendPictureThatWasCopied(bridge)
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
 * What this phone's clipboard holds right now. Android only lets an app read it while it's on
 * screen and in front, so it's read again each time that begins, and whenever something is copied.
 */
@Composable
internal fun rememberCopied(): Copied? {
  val context = LocalContext.current
  val clipboard = remember { context.getSystemService(ClipboardManager::class.java) }
  var held by remember { mutableStateOf<Copied?>(null) }
  val isInFront = LocalWindowInfo.current.isWindowFocused
  LaunchedEffect(isInFront) { if (isInFront) held = clipboard.copied(context) }
  DisposableEffect(clipboard) {
    val listener = ClipboardManager.OnPrimaryClipChangedListener { held = clipboard.copied(context) }
    clipboard.addPrimaryClipChangedListener(listener)
    onDispose { clipboard.removePrimaryClipChangedListener(listener) }
  }
  return held
}

/** Whether the computer has this text already: it came from there, or it went there. */
internal fun Bridge.has(copied: Copied) = copied.isOurs || clips.any { it.text == copied.text }

/**
 * Everything that was copied lately, on either device, as one list of cards. Darker cards are
 * from the computer and have a copy icon, and "Open" when they're a web address. Lighter ones are
 * from this phone and have a send icon. Sync and clearing the list are two icons in the top row.
 * While the computer is away, a card on top says that nothing can be sent.
 */
@Composable
fun ClipboardScreen(bridge: Bridge, reach: Reach, onSettings: () -> Unit) {
  val look = LocalLook.current
  val context = LocalContext.current
  val clipboard = remember { context.getSystemService(ClipboardManager::class.java) }
  val computer = bridge.computer
  val appName = stringResource(R.string.app_name)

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
  val waiting = rememberCopied()?.takeUnless { bridge.has(it) }
  // A picture that went up is in the list, and doesn't wait any more.
  val picture = rememberPhonePicture(bridge)?.takeUnless { held -> clips.any { !it.isFromComputer && it.picture != null && it.picture.copiedAt == held.copiedAt } }
  val send = stringResource(R.string.clip_send, computer.inWords())
  val canSend = reach != Reach.Away
  val material = isMaterial

  Column(Modifier.fillMaxSize()) {
    ComputerChip(bridge, reach, onSettings) {
      val isOn = bridge.syncsClipboard
      val sync = stringResource(R.string.clip_sync)
      if (material) {
        MaterialTools(isOn, sync, clips.isNotEmpty(), bridge::syncClipboard, bridge::clearClips)
        return@ComputerChip
      }
      Box(
        Modifier
          .size(48.dp)
          .clip(CircleShape)
          .toggleable(isOn, role = Role.Switch, onValueChange = bridge::syncClipboard)
          .semantics { contentDescription = sync }
          .padding(4.dp)
          .background(if (isOn) look.accent else Color.Transparent, CircleShape)
          .border(1.5.dp, if (isOn) Color.Transparent else look.off, CircleShape),
        Alignment.Center,
      ) {
        Icon(Icons.Sync, null, Modifier.size(20.dp), if (isOn) look.front else look.quiet)
      }
      RoundButton(Icons.Trash, stringResource(R.string.clip_clear), 48.dp, Color.Transparent, look.text, iconSize = 21.dp, isOn = clips.isNotEmpty()) {
        bridge.clearClips()
      }
    }
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = if (material) 16.dp else 24.dp), verticalArrangement = Arrangement.spacedBy(if (material) 8.dp else 10.dp)) {
      item { Spacer(Modifier.height(2.dp)) }
      if (!canSend) item(key = "away") { AwayNote(bridge, Modifier.animateItem(Motion.fade, null, Motion.fade)) }
      if (waiting != null) {
        item(key = "waiting") {
          Card(null, stringResource(R.string.clip_not_sent), if (waiting.isPrivate) stringResource(R.string.clip_private) else waiting.text, bridge.clipProblem.takeIf { bridge.pictureFailed == null }) {
            Send(send, canSend) {
              bridge.sendClip(waiting.text, waiting.copiedAt, waiting.isPrivate)
            }
          }
        }
      }
      if (picture != null) {
        item(key = "picture") {
          val state = pictureCard(picture.picture != null && bridge.pictureGoing === picture.picture, picture.picture == null, reach == Reach.Here && bridge.saidWhatItCan, bridge.takesPictures)
          val isGoing = state == PictureCard.Going
          val problem = when (state) {
            PictureCard.TooBig -> stringResource(R.string.clip_too_big, (bridge.mostPictureBytes / (1024 * 1024)).toInt())
            PictureCard.NotTaken -> stringResource(R.string.clip_no_pictures, computer?.name ?: computer.inWords())
            else -> bridge.clipProblem.takeIf { picture.picture != null && bridge.pictureFailed === picture.picture }
          }
          val asFile: (@Composable () -> Unit)? = if (state != PictureCard.TooBig && state != PictureCard.NotTaken) null else {
            {
              PillButton(stringResource(R.string.clip_as_file), Modifier.padding(top = 10.dp), height = 48.dp, side = 20.dp, isOn = canSend) { bridge.sendAsFile(picture) }
            }
          }
          Card(
            null,
            stringResource(if (isGoing) R.string.clip_from_phone else R.string.clip_not_sent),
            null,
            problem,
            inside = { PictureInside(picture.preview, if (isGoing) stringResource(R.string.sheet_sending_text) else short(picture.size), picture.isPrivate) },
            below = asFile,
          ) {
            if (state == PictureCard.Waiting) {
              Send(send, canSend) {
                picture.picture?.let { bridge.sendPicture(it, picture.isPrivate) }
              }
            }
          }
        }
      }
      items(clips, key = { it.id }) { clip ->
        var problem by remember { mutableStateOf<String?>(null) }
        val from = if (clip.isFromComputer) computer?.name ?: computer.inWords() else null
        val sent = clip.picture
        if (sent != null) {
          val isGoing = bridge.pictureGoing === sent
          Card(from, ago(clip.time, now), null, bridge.clipProblem.takeIf { bridge.pictureFailed === sent }, inside = {
            PictureInside(sent.preview, if (isGoing) stringResource(R.string.sheet_sending_text) else short(sent.size), clip.isPrivate)
          }) {
            if (clip.isFromComputer) {
              Copy { bridge.copyPicture(sent) }
            } else if (!isGoing) {
              Send(send, canSend && (reach != Reach.Here || bridge.takesPictures)) {
                bridge.sendPicture(sent, clip.isPrivate)
              }
            }
          }
          return@items
        }
        val address = if (clip.isFromComputer) remember(clip.text) { webAddressIn(clip.text) } else null
        val noApp = stringResource(R.string.open_link_nothing)
        val open: (@Composable () -> Unit)? = address?.let { to -> { Open { problem = if (context.browse(to)) null else noApp } } }
        // In Material "Open" stands under the words, and beside the copy icon otherwise.
        Card(from, ago(clip.time, now), if (clip.isPrivate) stringResource(R.string.clip_private) else clip.text, problem, below = open.takeIf { material }) {
          if (clip.isFromComputer) {
            if (!material) open?.invoke()
            Copy {
              clipboard.setPrimaryClip(ClipData.newPlainText(appName, clip.text))
            }
          } else {
            Send(send, canSend) {
              bridge.sendClip(clip.text, isPrivate = clip.isPrivate)
            }
          }
        }
      }
      item {
        if (clips.isEmpty() && waiting == null && picture == null) {
          Column(Modifier.fillMaxWidth().padding(top = 40.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Between()
            Text(stringResource(R.string.clip_empty), Modifier.padding(top = 28.dp), style = MaterialTheme.typography.headlineSmall, textAlign = TextAlign.Center)
            // What the entry over selected text is called on this phone.
            val entry = stringResource(if (computer?.isMac == true) R.string.send_to_mac else R.string.send_to_computer)
            Small(stringResource(R.string.clip_empty_detail, entry), Modifier.padding(top = 6.dp), TextAlign.Center)
          }
        } else {
          Spacer(Modifier.height(12.dp))
        }
      }
    }
  }
}

/** Opens the web address on a card from the computer. */
@Composable
private fun Open(onClick: () -> Unit) {
  val material = isMaterial
  Box(
    Modifier.offset(x = if (material) (-12).dp else 0.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onClick).heightIn(min = 48.dp).padding(horizontal = 12.dp),
    Alignment.Center,
  ) {
    if (material) {
      Text(stringResource(R.string.open), style = MaterialTheme.typography.labelLarge)
    } else {
      Text(stringResource(R.string.open), color = LocalLook.current.accent, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
    }
  }
}

/** Sends what's on a card to the computer. While it isn't [isOn] it can't be pressed, and a screen reader says so. */
@Composable
private fun Send(label: String, isOn: Boolean, onClick: () -> Unit) {
  if (isMaterial) MaterialSend(label, isOn, onClick)
  else RoundButton(Icons.Send, label, 48.dp, Color.Transparent, LocalLook.current.accent, iconSize = 21.dp, isOn = isOn, onClick = onClick)
}

/** Copies what's on a card from the computer onto this phone. */
@Composable
private fun Copy(onClick: () -> Unit) {
  val label = stringResource(R.string.clip_copy)
  if (isMaterial) MaterialCopy(label, onClick)
  else RoundButton(Icons.Copy, label, 48.dp, Color.Transparent, LocalLook.current.accent, iconSize = 21.dp, onClick = onClick)
}

/** The two devices with a note between them, for as long as nothing was copied. A screen reader has the words under it. */
@Composable
private fun Between() {
  val look = LocalLook.current
  if (isMaterial) return MaterialBetween()
  Row(Modifier.clearAndSetSemantics {}, Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
    Laptop(Modifier.size(132.dp, (132f * LAPTOP_HEIGHT / LAPTOP_WIDTH).dp))
    Column(Modifier.background(look.soft, RoundedCornerShape(10.dp)).padding(10.dp, 12.dp), Arrangement.spacedBy(6.dp)) {
      for (width in listOf(30, 30, 18)) Box(Modifier.size(width.dp, 4.dp).background(look.accent.copy(alpha = .45f), CircleShape))
    }
    Handset(92.dp)
  }
}

/**
 * One thing that was copied. Its shade says which device it's from: darker for [computer], by its
 * name, and lighter for this phone, with that device's drawing in small. [actions] is what can be
 * done with it, at the side, or below it when the text is large.
 */
@Composable
private fun Card(
  computer: String?,
  time: String,
  text: String?,
  problem: String?,
  /** What's shown instead of [text]. */
  inside: (@Composable () -> Unit)? = null,
  /** What can be done about the [problem]. */
  below: (@Composable () -> Unit)? = null,
  actions: @Composable () -> Unit,
) {
  val look = LocalLook.current
  if (isMaterial) return MaterialCard(computer, time, text, problem, inside, below, actions)
  val from = if (computer != null) stringResource(R.string.clip_from_computer, computer) else stringResource(R.string.clip_from_phone)
  val words = @Composable {
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
      Icon(if (computer != null) Drawings.Laptop else Drawings.Phone, from, Modifier.size(18.dp), look.accent)
      Text(time, color = look.quiet, style = MaterialTheme.typography.bodySmall)
    }
    inside?.invoke()
    if (text != null) Text(text, Modifier.padding(top = 6.dp), maxLines = 5, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
    if (problem != null) Small(problem, Modifier.padding(top = 6.dp).semantics { liveRegion = LiveRegionMode.Polite })
    below?.invoke()
  }
  val card = Modifier
    .fillMaxWidth()
    .clip(RoundedCornerShape(22.dp))
    .background(if (computer != null) look.fromComputer else look.fromPhone)
    .padding(start = 16.dp, end = 6.dp, top = 12.dp, bottom = 12.dp)
  if (isTextLarge(1.6f)) {
    Column(card) {
      Column(Modifier.padding(end = 10.dp)) { words() }
      Row(Modifier.fillMaxWidth(), Arrangement.End) { actions() }
    }
  } else {
    Row(card, verticalAlignment = Alignment.CenterVertically) {
      Column(Modifier.weight(1f)) { words() }
      actions()
    }
  }
}

/** Opens a web address in the phone's browser. Whether there was one. */
private fun Context.browse(address: String) =
  runCatching { startActivity(Intent(Intent.ACTION_VIEW, address.toUri()).addCategory(Intent.CATEGORY_BROWSABLE)) }.isSuccess

@Composable
private fun Small(text: String, modifier: Modifier = Modifier, align: TextAlign = TextAlign.Start) {
  Text(text, modifier, color = LocalLook.current.quiet, style = MaterialTheme.typography.bodySmall, textAlign = align)
}

/** A picture on its card: small enough to tell which one it is, the word, and how large it is. One that's private isn't shown. */
@Composable
private fun PictureInside(preview: Bitmap?, detail: String, isPrivate: Boolean) {
  val look = LocalLook.current
  Row(Modifier.padding(top = 8.dp), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
    val room = Modifier.size(56.dp).clip(RoundedCornerShape(12.dp))
    if (preview != null && !isPrivate) {
      Image(remember(preview) { preview.asImageBitmap() }, null, room, contentScale = ContentScale.Crop)
    } else {
      Box(room.background(look.soft), Alignment.Center) { Icon(Drawings.Image, null, Modifier.size(28.dp), look.accent) }
    }
    Column(Modifier.weight(1f)) {
      Text(stringResource(if (isPrivate) R.string.clip_private else R.string.clip_picture), fontWeight = FontWeight.Medium, style = MaterialTheme.typography.labelLarge)
      Small(detail)
    }
  }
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
  val text = clip.getItemAt(0).words()?.takeIf { it.isNotBlank() } ?: return null
  val isOurs = clip.description.label == context.getString(R.string.app_name)
  return Copied(text, clip.description.isPrivate, clip.description.timestamp, isOurs)
}
