package com.nascent.syncbridge.ui

import android.view.HapticFeedbackConstants
import android.view.View
import androidx.compose.animation.core.spring

/**
 * Every movement is a spring, so it can be interrupted and turned around at any moment. A higher
 * stiffness is quicker. Damping below 1 lets it overshoot a little.
 */
object Motion {
  /** The rings close in and the computer lights up. Takes about 0.9 seconds. */
  val connect = spring<Float>(dampingRatio = 1f, stiffness = 45f)

  /** The computer goes from one place to another. Takes about 0.4 seconds. */
  val travel = spring<Float>(dampingRatio = .88f, stiffness = 170f)

  /** Something small arrives. */
  val pop = spring<Float>(dampingRatio = .65f, stiffness = 110f)
  /** Back to rest without overshooting. */
  val settle = spring<Float>(dampingRatio = 1f, stiffness = 260f)
  val fade = spring<Float>(dampingRatio = 1f, stiffness = 320f)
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
