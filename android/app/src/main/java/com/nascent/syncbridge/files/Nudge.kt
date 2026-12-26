package com.nascent.syncbridge.files

import android.content.Context
import com.nascent.syncbridge.link.SETTINGS

private const val TIMES = "files_nudges"
private const val HAS_SENT = "files_has_sent"

/** After this many times, someone has seen it. */
private const val MOST = 3

/** Whether the front paper lifts once by itself, to show that it can be flicked. */
internal fun nudges(times: Int, hasSent: Boolean) = !hasSent && times < MOST

/** Whether a paper peeks out of the slot after that. */
internal fun peeks(times: Int) = times == 0

/** Remembers how often the papers showed what they do, and that a file was sent from here. After that they never do again. */
class Nudge(context: Context) {
  private val kept = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private val times get() = kept.getInt(TIMES, 0)

  val isDue get() = nudges(times, kept.getBoolean(HAS_SENT, false))
  val isFirst get() = peeks(times)

  fun shown() = kept.edit().putInt(TIMES, times + 1).apply()

  fun sent() = kept.edit().putBoolean(HAS_SENT, true).apply()
}
