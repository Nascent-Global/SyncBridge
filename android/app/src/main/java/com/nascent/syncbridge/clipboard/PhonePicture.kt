package com.nascent.syncbridge.clipboard

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalWindowInfo
import com.nascent.syncbridge.R
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Picture
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.share.canBeLentTo
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.nio.ByteBuffer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** The preview is this many points on its shorter side at least: 56 dp on a phone with a fine screen. */
private const val PREVIEW = 200

/**
 * A picture that this phone's clipboard holds. [picture] is what can be sent, and null when it's too
 * big for that. [from] is where another app keeps it, for sending it as a file.
 */
internal class PhonePicture(val from: Uri, val size: Long, val preview: Bitmap?, val picture: Picture?, val copiedAt: Long, val isPrivate: Boolean)

/** Which picture it is. The same one isn't read a second time. */
private data class Which(val from: Uri, val copiedAt: Long)

/** The last picture that was read, and only that one. It's kept while the app runs, never written anywhere. */
private object LastPicture {
  private val one = Dispatchers.IO.limitedParallelism(1)
  private var which: Which? = null
  private var held: PhonePicture? = null

  /** Sent as a file instead, so it isn't waiting any more. */
  var asFile by mutableStateOf<Which?>(null)

  suspend fun of(now: Which, isPrivate: Boolean, most: Long, context: Context): PhonePicture? = withContext(one) {
    if (which != now) {
      held = null
      held = runCatching { read(context, now, isPrivate, most) }.getOrNull()
      which = now
    }
    held
  }
}

/** The picture on the clipboard, if there's exactly one that another app lends. A path could point at this app's own files. */
private fun ClipboardManager.picture(context: Context): Pair<Which, Boolean>? {
  val clip: ClipData = runCatching { primaryClip }.getOrNull()?.takeIf { it.itemCount > 0 } ?: return null
  if (!clip.description.hasMimeType("image/*")) return null
  // SyncBridge put it there, so the computer has it already.
  if (clip.description.label == context.getString(R.string.app_name)) return null
  val from = clip.getItemAt(0).uri?.takeIf { it.canBeLentTo(context) } ?: return null
  return Which(from, clip.description.timestamp) to clip.description.isPrivate
}

/** At most this many bytes, however long it is. */
private fun InputStream.upTo(most: Long): ByteArray {
  val all = ByteArrayOutputStream()
  val part = ByteArray(64 * 1024)
  while (all.size() < most) {
    val count = read(part, 0, minOf(part.size.toLong(), most - all.size()).toInt())
    if (count < 0) break
    all.write(part, 0, count)
  }
  return all.toByteArray()
}

/** It says that it's larger than anything that's opened here. */
private class TooLarge : IOException()

/**
 * Opens a picture once, and only if its header says that it isn't too large: the decoder asks at
 * that moment, before it makes room for anything. The size and the picture come from the same
 * reading, so another app can't answer one thing first and another after. [side] is how many points
 * the shorter side needs at least, or null for all of them. Null when it can't be opened. It takes a
 * moment, so not on the main thread.
 */
private fun opened(from: ImageDecoder.Source, side: Int?): Bitmap? = runCatching {
  ImageDecoder.decodeBitmap(from) { decoder, about, _ ->
    val (wide, high) = about.size.width to about.size.height
    if (!mayOpen(wide, high)) throw TooLarge()
    decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
    if (side != null) decoder.setTargetSampleSize(shrinkBy(wide, high, side))
  }
}.getOrNull()

/** A small one to show. */
internal fun previewOf(from: ImageDecoder.Source, side: Int = PREVIEW): Bitmap? = opened(from, side)

/** The same for bytes that are here already. */
internal fun previewOf(bytes: ByteArray): Bitmap? = previewOf(ImageDecoder.createSource(ByteBuffer.wrap(bytes)))

private fun read(context: Context, which: Which, isPrivate: Boolean, most: Long): PhonePicture? {
  val resolver = context.contentResolver
  // One more than fits says that it's too big, without reading the rest.
  var bytes = resolver.openInputStream(which.from)?.use { it.upTo(most + 1) } ?: return null
  if (kindOf(bytes) == Kind.Other) bytes = asPng(bytes) ?: return null
  val isTooBig = bytes.size > most
  // One that's too large to open here has no preview, but it can go all the same.
  val preview = if (isPrivate) null else if (isTooBig) previewOf(ImageDecoder.createSource(resolver, which.from)) else previewOf(bytes)
  val size = if (!isTooBig) bytes.size.toLong() else resolver.openAssetFileDescriptor(which.from, "r")?.use { it.length }?.takeIf { it > most } ?: bytes.size.toLong()
  val picture = if (isTooBig) null else Picture(bytes, kindOf(bytes) == Kind.Png, preview, which.copiedAt)
  return PhonePicture(which.from, size, preview, picture, which.copiedAt, isPrivate)
}

/** The clipboard only takes PNG and JPEG. Null when it isn't a picture, or one that's too large to open whole. */
private fun asPng(bytes: ByteArray): ByteArray? {
  val whole = opened(ImageDecoder.createSource(ByteBuffer.wrap(bytes)), side = null) ?: return null
  return ByteArrayOutputStream().also { whole.compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()
}

/**
 * The picture this phone's clipboard holds right now. Android only says while the app is in front, so
 * it's looked at each time that begins, and whenever something is copied. It's read beside the main
 * thread, and only if [wants] it, by when it was copied.
 */
@Composable
internal fun rememberPhonePicture(bridge: Bridge, wants: (copiedAt: Long) -> Boolean = { true }): PhonePicture? {
  val context = LocalContext.current
  val clipboard = remember { context.getSystemService(ClipboardManager::class.java) }
  var held by remember { mutableStateOf<PhonePicture?>(null) }
  var changes by remember { mutableIntStateOf(0) }
  val isInFront = LocalWindowInfo.current.isWindowFocused
  val most = bridge.mostPictureBytes
  LaunchedEffect(isInFront, changes, most) {
    if (!isInFront || most <= 0) return@LaunchedEffect
    val now = clipboard.picture(context)?.takeIf { (which) -> wants(which.copiedAt) }
    if (now == null || held?.copiedAt != now.first.copiedAt) held = null
    if (now != null) held = LastPicture.of(now.first, now.second, most, context)
  }
  DisposableEffect(clipboard) {
    val listener = ClipboardManager.OnPrimaryClipChangedListener { changes++ }
    clipboard.addPrimaryClipChangedListener(listener)
    onDispose { clipboard.removePrimaryClipChangedListener(listener) }
  }
  return held?.takeIf { LastPicture.asFile != Which(it.from, it.copiedAt) }
}

/** Sends it the other way, as a file the computer is asked about. Its card goes: from here on it's in Files. */
internal fun Bridge.sendAsFile(picture: PhonePicture) {
  LastPicture.asFile = Which(picture.from, picture.copiedAt)
  send(listOf(picture.from))
}

/** Like for text: with sync on, a picture that was just copied goes up by itself while the app is in front. */
@Composable
internal fun SendPictureThatWasCopied(bridge: Bridge) {
  if (!bridge.syncsClipboard || !bridge.takesPictures) return
  val held = rememberPhonePicture(bridge) { it > bridge.copiedUpTo }
  LaunchedEffect(held, bridge.reach) {
    val picture = held?.picture ?: return@LaunchedEffect
    if (!held.isPrivate && bridge.reach == Reach.Here && bridge.pictureGoing == null && held.copiedAt > bridge.copiedUpTo) bridge.sendPicture(picture)
  }
}

/** How a picture that waits on this phone stands. */
internal enum class PictureCard { Waiting, Going, TooBig, NotTaken }

/** While the computer is away it isn't known what it takes, and nothing can be sent anyway. */
internal fun pictureCard(isGoing: Boolean, isTooBig: Boolean, isHere: Boolean, takesPictures: Boolean) = when {
  isGoing -> PictureCard.Going
  isTooBig -> PictureCard.TooBig
  isHere && !takesPictures -> PictureCard.NotTaken
  else -> PictureCard.Waiting
}
