package com.nascent.syncbridge.clipboard

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.nascent.syncbridge.link.Picture
import java.io.File
import java.io.IOException

/**
 * Whether a picture that the computer sent is what it was called, and fits. The engine only looked
 * at its first bytes. Whether it can be opened, and isn't too large for that, shows when its preview
 * is made: one that has none isn't taken either.
 */
internal fun mayTake(bytes: ByteArray, isPng: Boolean, most: Long) = bytes.size <= most && kindOf(bytes) == (if (isPng) Kind.Png else Kind.Jpeg)

/**
 * The one place other apps may be let into: a [folder] of its own, with the picture that's on this
 * phone's clipboard and nothing else. The name is made here, so nothing the computer sent is in it.
 * It's a new one each time, or an app that pasted the last one could show that again.
 */
internal class PictureShelf(private val folder: File) {
  /** Puts this one there, in the place of any other. */
  @Throws(IOException::class)
  fun put(bytes: ByteArray, isPng: Boolean, number: Long): File {
    clear()
    if (!folder.isDirectory && !folder.mkdirs()) throw IOException("There's no place for it")
    val file = File(folder, "picture-$number.${if (isPng) "png" else "jpg"}")
    try {
      file.writeBytes(bytes)
    } catch (error: IOException) {
      // No half of one stays.
      file.delete()
      throw error
    }
    return file
  }

  fun clear() {
    folder.listFiles()?.forEach { it.delete() }
  }
}

/**
 * The picture that's on its way to the computer. The engine says when it's there, or that it isn't,
 * but not how far it is. So whatever else can end it does so here, and it never stays on its way.
 */
internal class PictureTrip {
  var going by mutableStateOf<Picture?>(null)
    private set

  /** The last one that didn't make it, until something is sent again. */
  var failed by mutableStateOf<Picture?>(null)
    private set

  fun begins(picture: Picture) {
    going = picture
    failed = null
  }

  /** It's there. Also when that was given up already: what the computer has counts. */
  fun arrived(picture: Picture) {
    if (going === picture) going = null
    if (failed === picture) failed = null
  }

  /** It didn't make it, or nobody said anything for too long. Whether it was still on its way. */
  fun ended(picture: Picture): Boolean {
    if (going !== picture) return false
    going = null
    failed = picture
    return true
  }

  fun forget() {
    going = null
    failed = null
  }
}
