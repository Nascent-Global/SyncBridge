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
import com.nascent.syncbridge.share.SendCopiedActivity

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
  /** The computer would like this phone's alerts, and the app isn't on screen to ask. */
  val asksAboutAlerts: Boolean = false,
  /** Whether the phone lets the app read notifications. Without that, a yes opens Android's page. */
  val canReadAlerts: Boolean = false,
)

/**
 * The notifications: a quiet one while connected, one for each question from the computer, and quiet
 * ones for text that was copied on the computer and for files that were saved without a question.
 */
class Notices(private val context: Context) {
  private val manager = context.getSystemService(NotificationManager::class.java)
  private var shown = emptySet<Long>()

  /** The files that were already here the last time. Null before the first look. */
  private var known: Set<Long>? = null

  /** The last text there was a notification about. It isn't offered a second time. */
  private var offeredClip: String? = null

  /** What the quiet one last said. */
  private var said: List<Any?>? = null

  /** Whether the question about alerts is up. */
  private var isAskingAboutAlerts = false

  /** The files that the notification about saved ones counts. */
  private var told = emptyList<Transfer>()

  init {
    val link = NotificationChannel(LINK, context.getString(R.string.notice_link), NotificationManager.IMPORTANCE_LOW)
    link.description = context.getString(R.string.notice_link_detail)
    link.setShowBadge(false)
    val offers = NotificationChannel(OFFERS, context.getString(R.string.notice_offers), NotificationManager.IMPORTANCE_HIGH)
    offers.description = context.getString(R.string.notice_offers_detail)
    // Quiet, both of them: text is copied all day, and a file that needed no question needs no sound.
    val clips = NotificationChannel(CLIPS, context.getString(R.string.notice_clips), NotificationManager.IMPORTANCE_LOW)
    clips.description = context.getString(R.string.notice_clips_detail)
    val saved = NotificationChannel(SAVED_FILES, context.getString(R.string.notice_saved), NotificationManager.IMPORTANCE_LOW)
    saved.description = context.getString(R.string.notice_saved_detail)
    manager.createNotificationChannels(listOf(link, offers, clips, saved))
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
      .setDeleteIntent(putAway())
      .setCategory(Notification.CATEGORY_SERVICE)
      .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
      .apply { if (now.reach == Reach.Here) addAction(sendCopied()) }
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

  /** Asks whether this phone's alerts may show on the computer, the way a file's question does. */
  fun alerts(now: Standing) {
    if (now.asksAboutAlerts == isAskingAboutAlerts) return
    isAskingAboutAlerts = now.asksAboutAlerts
    if (!isAskingAboutAlerts) {
      manager.cancel(ALERTS_ID)
      return
    }
    val name = now.computer?.name.orEmpty()
    // Whoever holds the phone while it's locked may not decide this.
    val allow = Notification.Action.Builder(null, context.getString(R.string.allow), OfferActivity.allowAlerts(context))
      .setAuthenticationRequired(true)
      .build()
    val notice = Notification.Builder(context, OFFERS)
      .setSmallIcon(R.drawable.ic_notice)
      .setContentTitle(context.getString(R.string.alerts_asked, name))
      // "Allow" may open Android's page, and then this says so before it does.
      .setContentText(context.getString(if (now.canReadAlerts) R.string.alerts_teach else R.string.perm_read_why, name))
      .setStyle(Notification.BigTextStyle())
      .setContentIntent(OfferActivity.tap(context))
      .setCategory(Notification.CATEGORY_MESSAGE)
      .setAutoCancel(true)
      .addAction(action(R.string.no_thanks, Answer.noAlerts(context)))
      .addAction(allow)
      .build()
    runCatching { manager.notify(ALERTS_ID, notice) }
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
    val fresh = now.saved.filter { it.id !in before }
    if (fresh.isEmpty()) return
    // One notification for all of them, not one each. It counts on for as long as it's there:
    // once it was tapped or swiped away, the next file starts a new one.
    val isStillThere = runCatching { manager.activeNotifications.any { it.tag == SAVED && it.id == SAVED_ID } }.getOrDefault(false)
    told = fresh + if (isStillThere) told else emptyList()
    val only = told.singleOrNull()
    // A folder counts as the files in it.
    val count = told.sumOf { it.files ?: 1 }
    val notice = Notification.Builder(context, SAVED_FILES)
      .setSmallIcon(R.drawable.ic_notice)
      .setContentTitle(only?.name ?: context.resources.getQuantityString(R.plurals.notice_saved_count, count, count))
      .setContentText(if (only != null) context.getString(R.string.file_saved) else told.joinToString { it.name })
      .setContentIntent(openApp())
      .setAutoCancel(true)
      .build()
    runCatching { manager.notify(SAVED, SAVED_ID, notice) }
  }

  /** Says once, and quietly, that the computer called [name] disconnected this phone. */
  fun left(name: String) {
    val notice = Notification.Builder(context, LINK)
      .setSmallIcon(R.drawable.ic_notice)
      .setContentTitle(context.getString(R.string.left, name))
      .setContentText(context.getString(R.string.left_detail))
      .setContentIntent(openApp())
      .setAutoCancel(true)
      .build()
    runCatching { manager.notify(LEFT_ID, notice) }
  }

  fun forgetOffers() {
    val nothing = Standing(null, Reach.Away, null, emptyList())
    offers(nothing)
    alerts(nothing)
    manager.cancel(CLIP_ID)
  }

  private fun action(label: Int, tap: PendingIntent) =
    Notification.Action.Builder(null, context.getString(label), tap).build()

  /** It opens a small sheet, because Android only lets a window in front read the clipboard. The phone has to be unlocked for it. */
  private fun sendCopied() =
    Notification.Action.Builder(null, context.getString(R.string.notice_send_copied), SendCopiedActivity.tap(context))
      .setAuthenticationRequired(true)
      .build()

  /** Changes what the quiet one says, if it says something else by now. [evenIfSame] shows it again after it was put away. */
  fun update(now: Standing, evenIfSame: Boolean = false) {
    val says = listOf(now.computer?.name, now.reach, now.moving?.id)
    if (says == said && !evenIfSame) return
    said = says
    runCatching { manager.notify(LINK_ID, link(now)) }
  }

  /** Tells [LinkService] that it was swiped away. */
  private fun putAway() =
    PendingIntent.getBroadcast(context, 0, Intent(PUT_AWAY).setPackage(context.packageName), PendingIntent.FLAG_IMMUTABLE)

  private fun openApp(): PendingIntent {
    val app = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    return PendingIntent.getActivity(context, 0, app, PendingIntent.FLAG_IMMUTABLE)
  }

  companion object {
    /** The number of the quiet notification. Offers use their file's number, under [OFFER]. */
    const val LINK_ID = 1

    /** The quiet notification was swiped away. */
    const val PUT_AWAY = "com.nascent.syncbridge.PUT_AWAY"
    const val CLIP_ID = 2

    /** Says that the computer disconnected. It stays when the app starts anew, because it's still true. */
    private const val LEFT_ID = 3

    /** The question about this phone's alerts. */
    private const val ALERTS_ID = 4

    /** The one notification about saved files, under [SAVED]. */
    private const val SAVED_ID = 0
    private const val LINK = "link"
    private const val OFFERS = "offers"

    // Android never lets an app make a channel quieter than it was made. So these two have names
    // of their own, and the loud one that copied text used to have is taken away.
    private const val CLIPS = "copied"
    private const val SAVED_FILES = "saved"
    private const val OLD_CLIPS = "clips"
    private const val OFFER = "offer"
    private const val SAVED = "saved"

    /** It was read in the app, or there's a computer again. */
    fun forgetLeft(context: Context) = context.getSystemService(NotificationManager::class.java).cancel(LEFT_ID)

    /**
     * Tidies up after an earlier run of the app, when this one starts: takes away its questions
     * about files, its copied text and its notes about saved files. What they were about is gone
     * with that run, so a tap on them could do nothing any more. The quiet notification that keeps
     * the app running is never touched.
     */
    fun forgetLeftovers(context: Context) {
      val manager = context.getSystemService(NotificationManager::class.java)
      runCatching { manager.deleteNotificationChannel(OLD_CLIPS) }
      runCatching {
        for (old in manager.activeNotifications) {
          val isLeftover = when (old.tag) {
            OFFER, SAVED -> true
            null -> old.id == CLIP_ID || old.id == ALERTS_ID
            else -> false
          }
          if (isLeftover) manager.cancel(old.tag, old.id)
        }
      }
    }
  }
}
