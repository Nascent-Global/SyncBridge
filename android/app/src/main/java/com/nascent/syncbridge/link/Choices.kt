package com.nascent.syncbridge.link

/**
 * How many computers' choices are kept. A phone belongs to one at a time, so this is for going back
 * and forth between a few, like one at home and one at work. More would only be a list of computers
 * that nobody uses any more.
 */
internal const val MOST_KNOWN = 5

/** Where what was chosen on "All set" is kept, among the settings, until the first computer has it. */
internal const val START_CHOICES = "start_choices"

/**
 * What the first computer starts with: the five switches of "All set", which someone sees before
 * the phone has looked for a computer. Everything is on until it's switched off there. This is
 * only a start. Nothing here is on while there's no computer: the choices that count then are
 * [Choices.forNobody], and these wait beside them for the next computer that's paired. One that
 * was never here starts with them ([Choices.forAnother]). One that's remembered keeps what was
 * chosen for it, less what was switched off here ([Choices.without]). Then they're used up.
 */
internal data class Start(
  val byItself: Boolean = true,
  val takesWithoutAsking: Boolean = true,
  val syncsClipboard: Boolean = true,
  val showsAlerts: Boolean = true,
  val mayRing: Boolean = true,
) {
  /** A letter for each that's on. */
  fun toText() = buildString {
    if (byItself) append('b')
    if (takesWithoutAsking) append('t')
    if (syncsClipboard) append('s')
    if (showsAlerts) append('a')
    if (mayRing) append('r')
  }

  companion object {
    /** What was kept. Nothing kept, or something that isn't one of these, is the start everyone has: all of it on. */
    fun from(text: String?) = if (text == null || !text.matches(Regex("b?t?s?a?r?"))) Start() else
      Start('b' in text, 't' in text, 's' in text, 'a' in text, 'r' in text)
  }
}

/**
 * Whether the app starts into a pairing that it didn't live to see: the engine has a computer,
 * the choices have no owner, and this isn't a phone from before choices had one ([wasTurnedOn]
 * says that this version has started before, and from its first start on every computer's choices
 * have their owner). The app died between the engine's pairing and the choices being made for it.
 * So they're made now, as they would have been then.
 *
 * It isn't one when that computer [isLeaving]: someone disconnected it, the owner was taken away,
 * and the app died before the engine heard. That's a leaving to finish, with nothing on.
 */
internal fun isUnseenPairing(hasComputer: Boolean, hasOwner: Boolean, wasTurnedOn: Boolean, isLeaving: Boolean) =
  hasComputer && !hasOwner && wasTurnedOn && !isLeaving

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
   *
   * The first computer after "All set" starts with what was left on there: [start]. A switch that
   * was turned off there is off for it, and nothing can be on that wasn't on there.
   */
  fun forAnother(start: Start = Start()) = copy(
    byItself = start.byItself,
    takesWithoutAsking = start.takesWithoutAsking,
    showsAlerts = start.showsAlerts,
    onlyLocked = true,
    syncsClipboard = syncsClipboard && start.syncsClipboard,
    mayRing = start.mayRing,
  )

  /**
   * What was chosen for a computer that's remembered, when it's paired again after "All set": a
   * thing is on only if it was on for this computer and was left on there. So a switch that was
   * turned off there is off, and nothing that was off for this computer comes on. With nothing
   * switched off there, it has exactly what it had.
   */
  fun without(start: Start) = copy(
    byItself = if (start.byItself) byItself else false,
    takesWithoutAsking = takesWithoutAsking && start.takesWithoutAsking,
    showsAlerts = showsAlerts && start.showsAlerts,
    syncsClipboard = syncsClipboard && start.syncsClipboard,
    mayRing = mayRing && start.mayRing,
  )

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

  /**
   * What counts for the computer with this [fingerprint] when it's paired: its own choices, or a
   * clean start, and nothing without a computer. The fingerprint is all that's looked at. Any
   * computer can carry any name. [start] is what "All set" left on for the next computer that's
   * paired, whichever it is: a clean start is that, and a remembered one's choices are narrowed by it.
   */
  fun choicesFor(fingerprint: String?, before: Choices, start: Start = Start()) =
    if (fingerprint == null) before.forNobody() else all.firstOrNull { it.first == fingerprint }?.second?.without(start) ?: before.forAnother(start)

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
