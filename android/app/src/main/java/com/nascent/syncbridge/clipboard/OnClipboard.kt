package com.nascent.syncbridge.clipboard

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.text.Html
import com.nascent.syncbridge.R

/** What one look at this phone's clipboard found, for someone who asked to send it. */
sealed interface OnClipboard {
  data object Nothing : OnClipboard

  /** A picture or a file, for instance. */
  data object NotText : OnClipboard

  /** SyncBridge put it there, so the computer has it already. */
  data object FromComputer : OnClipboard

  /** [isPrivate] means it was marked as a password or the like. It's sent, but never shown. */
  data class Text(val text: String, val isPrivate: Boolean, val copiedAt: Long) : OnClipboard
}

/** Decides what it is. [text] is null when there's something, but it isn't text. */
fun sortOut(isEmpty: Boolean, text: String?, isPrivate: Boolean, isOurs: Boolean, copiedAt: Long): OnClipboard = when {
  isEmpty -> OnClipboard.Nothing
  text == null -> OnClipboard.NotText
  text.isBlank() -> OnClipboard.Nothing
  isOurs -> OnClipboard.FromComputer
  else -> OnClipboard.Text(text, isPrivate, copiedAt)
}

/** Android only answers while a window of this app has the focus. Otherwise it says that there's nothing. */
fun ClipboardManager.look(context: Context): OnClipboard {
  val clip = runCatching { primaryClip }.getOrNull()?.takeIf { it.itemCount > 0 }
  val item = clip?.getItemAt(0)
  return sortOut(
    isEmpty = clip == null,
    // Only what is text already. An address of a file isn't opened to see what's in it.
    text = item?.words(),
    isPrivate = clip?.description?.isPrivate == true,
    isOurs = clip?.description?.label == context.getString(R.string.app_name),
    copiedAt = clip?.description?.timestamp ?: 0,
  )
}

/** Password managers set this. Android knows the name from version 13 on, and older ones never set it. */
internal val ClipDescription.isPrivate get() = extras?.getBoolean("android.content.extra.IS_SENSITIVE", false) == true

/**
 * The text of something that was copied, or null if it isn't text. For a copied file Android would
 * give the file's address instead, or even read out what's in it. Neither is what was copied.
 */
internal fun ClipData.Item.words(): String? =
  (text ?: htmlText?.let { Html.fromHtml(it, Html.FROM_HTML_MODE_COMPACT) } ?: uri?.takeIf { it.scheme == "http" || it.scheme == "https" })?.toString()
