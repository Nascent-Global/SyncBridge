package com.nascent.syncbridge.files

import android.content.Context
import androidx.core.content.edit
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.link.Way
import com.nascent.syncbridge.link.mayAskByItself

private const val SEEN = "hints_seen"

/** One line under a file that has just moved, said once ever. */
enum class Hint {
  /** After the first file sent from inside the app: any other app can send too. */
  Share,

  /** After the first one that had to be answered: they can be taken without a question. */
  Take,

  /** After the first one that waited in a notification: the question can come up by itself. */
  Over,
}

/** Under which file it is, by its number. */
data class HintAt(val file: Long, val hint: Hint)

/**
 * The one hint that's due, the newest file's first. Nothing is explained that was said before, or
 * that's switched on already: [takesAll] and [asksOver] say so.
 */
internal fun hint(files: List<Transfer>, seen: Set<Hint>, takesAll: Boolean, asksOver: Boolean): HintAt? {
  for (file in files) {
    if (file.status != Status.Finished) continue
    val fitting = when {
      file.direction == Direction.ToComputer -> if (file.way == Way.Picked) listOf(Hint.Share) else emptyList()
      file.way == Way.AnsweredLater -> listOf(Hint.Over, Hint.Take)
      file.way == Way.Answered -> listOf(Hint.Take)
      else -> emptyList()
    }
    val due = fitting.firstOrNull { it !in seen && !(it == Hint.Take && takesAll) && !(it == Hint.Over && asksOver) }
    if (due != null) return HintAt(file.id, due)
  }
  return null
}

/** Remembers which hints were shown. */
class Hints(private val context: Context) {
  private val kept = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private val seen get() = kept.getStringSet(SEEN, null).orEmpty().let { names -> Hint.entries.filter { it.name in names }.toSet() }

  /** The one that's due now. From here on it counts as shown. */
  fun next(files: List<Transfer>, takesAll: Boolean): HintAt? {
    val before = seen
    val due = hint(files, before, takesAll, context.mayAskByItself()) ?: return null
    kept.edit { putStringSet(SEEN, (before + due.hint).map { it.name }.toSet()) }
    return due
  }
}
