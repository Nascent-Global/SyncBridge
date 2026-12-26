package com.nascent.syncbridge.link

/** After a no, the computer answers with that same no for this long, and asks nobody. */
private const val NO_LASTS = 30_000L

/** It also only lets so many questions through in a minute. */
private const val MOST = 6
private const val A_MINUTE = 60_000L

/**
 * Knows when asking for the remote can work again, so that the button isn't offered before. The
 * engine doesn't say, so these are its own numbers (`NO_LASTS` and `MAX_QUESTIONS` in
 * `core/src/net/remote.rs`), counted from when each answer arrived. That's a little later than the
 * computer counts from, so this is never too early. [now] is in milliseconds.
 */
class RemoteQuestions(private val now: () -> Long) {
  private var refusedAt: Long? = null
  private val answeredAt = ArrayDeque<Long>()

  fun answered(isNo: Boolean) {
    refusedAt = if (isNo) now() else null
    answeredAt += now()
    if (answeredAt.size > MOST) answeredAt.removeFirst()
  }

  /** Whether the last answer was a no that still counts. */
  val isRefused get() = refusedAt?.let { now() - it < NO_LASTS } == true

  /** How long until a question gets through. 0 when it does now. */
  fun wait(): Long {
    val afterNo = refusedAt?.let { it + NO_LASTS } ?: 0
    val afterMany = if (answeredAt.size < MOST) 0 else answeredAt.first() + A_MINUTE
    return (maxOf(afterNo, afterMany) - now()).coerceAtLeast(0)
  }

  /** Another computer counts anew. */
  fun forget() {
    refusedAt = null
    answeredAt.clear()
  }
}
