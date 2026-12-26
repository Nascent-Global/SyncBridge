package com.nascent.syncbridge.share

import android.app.PendingIntent
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.ViewModel
import com.nascent.syncbridge.R
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.clipboard.OnClipboard
import com.nascent.syncbridge.clipboard.look
import com.nascent.syncbridge.ui.show
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.chosenIsDark

/**
 * "Send what I copied", tapped on the quiet notification. It sends what this phone's clipboard
 * holds, and shows that in the same small sheet as sharing does.
 *
 * It's an activity of its own, and not exported, because starting it sends the clipboard without
 * asking anything: only SyncBridge itself may do that. [SendActivity] is open to every app, so it
 * must never learn to read the clipboard, whatever the intent says that started it.
 */
class SendCopiedActivity : ComponentActivity() {
  /** Outlives a rebuilt screen, but isn't written anywhere: it can be a password. */
  class Held : ViewModel() {
    var startedAt = 0L
    var found by mutableStateOf<OnClipboard?>(null)
  }

  private val held by viewModels<Held>()
  private val bridge get() = (application as SyncBridgeApp).bridge

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    // Android brings it back after the app was closed. That tap is over, and isn't repeated.
    if (savedInstanceState != null && held.found == null) {
      finish()
      return
    }
    show {
      SyncbridgeTheme(chosenIsDark()) {
        val computer = bridge.computer?.name ?: stringResource(R.string.your_computer)
        when (val found = held.found) {
          // The clipboard can't be read before this window is in front, a moment from now.
          null -> Unit
          is OnClipboard.Text -> SendSheet(bridge, held.startedAt, found.text, found.isPrivate, found.copiedAt, onClose = ::finish)
          OnClipboard.Nothing -> SendSheet(bridge, held.startedAt, null, refusal = stringResource(R.string.sheet_copied_nothing), onClose = ::finish)
          OnClipboard.NotText -> SendSheet(bridge, held.startedAt, null, refusal = stringResource(R.string.sheet_copied_not_text), onClose = ::finish)
          OnClipboard.FromComputer ->
            SendSheet(bridge, held.startedAt, null, refusal = stringResource(R.string.sheet_copied_theirs, computer), onClose = ::finish)
        }
      }
    }
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    // Once, for the one tap that opened it.
    if (!hasFocus || held.found != null || isFinishing) return
    held.startedAt = System.currentTimeMillis()
    val found = getSystemService(ClipboardManager::class.java).look(this)
    if (found is OnClipboard.Text) bridge.sendClip(found.text, found.copiedAt, found.isPrivate)
    held.found = found
  }

  companion object {
    /** What the button does. A sheet that's still open from before makes way for a new one. */
    fun tap(context: Context): PendingIntent {
      val open = Intent(context, SendCopiedActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
      return PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE)
    }
  }
}
