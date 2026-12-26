package com.nascent.syncbridge.files

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.MediaStore
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Transfer
import java.util.Locale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Endings of files that put something on the phone when they're opened: apps, and certificates. */
private val INSTALLS = setOf(
  "apk", "apks", "apkm", "apkx", "xapk", "aab", "apex", "p12", "pfx", "cer", "crt", "der", "pem",
)

/** The same, by what Android calls the kind of file. */
private val INSTALLS_TYPE = setOf(
  "application/vnd.android.package-archive",
  "application/vnd.android.package-archive-set",
  "application/pkix-cert",
  "application/x-pkcs12",
  "application/x-pem-file",
  "application/x-x509-ca-cert",
  "application/x-x509-server-cert",
  "application/x-x509-user-cert",
)

/**
 * Whether opening this file would install something. SyncBridge never opens such a file: it came
 * from outside, and installing is for the person to start, from the folder it's in.
 */
fun installs(name: String, type: String? = null): Boolean {
  val ending = name.trimEnd { !it.isLetterOrDigit() }.substringAfterLast('.', "").lowercase(Locale.ROOT)
  return ending in INSTALLS || type?.substringBefore(';')?.trim()?.lowercase(Locale.ROOT) in INSTALLS_TYPE
}

/**
 * Opens a file from the computer in whatever app shows its kind, or for a folder, the place where
 * received files are. Only ever after a tap. Returns the string that says so when that didn't work.
 */
suspend fun open(context: Context, file: Transfer): Int? {
  if (file.files != null) return if (context.start(receivedFolder())) null else R.string.open_no_folder
  val address = file.saved ?: return R.string.open_gone
  val (name, type) = withContext(Dispatchers.IO) { runCatching { context.lookAt(address) }.getOrNull() } ?: return R.string.open_gone
  // Asked again here, of the file itself: the row only knew the name it was offered with.
  if (installs(name, type)) return R.string.open_installs
  // The other app may read this one file, and nothing else.
  val view = Intent(Intent.ACTION_VIEW).setDataAndType(address, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
  return if (context.start(view)) null else R.string.open_nothing
}

/** A saved file's name and kind, as Android keeps them. Null when it isn't there any more. */
private fun Context.lookAt(address: Uri): Pair<String, String>? {
  val columns = arrayOf(MediaStore.MediaColumns.DISPLAY_NAME, MediaStore.MediaColumns.MIME_TYPE)
  val found = contentResolver.query(address, columns, null, null, null)?.use { row ->
    if (row.moveToFirst()) row.getString(0).orEmpty() to (row.getString(1) ?: "application/octet-stream") else null
  }
  // The entry can outlive the file. Opening it for a moment settles that.
  return found?.takeIf { contentResolver.openFileDescriptor(address, "r")?.use { true } == true }
}

/** Download/SyncBridge, for the phone's own app for files. It's allowed to look there itself. */
private fun receivedFolder(): Intent {
  val place = DocumentsContract.buildDocumentUri("com.android.externalstorage.documents", "primary:${Environment.DIRECTORY_DOWNLOADS}/SyncBridge")
  return Intent(Intent.ACTION_VIEW).setDataAndType(place, DocumentsContract.Document.MIME_TYPE_DIR)
}

/** Whether an app took it. Android refuses when there's none, or when that app is closed to others. */
private fun Context.start(what: Intent) = runCatching { startActivity(what) }.isSuccess
