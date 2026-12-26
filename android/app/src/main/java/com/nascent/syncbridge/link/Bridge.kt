package com.nascent.syncbridge.link

import android.net.Uri
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable

/** A computer on this network, or the one this phone belongs to. */
@Immutable
data class Computer(val id: String, val name: String, val isMac: Boolean)

/** A number to compare while connecting, and what the computer that shows it calls itself. */
@Immutable
data class Comparing(val number: String, val name: String)

enum class Reach { Here, Reconnecting, Away }

/** Why connecting with a computer didn't work. */
enum class Problem {
  Declined, NoAnswer, BadCode,

  /** A code that points at something outside this network. It's never used. */
  Outside,
  Unreachable, Other,
}

enum class Direction { ToComputer, ToPhone }

sealed interface Status {
  /** The computer wants to send it, and waits for a yes. */
  data object Offered : Status

  data object Waiting : Status

  data class Moving(val bytes: Long) : Status

  data object Finished : Status

  data class Stopped(val reason: String) : Status
}

/** What kind of thing the computer can say about itself. Home lists them in this order. */
enum class FactKind { Os, Model, Chip, Memory, Disk, Battery, Uptime, Network, Address, Link, Version }

/**
 * One thing that's known about the computer, like its memory. [share] is how full it is, from 0
 * to 1, for the few that have a bar.
 */
@Immutable
data class Fact(val kind: FactKind, val value: String, val share: Float? = null)

/** Text that was copied on one of the two devices, and offered to the other. What [isPrivate] is never shown. */
@Immutable
data class Clip(
  val id: Long,
  val text: String,
  val isFromComputer: Boolean,
  val time: Long = System.currentTimeMillis(),
  val isPrivate: Boolean = false,
)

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
  /** Where a file from the computer was saved, once it's here. A folder has none. */
  val saved: Uri? = null,
)

/**
 * Everything the screens know about the outside world, and everything they can ask for. The
 * values are Compose state, so the screens follow them by themselves.
 */
@Stable
interface Bridge {
  /** Whether it's known if this phone has a computer. Until then there's nothing to show. */
  val isReady: Boolean get() = true

  /** The engine couldn't load or start, so nothing works. [startAgain] is the way out. */
  val cannotStart: Boolean get() = false

  /** Computers that can be connected with, nearest first. */
  val nearby: List<Computer>

  /**
   * The number to compare with the computer's, while connecting. It can come by itself while this
   * phone looks: then a computer found it, and asks.
   */
  val number: Comparing?

  /** Why the last try to connect didn't work, until it's been read. */
  val problem: Problem?

  /** What the computer calls itself that [problem] is about, if that was known. */
  val problemWith: String?

  /** The name of the computer that disconnected this phone, until that has been read. */
  val leftBy: String?

  /** The one computer this phone belongs to. */
  val computer: Computer?
  val reach: Reach

  /** Null until it has been asked. */
  val connectsByItself: Boolean?

  /**
   * Whether files from this computer are taken without a question. It belongs to the computer
   * it was turned on for: after disconnecting, or with another computer, it's off again.
   */
  val takesWithoutAsking: Boolean

  /**
   * Whether this phone's notifications also show on the computer. That takes two things: it's
   * switched on here, and the phone lets SyncBridge read notifications.
   */
  val showsAlerts: Boolean

  /** They're switched on here, but the phone doesn't let SyncBridge read notifications. */
  val alertsNeedAccess: Boolean get() = false

  /** Since when the computer has been connected, or null while it isn't. */
  val hereSince: Long?

  /** When the computer was last connected, if it has been since the app started. */
  val lastHere: Long?

  /** What's known about the computer. Only what's really known, so it can be short or empty. */
  val facts: List<Fact>

  /**
   * Whether copied text goes across by itself: the computer's lands on this phone's clipboard,
   * and this phone's goes up whenever the app is in front.
   */
  val syncsClipboard: Boolean

  /** Newest first. */
  val transfers: List<Transfer>

  /**
   * What was copied lately, on either device, newest first. An item is forgotten after three
   * hours, and all of them when the app closes.
   */
  val clips: List<Clip>

  /** The last text that was copied on the computer and sent here. */
  val clip: String? get() = clips.firstOrNull { it.isFromComputer }?.text

  /** Why the last text couldn't be sent. */
  val clipProblem: String?

  /** Tries to start the engine once more, after [cannotStart]. */
  fun startAgain() = Unit

  /** Looks for computers nearby, or stops. While it looks, computers can find this phone too. */
  fun setLooking(on: Boolean)

  fun connect(to: Computer)

  /** Pairs with the computer whose QR code said this. */
  fun useCode(code: String)

  /** Says whether the computer shows the same number. [number] is the one that was on the screen. */
  fun answerNumber(number: String, matches: Boolean)

  /** [problem], or that the computer disconnected, has been read. */
  fun forgetProblem()

  fun setConnectsByItself(always: Boolean)

  fun disconnect()

  /** Looks for the computer again, when it was away. */
  fun tryAgain()

  fun send(files: List<Uri>)

  /**
   * Sends text that was copied on this phone, to paste on the computer. [copiedAt] is when, if it's
   * what the clipboard holds. [isPrivate] is how it was marked there.
   */
  fun sendClip(text: String, copiedAt: Long? = null, isPrivate: Boolean = false)

  /**
   * What was copied up to this moment is dealt with: it went up, or something newer came down, or
   * it's from before there was this computer. None of it goes up by itself any more.
   */
  val copiedUpTo: Long get() = 0

  /** Forgets everything in [clips]. */
  fun clearClips()

  fun syncClipboard(on: Boolean)

  fun takeWithoutAsking(on: Boolean)

  fun showAlerts(on: Boolean)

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
  override val problemWith = null
  override val leftBy = null
  override val computer = null
  override val reach = Reach.Away
  override val connectsByItself = null
  override val takesWithoutAsking = false
  override val showsAlerts = false
  override val hereSince = null
  override val lastHere = null
  override val facts = emptyList<Fact>()
  override val syncsClipboard = true
  override val transfers = emptyList<Transfer>()
  override val clips = emptyList<Clip>()
  override val clipProblem = null

  override fun setLooking(on: Boolean) = Unit
  override fun connect(to: Computer) = Unit
  override fun useCode(code: String) = Unit
  override fun answerNumber(number: String, matches: Boolean) = Unit
  override fun forgetProblem() = Unit
  override fun setConnectsByItself(always: Boolean) = Unit
  override fun disconnect() = Unit
  override fun tryAgain() = Unit
  override fun send(files: List<Uri>) = Unit
  override fun sendClip(text: String, copiedAt: Long?, isPrivate: Boolean) = Unit
  override fun clearClips() = Unit
  override fun syncClipboard(on: Boolean) = Unit
  override fun takeWithoutAsking(on: Boolean) = Unit
  override fun showAlerts(on: Boolean) = Unit
  override fun answerOffer(id: Long, accept: Boolean) = Unit
  override fun cancel(id: Long) = Unit
  override fun resend(id: Long) = Unit
}
