package com.nascent.syncbridge.ui

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.LifecycleStartEffect

/**
 * Keeps other apps' windows away from one of this app's screens for as long as someone needs that.
 * More than one can need it at once, and they come back with the last one. [hide] does it.
 */
class PlainSight(private val hide: (Boolean) -> Unit) {
  private var users = 0

  fun begin() {
    if (users++ == 0) hide(true)
  }

  fun end() {
    if (--users == 0) hide(false)
  }
}

/** The one of the screen that's showing. [show] makes it. Without one, as in a preview, nothing is hidden. */
val LocalPlainSight = staticCompositionLocalOf { PlainSight {} }

/**
 * Put this beside any control whose tap allows something. While it's there and the app is on
 * screen, no other app can draw over it to get that tap. It isn't for every screen: people also use
 * such windows to dim their screen or to reach buttons, and those would be gone too.
 */
@Composable
fun InPlainSight() {
  val sight = LocalPlainSight.current
  LifecycleStartEffect(sight) {
    sight.begin()
    onStopOrDispose { sight.end() }
  }
}

/** How long something has to be in sight before a yes to it counts, in milliseconds. */
private const val A_MOMENT = 1_000L

/** Whether something that came into sight at [since] has been there long enough. Null while it isn't. */
internal fun isLongEnough(since: Long?, now: Long) = since != null && now - since >= A_MOMENT

/**
 * Tells whether the question [about] this has been in sight for a moment. Another question starts
 * anew, and so does the same one when its screen was left and comes back.
 */
@Composable
internal fun rememberInSight(about: Any): () -> Boolean {
  var since by remember(about) { mutableStateOf<Long?>(null) }
  LifecycleResumeEffect(about) {
    since = SystemClock.uptimeMillis()
    onPauseOrDispose { since = null }
  }
  return { isLongEnough(since, SystemClock.uptimeMillis()) }
}
