package com.nascent.syncbridge.link

/** How long a notification has to be gone before it counts. Many apps take one away and post it anew for every update. */
internal const val GONE_AFTER = 2_000L

private const val MOST_REMEMBERED = 200

/**
 * Remembers which notifications were passed on to the computer, and decides when one of them is
 * really gone from this phone. It knows nothing of Android, so that a test can drive it.
 *
 * [later] runs something after so many milliseconds, and returns what stops it. [onGone] hears the
 * key of each notification that was passed on, and then stayed away for [GONE_AFTER].
 */
class PassedAlerts(private val later: (Long, () -> Unit) -> () -> Unit, private val onGone: (String) -> Unit) {
  /** What was last said under a key, and whether any of it reached the computer. */
  private class Said(val words: String, val isPassedOn: Boolean)

  /** The one that was said longest ago comes first. */
  private val said = LinkedHashMap<String, Said>()
  private val leaving = mutableMapOf<String, () -> Unit>()
  private var computer: String? = null

  /** What was passed on belongs to one computer. Another one never saw any of it. */
  fun belongTo(id: String?) {
    if (id != computer) forget()
    computer = id
  }

  /** It's on the phone, or on it again, whether or not it's passed on. So it isn't gone. */
  fun isHere(key: String) {
    leaving.remove(key)?.invoke()
  }

  /** Whether these words are new. Apps post the same one again when nothing a person can see has changed. */
  fun isNew(key: String, words: String) = said[key]?.words != words

  /** Whether the computer has this one, and it's still on the phone. */
  fun isPassedOn(key: String) = said[key]?.isPassedOn == true

  /** These words were on the phone, and [isPassedOn] says whether the computer got them. */
  fun say(key: String, words: String, isPassedOn: Boolean) {
    val before = said.remove(key)
    if (said.size >= MOST_REMEMBERED) said.remove(said.keys.first())
    said[key] = Said(words, isPassedOn || before?.isPassedOn == true)
  }

  /** It was taken off the phone. Unless it comes back soon, the computer should hear of it, if it ever had it. */
  fun remove(key: String) {
    if (said[key] == null) return
    isHere(key)
    leaving[key] = later(GONE_AFTER) {
      leaving.remove(key)
      if (said.remove(key)?.isPassedOn == true) onGone(key)
    }
  }

  /** It went for another reason than being read, so nothing is said about it. */
  fun drop(key: String) {
    isHere(key)
    said.remove(key)
  }

  /** Nobody is listening any more. What was waiting to be gone never is. */
  fun forget() {
    leaving.values.forEach { it() }
    leaving.clear()
    said.clear()
  }
}
