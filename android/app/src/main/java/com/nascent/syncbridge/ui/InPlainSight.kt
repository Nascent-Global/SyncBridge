package com.nascent.syncbridge.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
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
