package com.nascent.syncbridge.link

import android.content.Context

private const val FILE = "alerts"
private const val ONLY_LOCKED = "only_locked"
private const val QUIET = "quiet"

/**
 * What was chosen on the Alerts tab, apart from the main switch, which the [Bridge] keeps. The
 * tab writes these and [AlertListener] reads them, each time a notification shows up.
 */
class AlertChoices(context: Context) {
  private val kept = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

  /** Whether notifications only pass while nobody is using the phone. */
  var onlyLocked: Boolean
    get() = kept.getBoolean(ONLY_LOCKED, true)
    set(only) = kept.edit().putBoolean(ONLY_LOCKED, only).apply()

  /** The apps that were told to keep quiet, by package name. Everything else may ring. */
  var quiet: Set<String>
    // A copy, because the set that comes back must not be changed.
    get() = kept.getStringSet(QUIET, emptySet()).orEmpty().toSet()
    set(apps) = kept.edit().putStringSet(QUIET, apps).apply()
}
