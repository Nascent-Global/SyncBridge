package com.nascent.syncbridge.link

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.nascent.syncbridge.engine.RemoteAnswer

/**
 * What the computer hears about this phone's alerts: whether they're on, by [tell], and what came of
 * its own question about them, by [answer]. A yes needs two things: someone tapped "Allow" while the
 * question was showing, or alerts were switched on meanwhile, and they really are on by now.
 */
internal class AlertsTalk(private val tell: (Boolean) -> Unit, private val answer: (Boolean) -> Unit) {
  /** Whether the question is showing. */
  var isAsked by mutableStateOf(false)
    private set

  /** Someone tapped "Allow" on it, but alerts aren't on yet: the phone has to let the app read them first. */
  private var owesYes = false

  /** What the computer last heard. Null when it has to hear it anew. */
  private var told: Boolean? = null

  /** The computer asks. If alerts were just switched on, there's nothing left to ask anyone. */
  fun asked(areOn: Boolean) {
    owesYes = false
    isAsked = true
    stand(areOn)
  }

  /** Nobody there waits for the answer any more. From here on nothing makes it a yes. */
  fun over() {
    owesYes = false
    isAsked = false
  }

  /** "Allow" or "No thanks" was tapped. Whether that was still in time. */
  fun tapped(yes: Boolean): Boolean {
    if (!isAsked) return false
    isAsked = false
    owesYes = yes
    if (!yes) answer(false)
    return true
  }

  /** Alerts are on or off by now. */
  fun stand(areOn: Boolean) {
    if (areOn != told) {
      told = areOn
      tell(areOn)
    }
    if (areOn && (isAsked || owesYes)) {
      over()
      answer(true)
    }
  }

  /** Switched off again, after a yes that the computer never heard. */
  fun switchedOff() {
    if (owesYes) answer(false)
    owesYes = false
  }

  /** Another computer, or none. It hears for itself how alerts stand, and gets no answer to what another one asked. */
  fun startOver(areOn: Boolean) {
    over()
    told = null
    stand(areOn)
  }
}

/** How asking for the remote stands. A new one of these is a clean start: nothing asked, nothing refused, no wait. */
internal data class RemoteQuestion(
  /** It's on the computer's screen. */
  val isOpen: Boolean = false,
  /** The last answer was a no that still counts. */
  val isRefused: Boolean = false,
  /** Whether a question would get through. This only turns the button on and off. */
  val canAsk: Boolean = true,
) {
  /** [wait] is how many seconds the computer would go on saying no by itself. */
  fun answered(answer: RemoteAnswer, wait: UInt) = RemoteQuestion(isRefused = answer == RemoteAnswer.NO && wait > 0u, canAsk = wait == 0u)

  /** The wait is over. */
  fun waited() = copy(isRefused = false, canAsk = true)

  /** What was said there doesn't count while the computer is away. Its wait goes on there, too. */
  fun left() = copy(isRefused = false)

  /** What the tab says when the computer doesn't let the remote open. */
  val whyNot get() = if (isOpen) Remote.Asked else if (isRefused) Remote.SaidNo else Remote.NotAllowed
}

/**
 * Whether the tab tries again by itself, because the computer just began to say that it's allowed.
 * Only a tab that shows, and says that it isn't. What the computer says never does more than that.
 */
internal fun triesAgain(remote: Remote, before: Boolean?, now: Boolean?) = now == true && before != true &&
  remote in setOf(Remote.NotAllowed, Remote.Asked, Remote.SaidNo, Remote.Unanswered, Remote.Ended)

/** The computer changed, or the connection to it ended for good. A tab that shows starts anew with whatever comes. */
internal fun afterChange(remote: Remote) = if (remote == Remote.Off) Remote.Off else Remote.Lost
