package com.nascent.syncbridge.shots

import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import androidx.core.net.toUri
import com.nascent.syncbridge.link.SETTINGS
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val FOLDER = "screenshots_folder"

/** Android's own name for the part of it that shows the phone's storage. */
private const val STORAGE = "com.android.externalstorage.documents"

/**
 * The one folder that someone chose in Android's file picker. Android lets this app read what's in
 * it, and nothing else, until it's given back. Nothing here is written to it.
 */
class ShotsFolder private constructor(private val context: Context) {
  private val kept = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private val resolver get() = context.contentResolver

  /** The folder, as Android's address for it. Null while none is chosen. */
  var tree by mutableStateOf(kept.getString(FOLDER, null)?.toUri())
    private set

  /** Where the picker should open: the folder this phone keeps its screenshots in, as far as that can be told. */
  val likely: Uri
    get() {
      val inCamera = File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DCIM), "Screenshots").isDirectory
      return DocumentsContract.buildDocumentUri(STORAGE, if (inCamera) "primary:DCIM/Screenshots" else "primary:Pictures/Screenshots")
    }

  /** Keeps the access that the picker just gave, for reading only, also after the phone restarts. The one before is given back. */
  fun choose(folder: Uri) {
    if (runCatching { resolver.takePersistableUriPermission(folder, Intent.FLAG_GRANT_READ_URI_PERMISSION) }.isFailure) return
    tree?.takeIf { it != folder }?.let(::giveBack)
    tree = folder
    kept.edit { putString(FOLDER, folder.toString()) }
  }

  fun remove() {
    tree?.let(::giveBack)
    tree = null
    kept.edit { remove(FOLDER) }
  }

  private fun giveBack(folder: Uri) {
    runCatching { resolver.releasePersistableUriPermission(folder, Intent.FLAG_GRANT_READ_URI_PERMISSION) }
  }

  suspend fun state(): Chosen {
    val folder = tree
    return chosen(folder != null, folder?.let { withContext(Dispatchers.IO) { nameOf(it) } })
  }

  private fun nameOf(folder: Uri): String? = runCatching {
    if (resolver.persistedUriPermissions.none { it.uri == folder && it.isReadPermission }) return null
    val itself = DocumentsContract.buildDocumentUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder))
    resolver.query(itself, arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
  }.getOrNull()

  /** A folder to look in: its name, and the list of what's in it. While that's open, Android tells when it changes. */
  internal class Place(val name: String, val list: Cursor)

  /**
   * Opens the lists to look through: the chosen folder's, and if that isn't the screenshots' own,
   * those of the ones right inside it that are. Close them after.
   */
  internal fun open(folder: Uri): List<Place> {
    val name = nameOf(folder) ?: return emptyList()
    val itself = Place(name, list(folder, DocumentsContract.getTreeDocumentId(folder)) ?: return emptyList())
    if (isScreenshotsFolder(name)) return listOf(itself)
    val inside = itself.list.rows { id, called, type, _, _ -> if (type == Document.MIME_TYPE_DIR && isScreenshotsFolder(called)) id to called else null }
    return listOf(itself) + inside.mapNotNull { (id, called) -> list(folder, id)?.let { Place(called, it) } }
  }

  private fun list(folder: Uri, id: String): Cursor? = runCatching {
    resolver.query(
      DocumentsContract.buildChildDocumentsUriUsingTree(folder, id),
      arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED),
      null, null, null,
    )
  }.getOrNull()

  /** The screenshots in there, and nothing about any other file. */
  internal fun shotsIn(place: Place): List<Shot> = place.list.rows { id, name, type, size, changedAt ->
    if (isScreenshot(place.name, name, type)) Shot(id, name, type, size, changedAt) else null
  }

  private fun <T : Any> Cursor.rows(what: (id: String, name: String, type: String?, size: Long, changedAt: Long) -> T?): List<T> = runCatching {
    buildList {
      moveToPosition(-1)
      while (moveToNext()) what(getString(0), getString(1).orEmpty(), getString(2), getLong(3), getLong(4))?.let(::add)
    }
  }.getOrDefault(emptyList())

  fun addressOf(folder: Uri, id: String): Uri = DocumentsContract.buildDocumentUriUsingTree(folder, id)

  companion object {
    @Volatile
    private var one: ShotsFolder? = null

    /** There's one for the whole app, so the service hears of what's chosen on the page. */
    fun of(context: Context) = one ?: synchronized(this) { one ?: ShotsFolder(context.applicationContext).also { one = it } }
  }
}
