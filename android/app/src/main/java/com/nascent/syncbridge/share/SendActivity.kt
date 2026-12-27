package com.nascent.syncbridge.share

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.enableEdgeToEdge
import androidx.compose.ui.res.stringResource
import com.nascent.syncbridge.R
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.engine.webAddress
import com.nascent.syncbridge.link.EngineBridge
import com.nascent.syncbridge.link.addressIn
import com.nascent.syncbridge.ui.show
import com.nascent.syncbridge.ui.theme.SyncbridgeTheme
import com.nascent.syncbridge.ui.theme.chosenIsDark

private const val STARTED_AT = "started_at"

/**
 * Sending from outside the app, without opening the app. "Share" in any other app leads here, and
 * so does "Send to Mac" on selected text. What was handed over goes straight to the computer, and
 * a small sheet over the other app shows it on its way. Then this closes by itself. "Open on my
 * computer" leads here too: then the computer asks its person whether the address may be opened.
 */
class SendActivity : ComponentActivity() {
  private var startedAt = 0L

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    enableEdgeToEdge()
    val bridge = (application as SyncBridgeApp).bridge
    // "Open on my computer" is a second name for this screen, and only takes a web address.
    if (intent.component?.className?.endsWith(".OpenOnComputer") == true) return openThere(bridge, savedInstanceState)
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
    show { SyncbridgeTheme(chosenIsDark()) { SendSheet(bridge, startedAt, text, onClose = ::finish) } }
  }

  private fun openThere(bridge: EngineBridge, saved: Bundle?) {
    val text = intent.sharedText() ?: return finish()
    val address = addressIn(text) { runCatching { webAddress(it) }.getOrNull() }
    startedAt = saved?.getLong(STARTED_AT) ?: System.currentTimeMillis().also { if (address != null) bridge.offerLink(address) }
    show {
      SyncbridgeTheme(chosenIsDark()) {
        if (address != null) OpenSheet(bridge, address, ::finish)
        else SendSheet(bridge, startedAt, null, refusal = stringResource(R.string.open_there_no_link), onClose = ::finish)
      }
    }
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
