package com.nascent.syncbridge.link

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.text.format.Formatter
import com.nascent.syncbridge.MainActivity
import com.nascent.syncbridge.R

/** What the background service has to tell. Only things a notification shows are in here. */
data class Standing(
  val computer: Computer?,
  val reach: Reach,
  /** The file that's moving right now, if one is. */
  val moving: Transfer?,
  /** Files the computer wants to send, which nobody has answered yet. */
  val offers: List<Transfer>,
  /** Text copied on the computer that nobody has seen yet, because the app isn't on screen. */
  val clip: String? = null,
  /** Files from the computer that are here. */
  val saved: List<Transfer> = emptyList(),
  /** Whether to say so: they came without a question, and the app isn't on screen. */
  val tellsWhatWasSaved: Boolean = false,
)

/** The notifications: a quiet one while connected, and one for each file that's offered. */
class Notices(private val context: Context) {
  private val manager = context.getSystemService(NotificationManager::class.java)
  private var shown = emptySet<Long>()

  /** The files that were already here the last time. Null before the first look. */
  private var known: Set<Long>? = null

  /** The last text there was a notification about. It isn't offered a second time. */
  private var offeredClip: String? = null

  init {
    val link = NotificationChannel(LINK, context.getString(R.string.notice_link), NotificationManager.IMPORTANCE_LOW)
    link.description = context.getString(R.string.notice_link_detail)
    link.setShowBadge(false)
    val offers = NotificationChannel(OFFERS, context.getString(R.string.notice_offers), NotificationManager.IMPORTANCE_HIGH)
    offers.description = context.getString(R.string.notice_offers_detail)
    val clips = NotificationChannel(CLIPS, context.getString(R.string.notice_clips), NotificationManager.IMPORTANCE_DEFAULT)
    clips.description = context.getString(R.string.notice_clips_detail)
    manager.createNotificationChannels(listOf(link, offers, clips))
  }

  /** The quiet one. It says how things stand with the computer. */
  fun link(now: Standing): Notification {
    val words = when {
      now.moving?.direction == Direction.ToPhone -> context.getString(R.string.notice_receiving, now.moving.name)
      now.moving != null -> context.getString(R.string.notice_sending, now.moving.name)
      now.reach == Reach.Here -> context.getString(R.string.connected)
      now.reach == Reach.Reconnecting -> context.getString(R.string.reconnecting)
      else -> context.getString(R.string.notice_away)
    }
    return Notification.Builder(context, LINK)
      .setSmallIcon(R.drawable.ic_notice)
      .setContentTitle(now.computer?.name ?: context.getString(R.string.app_name))
      .setContentText(words)
      .setContentIntent(openApp())
      .setOngoing(true)
      .setShowWhen(false)
      .setOnlyAlertOnce(true)
      .setCategory(Notification.CATEGORY_SERVICE)
      .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
      .build()
  }

  /** Shows the offers that are open, and takes away the ones that aren't any more. */
  fun offers(now: Standing) {
    val open = now.offers.associateBy { it.id }
    for (gone in shown - open.keys) manager.cancel(OFFER, gone.toInt())
    for ((id, offer) in open) {
      if (id in shown) continue
      val size = Formatter.formatShortFileSize(context, offer.size)
      val from = context.getString(if (now.computer?.isMac == true) R.string.your_mac else R.string.your_computer)
      val words = when (val files = offer.files) {
        null -> context.getString(R.string.size_from, size, from)
        else -> context.resources.getQuantityString(R.plurals.files_size_from, files, files, size, from)
      }
      val notice = Notification.Builder(context, OFFERS)
        .setSmallIcon(R.drawable.ic_notice)
        .setContentTitle(offer.name)
        .setContentText(words)
        // A tap anywhere on it asks again in a small sheet, with buttons that are easier to hit.
        .setContentIntent(OfferActivity.tap(context))
        .setCategory(Notification.CATEGORY_MESSAGE)
        .setAutoCancel(true)
        .addAction(action(R.string.no_thanks, Answer.to(context, id, accept = false)))
        .addAction(action(R.string.take_it, Answer.to(context, id, accept = true)))
        .build()
      // Without permission to notify, the offer still waits in the app.
      runCatching { manager.notify(OFFER, id.toInt(), notice) }
    }
    shown = open.keys
  }

  /** Offers text that was copied on the computer, with a button that copies it here. */
  fun clip(now: Standing) {
    val text = now.clip
    if (text == null) {
      // The app is on screen, and shows it itself.
      manager.cancel(CLIP_ID)
      return
    }
    if (text == offeredClip) return
    offeredClip = text
    val from = context.getString(if (now.computer?.isMac == true) R.string.your_mac else R.string.your_computer)
    val notice = Notification.Builder(context, CLIPS)
      .setSmallIcon(R.drawable.ic_notice)
      .setContentTitle(context.getString(R.string.clip_copied_on, from))
      // A notification has room for a few lines. The rest is in the app.
      .setContentText(text.take(300))
      .setContentIntent(openApp())
      .setAutoCancel(true)
      .addAction(action(R.string.clip_copy_here, CopyHere.tap(context)))
      .build()
    runCatching { manager.notify(CLIP_ID, notice) }
  }

  /** Says that a file arrived, when nobody was asked about it and nobody was looking. */
  fun saved(now: Standing) {
    val before = known
    known = now.saved.map { it.id }.toSet()
    // What was here before this started watching is old news.
    if (before == null || !now.tellsWhatWasSaved) return
    for (file in now.saved.filter { it.id !in before }) {
      val notice = Notification.Builder(context, OFFERS)
        .setSmallIcon(R.drawable.ic_notice)
        .setContentTitle(file.name)
        .setContentText(context.getString(R.string.file_saved))
        .setContentIntent(openApp())
        .setAutoCancel(true)
        .build()
      runCatching { manager.notify(SAVED, file.id.toInt(), notice) }
    }
  }

  fun forgetOffers() {
    offers(Standing(null, Reach.Away, null, emptyList()))
    manager.cancel(CLIP_ID)
  }

  private fun action(label: Int, tap: PendingIntent) =
    Notification.Action.Builder(null, context.getString(label), tap).build()

  private fun openApp(): PendingIntent {
    val app = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    return PendingIntent.getActivity(context, 0, app, PendingIntent.FLAG_IMMUTABLE)
  }

  companion object {
    /** The number of the quiet notification. Offers use their file's number, under [OFFER]. */
    const val LINK_ID = 1
    const val CLIP_ID = 2
    private const val CLIPS = "clips"
    private const val LINK = "link"
    private const val OFFERS = "offers"
    private const val OFFER = "offer"
    private const val SAVED = "saved"
  }
}
