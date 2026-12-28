package com.nascent.syncbridge.first

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.START_CHOICES
import com.nascent.syncbridge.link.Start

/** The first start is over: "Find my computer" was tapped, or this phone had a computer before there was a first start. */
private const val DONE = "first_done"

/** The first start's own marks, by name. For "Try" in the debug app, which puts them aside. */
internal val FIRST_MARKS get() = listOf(DONE, AT, STEPS)

/** The one page for someone who had a computer before they had a first start is still to be read. */
private const val OWES_PAGE = "after_update_due"

/** Where someone is in it, and the steps this phone had when "Start" was tapped. */
private const val AT = "first_at"
private const val STEPS = "first_steps"

/**
 * Where someone is in the first start, kept among the settings, so that the app opens on the same
 * step again. Once it's done it never comes back. It also keeps what was chosen on "All set": the
 * start of the first computer (`Start`), which the bridge takes when that computer is paired.
 */
class FirstStart(context: Context) {
  private val kept = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)

  var isDone by mutableStateOf(kept.getBoolean(DONE, false))
    private set

  /**
   * The page after an update is still to be read: what this phone doesn't allow yet, once, for
   * someone who has a computer and never went through the first start. It's kept until "Done" or
   * Back, also when the app is closed in between, and after that it never comes again.
   */
  var owesPage by mutableStateOf(kept.getBoolean(OWES_PAGE, false))
    private set

  /**
   * There's a computer. Someone who has one without having finished the first start made their
   * choices before there was one, or got their computer by a link from outside before they were
   * through. They don't get the sequence. If [isMissing] says that this phone doesn't allow
   * something yet, they get the one page instead.
   */
  fun metComputer(isMissing: Boolean) {
    if (isDone) return
    if (isMissing) owe()
    done()
  }

  internal fun owe() {
    owesPage = true
    kept.edit { putBoolean(OWES_PAGE, true) }
  }

  /** "Done" on that page, or Back. */
  fun pageRead() {
    owesPage = false
    kept.edit { remove(OWES_PAGE) }
  }

  /** The steps this phone has, from "Start" on. Until then they follow what the phone allows. */
  internal var steps by mutableStateOf(stepsFrom(kept.getString(STEPS, null)))
    private set

  internal var place by mutableStateOf(placeFrom(kept.getString(AT, null), steps.orEmpty()))
    private set

  /** Whether the last move was a step back, so that what comes in comes from the other side. */
  internal var wentBack by mutableStateOf(false)
    private set

  /** What the first computer will start with. Everything, until something is switched off on "All set". */
  internal var start by mutableStateOf(Start.from(kept.getString(START_CHOICES, null)))
    private set

  /** "Start" on Welcome. From here on the steps are these, whatever is allowed meanwhile, so the count stays what it was. */
  internal fun begin(steps: List<Step>) {
    this.steps = steps
    kept.edit { putString(STEPS, steps.toText()) }
    go(Place.Welcome.next(steps), back = false)
  }

  /** The way on, from the place it was taken on. If that's been left already, nothing happens. */
  internal fun next(from: Place) {
    val to = onward(place, from, steps.orEmpty())
    if (to != place) go(to, back = false)
  }

  /** One step back, with what was answered still as it was. Says whether there was one to go back to. */
  internal fun back(): Boolean {
    go(place.back(steps.orEmpty()) ?: return false, back = true)
    return true
  }

  private fun go(to: Place, back: Boolean) {
    wentBack = back
    place = to
    kept.edit { putString(AT, to.toText()) }
  }

  /** A switch on "All set". It's kept at once. */
  internal fun choose(start: Start) {
    this.start = start
    kept.edit { putString(START_CHOICES, start.toText()) }
  }

  /**
   * Reads everything anew from what's kept. Only "Try" in the debug app does this, after it has
   * put the first start's marks aside or back, to show the first start on a phone that's long past it.
   */
  internal fun readAgain() {
    isDone = kept.getBoolean(DONE, false)
    owesPage = kept.getBoolean(OWES_PAGE, false)
    steps = stepsFrom(kept.getString(STEPS, null))
    place = placeFrom(kept.getString(AT, null), steps.orEmpty())
    wentBack = false
    start = Start.from(kept.getString(START_CHOICES, null))
  }

  /** From now on the app starts with looking for the computer, or with Home. */
  fun done() {
    if (isDone) return
    isDone = true
    kept.edit { putBoolean(DONE, true).remove(AT).remove(STEPS) }
  }
}
