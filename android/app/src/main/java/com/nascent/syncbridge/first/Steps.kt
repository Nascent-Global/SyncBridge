package com.nascent.syncbridge.first

import androidx.annotation.StringRes
import com.nascent.syncbridge.R
import com.nascent.syncbridge.settings.Allowance
import com.nascent.syncbridge.settings.Need
import com.nascent.syncbridge.settings.Phone
import com.nascent.syncbridge.settings.permissions

// The first start, without Android, so a test can go through it: which steps a phone has, how each
// line of a step stands, what the way on is called, which button is the filled one, how far it is,
// and where Back leads. The screens only draw what this says.

/**
 * One thing a step asks for. Each is a line of the Permissions page, with its name, its sentence
 * and its button. The Screenshots folder is that page's last line, and not one of Android's permissions.
 */
internal enum class Ask(val need: Need?) {
  Network(Need.Network),
  Camera(Need.Camera),
  Background(Need.Background),
  Notices(Need.Notices),
  Battery(Need.Battery),
  Autostart(Need.Autostart),
  ReadAlerts(Need.ReadAlerts),
  Over(Need.Over),
  Usage(Need.Usage),
  Folder(null),
}

/** What's off after a no, in one sentence. The ones without such a sentence have nothing that's switched on waiting for them. */
internal val Ask.without: Int?
  get() = when (this) {
    Ask.Network -> R.string.without_network
    Ask.Camera -> R.string.without_camera
    Ask.Notices -> R.string.without_notices
    Ask.Battery -> R.string.without_battery
    Ask.ReadAlerts -> R.string.without_read
    Ask.Over, Ask.Usage -> R.string.without_question
    Ask.Background, Ask.Autostart, Ask.Folder -> null
  }

/** The five steps, named for what they're for, in their order. Each has the lines that serve that. */
internal enum class Step(@param:StringRes val heading: Int, val asks: List<Ask>) {
  Find(R.string.step_find, listOf(Ask.Network, Ask.Camera)),
  Closed(R.string.step_closed, listOf(Ask.Background, Ask.Notices, Ask.Battery, Ask.Autostart)),
  Alerts(R.string.step_alerts, listOf(Ask.ReadAlerts)),
  Over(R.string.step_over, listOf(Ask.Over, Ask.Usage)),
  Shots(R.string.step_shots, listOf(Ask.Folder)),
}

/** How one line stands. */
internal enum class How {
  /** Nobody has answered. */
  Open,
  Allowed,

  /** Refused once, or come back from Android's page without switching it on. Android would ask once more. */
  No,

  /** Refused for good: Android won't ask again, and only its settings help. */
  Never,

  /** It can't be checked. Its page was opened, and that's all the app knows. It never says "Allowed". */
  Opened,
}

/** One line of a step: what it asks for, how that stands, the word on its button, and when its page was opened, if that's all that's known. */
internal data class Stood(val ask: Ask, val how: How, @param:StringRes val button: Int?, val openedAt: Long? = null) {
  /** Nothing is left to do about it on this step. */
  val isSettled get() = how == How.Allowed || how == How.Opened
}

/**
 * The lines of a [step] on this [phone]. A line is only there on a phone that has the thing.
 * [tried] is what someone tapped the button of and didn't allow, and [hasFolder] whether a
 * Screenshots folder is chosen.
 */
internal fun lines(step: Step, phone: Phone, tried: Set<Need>, hasFolder: Boolean): List<Stood> {
  val known = permissions(phone).associateBy { it.need }
  return step.asks.mapNotNull { ask ->
    if (ask == Ask.Folder) return@mapNotNull Stood(ask, if (hasFolder) How.Allowed else How.Open, if (hasFolder) null else R.string.shots_choose)
    val line = known[ask.need] ?: return@mapNotNull null
    val how = when (val answer = line.answer) {
      Allowance.Allowed -> How.Allowed
      is Allowance.Opened -> if (answer.at == null) How.Open else How.Opened
      Allowance.NotYet -> if (line.need in phone.refused) How.Never else if (line.need in tried) How.No else How.Open
    }
    Stood(ask, how, line.button, (line.answer as? Allowance.Opened)?.at)
  }
}

/**
 * The steps this phone has: the ones with something left to allow. A step whose things are all
 * allowed isn't shown, and neither is one that has no line on this phone. The count on top goes by these.
 */
internal fun stepsFor(phone: Phone, tried: Set<Need>, hasFolder: Boolean): List<Step> =
  Step.entries.filter { step -> lines(step, phone, tried, hasFolder).any { !it.isSettled } }

/** Whether nothing is left to do on a step. */
internal fun isDone(lines: List<Stood>) = lines.all { it.isSettled }

/** What the way on is called. It's always there, and never shows one of Android's questions. */
internal enum class WayOn(@param:StringRes val words: Int) { NotNow(R.string.step_not_now), Next(R.string.step_next) }

internal fun wayOn(lines: List<Stood>) = if (isDone(lines)) WayOn.Next else WayOn.NotNow

/**
 * The line whose button is the filled one: the first that nobody has answered. Null when there's
 * none, and then the way on is the filled button. There's always exactly one.
 */
internal fun filled(lines: List<Stood>): Ask? = lines.firstOrNull { it.how == How.Open }?.ask

/** How a step stands as a whole, which the drawing's shape says: something is open, all is allowed, or nothing is. */
internal enum class Standing { Open, Allowed, No }

internal fun standing(lines: List<Stood>) = when {
  isDone(lines) -> Standing.Allowed
  lines.none { it.how == How.Allowed || it.how == How.Open } -> Standing.No
  else -> Standing.Open
}

/**
 * Whether the app goes on by itself, a moment after the step's last thing was allowed. [before]
 * is how the lines stood when the step was last looked at, null when it has only just opened: a
 * step that was done already when someone came back to it stays. A line that can't be checked
 * never counts, and someone who [listens] to a screen reader always taps "Next" themselves.
 */
internal fun goesOnByItself(before: List<Stood>?, now: List<Stood>, listens: Boolean) =
  !listens && before != null && !isDone(before) && now.isNotEmpty() && now.all { it.how == How.Allowed }

/** How large the drawing is on a step, in dp: large with one line under it, smaller with more, or with large text. */
internal fun drawingSize(lines: Int, isTextLarge: Boolean) = when {
  isTextLarge || lines >= 3 -> 132
  lines == 1 -> 200
  else -> 148
}

/**
 * Whether someone who has a computer sees the page after an update. [isDone]: they finished the
 * first start, so they were asked for everything, and pairing leads them straight to Home.
 * [owes]: the page was begun and not read to its end. Otherwise it comes if this phone doesn't
 * allow something yet, which [isMissing] says, and if nothing is missing it never comes.
 */
internal fun seesPageAfterUpdate(isDone: Boolean, owes: Boolean, isMissing: Boolean) = owes || !isDone && isMissing

/** Where someone is in the first start. */
internal sealed interface Place {
  data object Welcome : Place

  data class At(val step: Step) : Place

  /** Every switch, before the phone looks for a computer. */
  data object AllSet : Place
}

/** Where the way on leads from here, through the [steps] this phone has. */
internal fun Place.next(steps: List<Step>): Place = when (this) {
  Place.Welcome -> steps.firstOrNull()?.let(Place::At) ?: Place.AllSet
  is Place.At -> steps.getOrNull(steps.indexOf(step) + 1)?.let(Place::At) ?: Place.AllSet
  Place.AllSet -> Place.AllSet
}

/**
 * Where someone is after the way on was taken [from] a place, when they're at [now]. Going on
 * names the place it leaves: a tap on "Next" and the app going on by itself can come in the same
 * moment, and the second of them finds that the step is left already, and does nothing.
 */
internal fun onward(now: Place, from: Place, steps: List<Step>): Place = if (now == from) now.next(steps) else now

/** One back from here. Null on Welcome, where going back leaves the app. */
internal fun Place.back(steps: List<Step>): Place? = when (this) {
  Place.Welcome -> null
  is Place.At -> steps.getOrNull(steps.indexOf(step) - 1)?.let(Place::At) ?: Place.Welcome
  Place.AllSet -> steps.lastOrNull()?.let(Place::At) ?: Place.Welcome
}

/** How far a step is: which one it is of how many, counting only the steps this phone has. */
internal fun progress(step: Step, steps: List<Step>) = steps.indexOf(step) + 1 to steps.size

/** As it's kept, so that the app opens on the same step again. */
internal fun Place.toText() = when (this) {
  Place.Welcome -> "Welcome"
  is Place.At -> step.name
  Place.AllSet -> "AllSet"
}

/** What was kept. Anything else, or a step this phone doesn't have, is Welcome. */
internal fun placeFrom(text: String?, steps: List<Step>): Place = when (text) {
  "AllSet" -> Place.AllSet
  else -> steps.firstOrNull { it.name == text }?.let(Place::At) ?: Place.Welcome
}

internal fun List<Step>.toText() = joinToString(",") { it.name }

/** The steps that were kept when "Start" was tapped, in their order. Null when nothing was kept: then nobody has started. */
internal fun stepsFrom(text: String?): List<Step>? = text?.split(',')?.let { names -> Step.entries.filter { it.name in names } }
