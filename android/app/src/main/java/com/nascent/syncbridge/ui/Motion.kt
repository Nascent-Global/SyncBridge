package com.nascent.syncbridge.ui

import android.animation.ValueAnimator
import android.content.ContentResolver
import android.provider.Settings
import android.view.HapticFeedbackConstants
import android.view.View
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.EaseOut
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.MotionDurationScale
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.createLifecycleAwareWindowRecomposer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize

/**
 * Every movement is a spring, so it can be interrupted and turned around at any moment. A higher
 * stiffness is quicker. Damping below 1 lets it overshoot a little.
 *
 * With Android's "Remove animations" on, nothing moves: things are at their new place at once, and
 * only fade in and out. This is the one place that knows, so a movement takes what it needs from
 * here. The screens have to be shown with [show], or there'd be no fades then either.
 */
object Motion {
  /** Whether "Remove animations" is on. */
  val isStill get() = !ValueAnimator.areAnimatorsEnabled()

  /** Something appears or disappears. It isn't a movement, so it always runs. Takes about 0.15 seconds. */
  val fade = spring<Float>(dampingRatio = 1f, stiffness = 1600f)

  /** A colour changes with the state, like Home's header or the laptop's light. Takes about 0.25 seconds. */
  val tint = spring<Color>(dampingRatio = 1f, stiffness = 700f)
  val light = spring<Float>(dampingRatio = 1f, stiffness = 700f)

  /** The rings close in and the computer lights up. Takes about 0.9 seconds. */
  val connect: FiniteAnimationSpec<Float> get() = if (isStill) light else spring(dampingRatio = 1f, stiffness = 45f)

  /** The computer goes from one place to another. Takes about 0.4 seconds. */
  val travel: FiniteAnimationSpec<Float> get() = moving(damping = .88f, stiffness = 170f)

  /** Something small arrives. */
  val pop: FiniteAnimationSpec<Float> get() = moving(damping = .65f, stiffness = 110f)

  /** A switch's knob. */
  val knob: FiniteAnimationSpec<Float> get() = moving(damping = .9f, stiffness = 1400f)

  /** The bubble grows out of the slot. */
  val bubble: FiniteAnimationSpec<Float> get() = moving(damping = .9f, stiffness = 700f)

  /** A paper that was flicked. It starts as fast as it was flicked. */
  val leave: FiniteAnimationSpec<Float> get() = moving(damping = 1f, stiffness = 320f)

  /** One of Material's shapes turns into another, without overshooting. Takes about 0.4 seconds. With nothing moving, the one fades into the other. */
  val morph: FiniteAnimationSpec<Float> get() = if (isStill) fade else spring(dampingRatio = 1f, stiffness = 280f)

  /** A shape changes slowly, back and forth, for as long as something goes on. Takes about 1.5 seconds. */
  val sway: FiniteAnimationSpec<Float> get() = if (isStill) fade else spring(dampingRatio = 1f, stiffness = 14f)

  /** A small part of Material changes its size: the pill behind a tab that's chosen. Takes about 0.2 seconds. */
  val swell: FiniteAnimationSpec<Float> get() = moving(damping = 1f, stiffness = 1000f)

  /** The corners of one of a few choices, as it's chosen. Takes about 0.2 seconds. */
  val corner: FiniteAnimationSpec<Dp> get() = moving(damping = 1f, stiffness = 1000f)

  /** Something that was dragged and let go too soon goes back to where it was. */
  val back: FiniteAnimationSpec<Float> get() = moving(damping = 1f, stiffness = 700f)

  /** Something makes room for what's in it. */
  val grow: FiniteAnimationSpec<IntSize> get() = moving(damping = 1f, stiffness = 320f)

  /** Something comes up from below and leaves the same way. The fade that goes with it is separate. */
  val rise: EnterTransition get() = if (isStill) EnterTransition.None else slideInVertically(slide) { it / 3 }
  val sink: ExitTransition get() = if (isStill) ExitTransition.None else slideOutVertically(down) { it / 3 }

  /** A row joins a list: it slides in a little, while it fades in. */
  val join: FiniteAnimationSpec<Float> get() = if (isStill) fade else tween(250, easing = EaseOut)

  private val slide = spring<IntOffset>(dampingRatio = .9f, stiffness = 700f)

  /** Faster than it came. */
  private val down = spring<IntOffset>(dampingRatio = 1f, stiffness = 1200f)

  /** How far something is moved aside while it fades in: not at all when nothing should move. */
  fun aside(by: Float) = if (isStill) 0f else by

  private fun <T> moving(damping: Float, stiffness: Float): FiniteAnimationSpec<T> =
    if (isStill) snap() else spring(damping, stiffness)
}

/**
 * The phone's own speed for animations. "Remove animations" sets it to 0, and Compose would then
 * skip the fades too. So 0 counts as 1 here, and [Motion] leaves out the movements itself.
 */
private class Pace(private val settings: ContentResolver) : MotionDurationScale {
  override val scaleFactor: Float
    get() = Settings.Global.getFloat(settings, Settings.Global.ANIMATOR_DURATION_SCALE, 1f).takeIf { it > 0f } ?: 1f
}

/** What every screen of the app is shown with, instead of `setContent`. */
@OptIn(ExperimentalComposeUiApi::class)
fun ComponentActivity.show(content: @Composable () -> Unit) =
  setContent(window.decorView.createLifecycleAwareWindowRecomposer(Pace(contentResolver), lifecycle)) {
    val sight = remember { PlainSight(window::setHideOverlayWindows) }
    val layers = remember { Layers() }
    CompositionLocalProvider(LocalPlainSight provides sight, LocalLayers provides layers, content = content)
  }

/** What you feel. These follow the phone's own vibration settings, and need no permission. */
enum class Touch(private val feedback: Int) {
  Connected(HapticFeedbackConstants.CONFIRM),
  PastThePoint(HapticFeedbackConstants.CLOCK_TICK),
  Landed(HapticFeedbackConstants.CONTEXT_CLICK),
  Failed(HapticFeedbackConstants.REJECT);

  fun play(view: View) {
    view.performHapticFeedback(feedback)
  }
}

fun mix(from: Float, to: Float, share: Float) = from + (to - from) * share
