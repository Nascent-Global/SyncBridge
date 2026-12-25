package com.nascent.syncbridge.link

import android.net.Uri
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable

/** A computer on this network, or the one this phone belongs to. */
@Immutable
data class Computer(val id: String, val name: String, val isMac: Boolean)

enum class Reach { Here, Reconnecting, Away }

/** Why connecting with a computer didn't work. */
enum class Problem { Declined, NoAnswer, BadCode, Unreachable, Other }

enum class Direction { ToComputer, ToPhone }

sealed interface Status {
  /** The computer wants to send it, and waits for a yes. */
  data object Offered : Status

  data object Waiting : Status

  data class Moving(val bytes: Long) : Status

  data object Finished : Status

  data class Stopped(val reason: String) : Status
}

@Immutable
data class Transfer(
  val id: Long,
  val name: String,
  val size: Long,
  val direction: Direction,
  val status: Status,
  /** When it was offered or picked. */
  val time: Long = System.currentTimeMillis(),
  /** How many files, when it's a folder. Then [size] is all of them together. */
  val files: Int? = null,
)

/**
 * Everything the screens know about the outside world, and everything they can ask for. The
 * values are Compose state, so the screens follow them by themselves.
 */
@Stable
interface Bridge {
  /** Computers that can be connected with, nearest first. */
  val nearby: List<Computer>

  /** The number to compare with the computer's, while connecting. */
  val number: String?

  /** Why the last try to connect didn't work, until it's been read. */
  val problem: Problem?

  /** The one computer this phone belongs to. */
  val computer: Computer?
  val reach: Reach

  /** Null until it has been asked. */
  val connectsByItself: Boolean?

  /** Newest first. */
  val transfers: List<Transfer>

  /** The last text that was copied on the computer and sent here. */
  val clip: String?

  /** The text from this phone that the computer has now. */
  val sentClip: String?

  /** Why the last text couldn't be sent. */
  val clipProblem: String?

  /** Looks for computers nearby, or stops. */
  fun setLooking(on: Boolean)

  fun connect(to: Computer)

  /** Pairs with the computer whose QR code said this. */
  fun useCode(code: String)

  /** Says whether both numbers are the same. */
  fun answerNumber(matches: Boolean)

  /** The problem has been read. */
  fun forgetProblem()

  fun setConnectsByItself(always: Boolean)

  fun disconnect()

  /** Looks for the computer again, when it was away. */
  fun tryAgain()

  fun send(files: List<Uri>)

  /** Sends text that was copied on this phone, to paste on the computer. */
  fun sendClip(text: String)

  fun answerOffer(id: Long, accept: Boolean)

  /** Stops a file, or takes it off the list when it's done. */
  fun cancel(id: Long)

  fun resend(id: Long)
}

/** Nothing around, and nothing connected. For previews. */
object NoBridge : Bridge {
  override val nearby = emptyList<Computer>()
  override val number = null
  override val problem = null
  override val computer = null
  override val reach = Reach.Away
  override val connectsByItself = null
  override val transfers = emptyList<Transfer>()
  override val clip = null
  override val sentClip = null
  override val clipProblem = null

  override fun setLooking(on: Boolean) = Unit
  override fun connect(to: Computer) = Unit
  override fun useCode(code: String) = Unit
  override fun answerNumber(matches: Boolean) = Unit
  override fun forgetProblem() = Unit
  override fun setConnectsByItself(always: Boolean) = Unit
  override fun disconnect() = Unit
  override fun tryAgain() = Unit
  override fun send(files: List<Uri>) = Unit
  override fun sendClip(text: String) = Unit
  override fun answerOffer(id: Long, accept: Boolean) = Unit
  override fun cancel(id: Long) = Unit
  override fun resend(id: Long) = Unit
}
