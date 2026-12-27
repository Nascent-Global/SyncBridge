package com.nascent.syncbridge.ui

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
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

/**
 * What lies over what on one screen. A sheet, or the screen while it rings, covers everything on a
 * lower layer for as long as any of it can be seen. The computer decides when some of them come and
 * go, so a tap on one may be meant for what was there a moment before.
 */
class Layers {
  private val covers = mutableStateListOf<Int>()

  fun cover(layer: Int) {
    covers += layer
  }

  fun uncover(layer: Int) {
    covers -= layer
  }

  fun isCovered(layer: Int) = covers.any { it > layer }
}

/** The ones of the screen that's showing. [show] makes them. */
val LocalLayers = staticCompositionLocalOf { Layers() }
private val LocalLayer = compositionLocalOf { 0 }

/** What's in [content] lies on this [layer]. The app's own screens are on 0. */
@Composable
fun OnLayer(layer: Int, content: @Composable () -> Unit) = CompositionLocalProvider(LocalLayer provides layer, content = content)

/** Put this into anything that lies over the rest. It counts until the last of it has faded out. */
@Composable
fun CoversTheRest() {
  val layers = LocalLayers.current
  val layer = LocalLayer.current
  DisposableEffect(layers, layer) {
    layers.cover(layer)
    onDispose { layers.uncover(layer) }
  }
}

/** How long something has to be in sight before a yes to it counts, in milliseconds. */
private const val A_MOMENT = 1_000L

/** Whether something that came into sight at [since] has been there long enough. Null while it isn't. */
internal fun isLongEnough(since: Long?, now: Long) = since != null && now - since >= A_MOMENT

/** Since when a question has been in sight without a break. None of this knows Android, so that a test can drive it. */
internal class InSight(private val now: () -> Long) {
  private var since: Long? = null

  /** Call this whenever one of them may have changed. */
  fun changed(isInFront: Boolean, isCovered: Boolean) {
    since = if (!isInFront || isCovered) null else since ?: now()
  }

  val mayAnswer get() = isLongEnough(since, now())
}

/**
 * Tells whether the question [about] this has been in sight for a moment. Another question starts
 * anew, and so does the same one after its screen was left, or after anything of ours lay over it.
 * Every question that comes unasked goes through here.
 */
@Composable
internal fun rememberInSight(about: Any): () -> Boolean {
  val sight = remember(about) { InSight(SystemClock::uptimeMillis) }
  val isCovered = LocalLayers.current.isCovered(LocalLayer.current)
  LifecycleResumeEffect(sight, isCovered) {
    sight.changed(isInFront = true, isCovered)
    onPauseOrDispose { sight.changed(isInFront = false, isCovered) }
  }
  return { sight.mayAnswer }
}
