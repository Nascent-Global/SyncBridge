package com.nascent.syncbridge.share

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.content.IntentCompat

/**
 * The files that another app handed over through "Share". Text that isn't a file comes with
 * [sharedText] instead.
 */
fun Intent.sharedFiles(context: Context): List<Uri> {
  val files = when (action) {
    Intent.ACTION_SEND -> listOfNotNull(IntentCompat.getParcelableExtra(this, Intent.EXTRA_STREAM, Uri::class.java))
    Intent.ACTION_SEND_MULTIPLE -> IntentCompat.getParcelableArrayListExtra(this, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
    else -> return emptyList()
  }
  // Only what Android lends us. A path could point at this app's own private files, and some
  // addresses at files that only this app may read.
  return files.filter { it.canBeLentTo(context) }
}

/** Text that another app handed over through "Share", like a link from the browser. */
fun Intent.sharedText(): String? {
  if (action != Intent.ACTION_SEND) return null
  return getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()?.takeIf { it.isNotBlank() }
}
