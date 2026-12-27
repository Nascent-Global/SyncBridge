package com.nascent.syncbridge.shots

import android.content.Context
import android.database.ContentObserver
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.MediaStore
import com.nascent.syncbridge.clipboard.previewOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** A screenshot to offer, with a small picture of it if one could be made. */
class NewShot(val address: Uri, val name: String, val size: Long, val preview: Bitmap?)

/** A new file is said several times over: as it's made, written and named. This waits for the last of it. */
private const val SETTLE = 500L

/** How long until it's looked at again, when a new one couldn't be opened yet, and how often. */
private const val AGAIN = 800L
private const val TIMES = 4

/** The shorter side of the picture on the notification, in points at least. */
private const val SIDE = 500

/**
 * Watches the chosen [folder] for as long as this runs, and hands each new screenshot to [offer].
 * [offers] remembers which were offered, also from the last time this ran.
 *
 * Nothing is asked over and over. Two things say that something may have changed: the open list of
 * the folder, which Android's file provider keeps an eye on for as long as it runs, and Android's
 * collection of pictures, which every phone adds a screenshot to. That one says so to any app, but
 * not what it was, and nothing about it is looked at. Either way it's only the chosen folder that's
 * then listed, so if one of the two stays silent the other is enough. The file provider always hands
 * over the whole list: it knows neither an order nor "only the newest".
 */
internal suspend fun watchForShots(context: Context, folder: Uri, offers: Offers, offer: (NewShot) -> Unit) {
  val shots = ShotsFolder.of(context)
  val resolver = context.contentResolver
  val changes = Channel<Unit>(Channel.CONFLATED)
  val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
    override fun onChange(selfChange: Boolean) {
      changes.trySend(Unit)
    }
  }
  var open = emptyList<ShotsFolder.Place>()
  fun close() {
    for (place in open) runCatching {
      place.list.unregisterContentObserver(observer)
      place.list.close()
    }
    open = emptyList()
  }

  /** Opened anew each time: the file provider may have gone meanwhile, and the lists with it. */
  fun list(): List<Shot> {
    close()
    open = shots.open(folder)
    for (place in open) runCatching { place.list.registerContentObserver(observer) }
    return open.flatMap(shots::shotsIn)
  }

  runCatching { resolver.registerContentObserver(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, true, observer) }
  try {
    val gap = Gap()
    gap.listed(SystemClock.elapsedRealtime())
    withContext(Dispatchers.IO) { list() }
    for (change in changes) {
      delay(SETTLE)
      // Any app can add pictures as fast as it likes. All that's said until then is one look.
      delay(gap.left(SystemClock.elapsedRealtime()))
      gap.listed(SystemClock.elapsedRealtime())
      // What came while it waited is in the list already.
      changes.tryReceive()
      val now = System.currentTimeMillis()
      val shot = withContext(Dispatchers.IO) { offers.next(list(), now) } ?: continue
      val address = shots.addressOf(folder, shot.id)
      var preview: Bitmap? = null
      for (time in 1..TIMES) {
        preview = withContext(Dispatchers.IO) { previewOf(ImageDecoder.createSource(resolver, address), SIDE) }
        if (preview != null) break
        delay(AGAIN)
      }
      offer(NewShot(address, shot.name, shot.size, preview))
    }
  } finally {
    resolver.unregisterContentObserver(observer)
    withContext(NonCancellable + Dispatchers.IO) { close() }
  }
}
