package com.nascent.syncbridge.link

import android.app.PendingIntent
import android.content.Intent
import android.os.SystemClock
import com.nascent.syncbridge.ui.isLongEnough

/** When the notification was posted that this belongs to, by the clock that only counts on. */
private const val POSTED = "posted"

/** The same notification can come a second time, and then it has the newer time. */
internal const val RENEWED = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT

/** Marks what a tap on a notification does with the time. Ask for it right when the notification is posted: that's when its second begins. */
internal fun Intent.postedNow(): Intent = putExtra(POSTED, SystemClock.elapsedRealtime())

/**
 * Whether the notification was there long enough to have been read. One can come up right under a
 * finger, and a yes that sends or opens something only counts after that. Without a time it wasn't.
 */
internal fun Intent.wasRead() = wasRead(getLongExtra(POSTED, -1), SystemClock.elapsedRealtime())

internal fun wasRead(posted: Long, now: Long) = isLongEnough(posted.takeIf { it >= 0 }, now)
