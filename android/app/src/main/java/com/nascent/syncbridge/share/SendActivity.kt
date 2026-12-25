package com.nascent.syncbridge.share

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.chosenIsDark

private const val STARTED_AT = "started_at"

/**
 * Sending from outside the app, without opening the app. "Share" in any other app leads here, and
 * so does "Send to Mac" on selected text. What was handed over goes straight to the computer, and
 * a small sheet over the other app shows it on its way. Then this closes by itself.
 */
class SendActivity : ComponentActivity() {
  private var startedAt = 0L

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    val bridge = (application as SyncBridgeApp).bridge
    val files = intent.sharedFiles(this)
    // Text that isn't a file, like a link, or what was selected in another app.
    val text = if (files.isEmpty()) intent.sharedText() ?: intent.selectedText() else null
    if (files.isEmpty() && text == null) {
      finish()
      return
    }
    // Not again when Android rebuilds the screen: it hands over the same intent then.
    startedAt = savedInstanceState?.getLong(STARTED_AT) ?: System.currentTimeMillis().also {
      if (text == null) bridge.send(files) else bridge.sendClip(text)
    }
    setContent { SyncbridgeTheme(chosenIsDark()) { SendSheet(bridge, startedAt, text, onClose = ::finish) } }
  }

  override fun onSaveInstanceState(outState: Bundle) {
    super.onSaveInstanceState(outState)
    outState.putLong(STARTED_AT, startedAt)
  }
}

/** What was selected in another app, when "Send to Mac" was picked from the little menu there. */
private fun Intent.selectedText(): String? {
  if (action != Intent.ACTION_PROCESS_TEXT) return null
  return getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString()?.takeIf { it.isNotBlank() }
}
