package com.nascent.syncbridge.clipboard

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.ui.PillButton
import com.nascent.syncbridge.ui.atStart
import com.nascent.syncbridge.ui.inWords
import com.nascent.syncbridge.ui.mix
import com.nascent.syncbridge.ui.theme.LocalLook

/** Where the slanted edge crosses the left side, as a share of the height. */
private const val EDGE = .53f

/** What this phone's clipboard holds. [isPrivate] means it was marked as a password or the like. */
private data class Copied(val text: String, val isPrivate: Boolean)

/**
 * Above the slanted edge: the last thing copied on the computer, to copy here with a tap. Below
 * it: what this phone has copied, to send up with a tap. Nothing lands on either clipboard by
 * itself.
 *
 * Android only lets an app read the clipboard while it's on screen and in front, so the lower
 * half is read here and nowhere else. [open] goes from 0 to 1 while the screen slides in.
 */
@Composable
fun ClipboardScreen(bridge: Bridge, reach: Reach, bottomRoom: Dp, open: () -> Float) {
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

  BoxWithConstraints(Modifier.fillMaxSize()) {
    val height = maxHeight
    val slant = maxWidth * .17f
    Canvas(Modifier.fillMaxSize()) {
      val here = open().coerceIn(0f, 1f)
      drawRect(look.front, alpha = (here * 1.5f).coerceAtMost(1f))
      val left = size.height * mix(1.12f, EDGE, open())
      val right = left - slant.toPx()
      val stripe = 7.dp.toPx()
      val ground = Path().apply {
        moveTo(0f, left)
        lineTo(size.width, right)
        lineTo(size.width, size.height)
        lineTo(0f, size.height)
        close()
      }
      drawPath(ground, look.back)
      val band = Path().apply {
        moveTo(0f, left - 2 * stripe)
        lineTo(size.width, right - 2 * stripe)
        lineTo(size.width, right - stripe)
        lineTo(0f, left - stripe)
        close()
      }
      drawPath(band, look.soft)
    }

    // Above: what was copied on the computer.
    Half(
      Modifier
        .fillMaxHeight(EDGE - .12f)
        .graphicsLayer {
          alpha = (open() * 2 - 1).coerceIn(0f, 1f)
          translationY = -60.dp.toPx() * (1 - open())
        }
        .statusBarsPadding()
        .padding(top = 78.dp),
    ) {
      val theirs = bridge.clip
      if (theirs == null) {
        Title(stringResource(R.string.clip_none_yet, computer.inWords()))
        Small(stringResource(R.string.clip_none_yet_detail, computer.inWords()), Modifier.padding(top = 8.dp))
      } else {
        Small(stringResource(R.string.clip_copied_on, computer.inWords()))
        Title(theirs, Modifier.padding(top = 10.dp))
        val isHere = mine?.text == theirs
        PillButton(
          stringResource(if (isHere) R.string.clip_copied_here else R.string.clip_copy_here),
          Modifier.padding(top = 20.dp),
          colour = if (isHere) look.soft else look.accent.takeUnless { look.isDark } ?: look.softText,
          textColour = if (isHere) look.softText else look.front,
        ) {
          clipboard.setPrimaryClip(ClipData.newPlainText(appName, theirs))
        }
      }
    }

    // Below: what was copied on this phone.
    Half(
      Modifier
        .fillMaxSize()
        .padding(top = height * EDGE + 28.dp)
        .graphicsLayer { translationY = size.height * 1.1f * (1 - open()) }
        .navigationBarsPadding()
        .padding(bottom = bottomRoom),
    ) {
      val copied = mine
      if (copied == null) {
        Title(stringResource(R.string.clip_nothing_here))
        Small(stringResource(R.string.clip_nothing_here_detail), Modifier.padding(top = 8.dp))
        return@Half
      }
      Small(stringResource(R.string.clip_on_this_phone))
      Title(if (copied.isPrivate) stringResource(R.string.clip_private) else copied.text, Modifier.padding(top = 10.dp))
      val problem = bridge.clipProblem
      when {
        reach == Reach.Away -> Small(stringResource(R.string.opens_up, computer.atStart()), Modifier.padding(top = 20.dp))
        // It's there already: it was sent, or it came from there.
        copied.text == bridge.sentClip || copied.text == bridge.clip ->
          Small(stringResource(R.string.clip_is_there, computer.inWords()), Modifier.padding(top = 20.dp))
        else -> {
          PillButton(
            stringResource(R.string.clip_send_up, computer.inWords()),
            Modifier.padding(top = 20.dp),
            colour = look.circle,
            textColour = look.softText,
          ) { bridge.sendClip(copied.text) }
          if (problem != null) Small(problem, Modifier.padding(top = 12.dp))
        }
      }
    }
  }
}

/** One half of the screen. It scrolls when large text doesn't fit. */
@Composable
private fun Half(modifier: Modifier, content: @Composable ColumnScope.() -> Unit) {
  Box(modifier.fillMaxWidth()) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 28.dp), content = content)
  }
}

@Composable
private fun Title(text: String, modifier: Modifier = Modifier) {
  Text(
    text,
    modifier.semantics { heading() },
    color = LocalLook.current.text,
    maxLines = 4,
    overflow = TextOverflow.Ellipsis,
    style = MaterialTheme.typography.headlineSmall,
  )
}

@Composable
private fun Small(text: String, modifier: Modifier = Modifier) {
  Text(text, modifier, color = LocalLook.current.text.copy(alpha = .74f), style = MaterialTheme.typography.bodyLarge)
}

/** The text on the clipboard, if it holds text. Android shows a note the first time each one is read. */
private fun ClipboardManager.copied(context: Context): Copied? {
  val clip = runCatching { primaryClip }.getOrNull()?.takeIf { it.itemCount > 0 } ?: return null
  val text = clip.getItemAt(0).coerceToText(context)?.toString()?.takeIf { it.isNotBlank() } ?: return null
  // Password managers set this. Android knows the name from version 13 on, and older ones never set it.
  val isPrivate = clip.description.extras?.getBoolean("android.content.extra.IS_SENSITIVE", false) == true
  return Copied(text, isPrivate)
}
