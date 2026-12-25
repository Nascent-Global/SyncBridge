package com.nascent.syncbridge.share

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.content.IntentCompat
import com.nascent.syncbridge.R
import java.io.File

/** Notes older than this are thrown away. By then they've been sent, or given up on. */
private const val A_DAY = 24 * 60 * 60 * 1000L

/**
 * What another app handed over through "Share", as files that can be sent to the computer.
 * Text that isn't a file, like a link from the browser, becomes a small text file.
 */
fun Intent.sharedFiles(context: Context): List<Uri> {
  val files = when (action) {
    Intent.ACTION_SEND -> listOfNotNull(IntentCompat.getParcelableExtra(this, Intent.EXTRA_STREAM, Uri::class.java))
    Intent.ACTION_SEND_MULTIPLE -> IntentCompat.getParcelableArrayListExtra(this, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
    else -> return emptyList()
  }
  // Only what Android lends us. A path could point at this app's own private files.
  val lent = files.filter { it.scheme == "content" }
  if (lent.isNotEmpty()) return lent
  val text = getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()?.takeIf { it.isNotBlank() } ?: return emptyList()
  return listOfNotNull(runCatching { note(context, text, getStringExtra(Intent.EXTRA_SUBJECT)) }.getOrNull())
}

/** Writes [text] into a file of this app, named after its [title] if it has one. */
private fun note(context: Context, text: String, title: String?): Uri {
  val folder = File(context.cacheDir, "shared").apply { mkdirs() }
  val now = System.currentTimeMillis()
  folder.listFiles()?.filter { now - it.lastModified() > A_DAY }?.forEach { it.delete() }
  val name = title.orEmpty()
    .map { if (it.isLetterOrDigit() || it in " -_.,()") it else ' ' }
    .joinToString("")
    .trim(' ', '.')
    .take(60)
    .ifBlank { context.getString(R.string.shared_text) }
  val file = File(folder, "$name.txt")
  file.writeText(text)
  return Uri.fromFile(file)
}
