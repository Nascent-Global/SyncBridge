package com.nascent.syncbridge.link

/**
 * How many computers' choices are kept. A phone belongs to one at a time, so this is for going back
 * and forth between a few, like one at home and one at work. More would only be a list of computers
 * that nobody uses any more.
 */
internal const val MOST_KNOWN = 5

/** Everything someone chose about one computer. Only the choices: nothing that was sent, said or saved. */
internal data class Choices(
  /** Whether this phone stays connected to it while the app is closed. Null only without a computer. */
  val byItself: Boolean?,
  val takesWithoutAsking: Boolean,
  val showsAlerts: Boolean,
  val onlyLocked: Boolean,
  /** The apps whose alerts it doesn't get, by package name. */
  val quiet: Set<String>,
  val syncsClipboard: Boolean,
  /** Whether it may ring this phone. */
  val mayRing: Boolean = true,
) {
  /**
   * What a computer starts with that was never here before: everything is on. The phone stays
   * connected to it, takes its files without asking, shows it its alerts and lets it ring. Alerts
   * only leave once the phone lets the app read them, and only while it's locked. What was
   * forbidden stays so: apps that were told to keep quiet do, and a clipboard that wasn't synced isn't.
   */
  fun forAnother() = copy(byItself = true, takesWithoutAsking = true, showsAlerts = true, onlyLocked = true, mayRing = true)

  /**
   * Without a computer nothing is on that would do something: no files are taken, no alerts go, and
   * there's nothing to stay connected to. So what one computer was allowed never counts in the
   * moment before the next one's own start is set. Ringing gives nothing away, and stays as it starts.
   */
  fun forNobody() = copy(byItself = null, takesWithoutAsking = false, showsAlerts = false, onlyLocked = true, mayRing = true)

  /**
   * What a choice from before everything was on from the start becomes, once: files are taken
   * without asking, and the phone stays connected unless someone chose "Only while SyncBridge is
   * open". Nothing else changes, so what was switched off stays off.
   */
  fun turnedOn() = copy(byItself = byItself ?: true, takesWithoutAsking = true)
}

/** The choices for each computer, by the fingerprint that pairing proved, the last one first. */
internal class Known(val all: List<Pair<String, Choices>> = emptyList()) {
  /** Also remembers [choices] for the computer with this [fingerprint], in the place of what it had. */
  fun with(fingerprint: String, choices: Choices) =
    Known((listOf(fingerprint to choices) + all.filter { it.first != fingerprint }).take(MOST_KNOWN))

  /** Whether the computer with this [fingerprint] is one of them. */
  fun knows(fingerprint: String) = all.any { it.first == fingerprint }

  /**
   * What counts for the computer with this [fingerprint]: its own choices, or a clean start, and
   * nothing without a computer. The fingerprint is all that's looked at. Any computer can carry any name.
   */
  fun choicesFor(fingerprint: String?, before: Choices) =
    if (fingerprint == null) before.forNobody() else all.firstOrNull { it.first == fingerprint }?.second ?: before.forAnother()

  /** The same computers, each with [Choices.turnedOn]. */
  fun turnedOn() = Known(all.map { (fingerprint, its) -> fingerprint to its.turnedOn() })

  /** One line for each: the fingerprint, a letter for each choice, and the quiet apps. */
  fun toText() = all.joinToString("\n") { (fingerprint, its) ->
    val letters = buildString {
      append(when (its.byItself) { true -> 'b'; false -> 'o'; null -> '-' })
      if (its.takesWithoutAsking) append('t')
      if (its.showsAlerts) append('a')
      if (its.onlyLocked) append('l')
      if (its.syncsClipboard) append('s')
      // The no has the letter, because lines from before there was this choice have none.
      if (!its.mayRing) append('q')
    }
    "$fingerprint $letters ${its.quiet.sorted().joinToString(",")}"
  }

  companion object {
    /** A line that isn't one of these is left out, so nothing is ever read from a broken one. Its computer starts like one that was never here. */
    fun from(text: String?) = Known(
      text.orEmpty().lines().mapNotNull { line ->
        val (fingerprint, letters, quiet) = line.split(' ').takeIf { it.size == 3 } ?: return@mapNotNull null
        if (fingerprint.isEmpty() || !letters.matches(Regex("[bo-]t?a?l?s?q?"))) return@mapNotNull null
        fingerprint to Choices(
          byItself = when (letters[0]) { 'b' -> true; 'o' -> false; else -> null },
          takesWithoutAsking = 't' in letters,
          showsAlerts = 'a' in letters,
          onlyLocked = 'l' in letters,
          quiet = quiet.split(',').filter { it.isNotEmpty() }.toSet(),
          syncsClipboard = 's' in letters,
          mayRing = 'q' !in letters,
        )
      }.distinctBy { it.first }.take(MOST_KNOWN),
    )
  }
}
