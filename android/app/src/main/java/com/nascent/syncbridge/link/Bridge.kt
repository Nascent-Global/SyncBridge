package com.nascent.syncbridge.link

import android.graphics.Bitmap
import android.net.Uri
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable

/** A computer on this network, or the one this phone belongs to. */
@Immutable
data class Computer(val id: String, val name: String, val isMac: Boolean)

/**
 * The number that this phone and a computer both show while they connect, and what that computer
 * calls itself. It only comes after a computer was tapped here. That tap was this phone's yes, and
 * the engine has said it by the time the number is here. So nothing is asked on the phone: the
 * computer's person compares the two, and the way out here is a no.
 */
@Immutable
data class Comparing(val number: String, val name: String) {
  /** After a no about [number]: null. A no about another number changes nothing. */
  fun refused(number: String) = if (number == this.number) null else this
}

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

/**
 * A picture for the clipboard: the bytes of a PNG or JPEG file, and a small [preview] of it, if it
 * could be made. [copiedAt] is when this phone copied it, if it did.
 */
@Immutable
class Picture(val bytes: ByteArray, val isPng: Boolean, val preview: Bitmap?, val copiedAt: Long? = null) {
  val size get() = bytes.size.toLong()
}

/** Text that was copied on one of the two devices, and offered to the other, or a [picture] instead. What [isPrivate] is never shown. */
@Immutable
data class Clip(
  val id: Long,
  val text: String,
  val isFromComputer: Boolean,
  val time: Long = System.currentTimeMillis(),
  val isPrivate: Boolean = false,
  /** Only the newest picture is kept, because one can be 5 MB. [text] is empty then. */
  val picture: Picture? = null,
)

/** A web address that the computer's person would like opened here. The engine checked it. An answer names its [id]. */
@Immutable
data class LinkAsked(val id: Long, val address: String)

/** What became of a web address that this phone offered to the computer. */
enum class LinkOffer { Waiting, Opened, SaidNo, Unanswered, TooOld, Away }

/** What's done with a sound or a film on the computer. */
enum class Media { PlayPause, Next, Previous, Louder, Quieter, Mute }

/** How far the pointer goes for the same finger. */
enum class PointerSpeed(val times: Float) { Slow(.6f), Medium(1f), Fast(1.6f) }

/** The last notification that went to the computer: when, and from which app, if that's known. */
@Immutable
data class LastAlert(val time: Long, val app: String)

/** How things stand with using this phone as the computer's trackpad and slide remote. */
enum class Remote {
  /** Its screen isn't showing. */
  Off,

  /** The computer hasn't answered yet. */
  Asking,

  /** What the person does arrives there. Never before this. */
  On,

  /** Nobody at the computer has said yes to this yet. */
  NotAllowed,

  /** The question is on the computer's screen. */
  Asked,

  /** They said no there. */
  SaidNo,

  /** Nobody answered the question in time. */
  Unanswered,

  /** SyncBridge on the computer doesn't know it yet. */
  TooOld,

  /** The computer is connected, but didn't answer. */
  NoAnswer,

  /** Someone stopped it on the computer. It has to be asked again. */
  Ended,

  /** The connection broke. */
  Lost,
}

/** Everything that can be held down on the computer. There's no way to type. */
enum class Press { Click, RightClick, Next, Back }

/** The way to the computer for what fingers do on the remote's screen. Distances are in points, right and down. */
interface Wire {
  fun movePointer(dx: Float, dy: Float)

  /** The fingers moved this far. The computer decides which way its page goes. */
  fun scroll(dx: Float, dy: Float)

  fun press(what: Press, isDown: Boolean)

  /** A finger is still on something that's held. Said twice a second, or the computer lets go of it. */
  fun stillDown()
}

/** How a file came to move. What's explained once under a file goes by this. */
enum class Way {
  /** Picked in the app, not shared from another one. */
  Picked,

  /** The computer asked, and someone answered. */
  Answered,

  /** The same, but with the app closed. The question was in a notification. */
  AnsweredLater,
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
  /** Where a file from the computer was saved, once it's here. A folder has none. */
  val saved: Uri? = null,
  /** Null when there's nothing to say about it: it was shared, or taken without a question. */
  val way: Way? = null,
)

/**
 * Everything the screens know about the outside world, and everything they can ask for. The
 * values are Compose state, so the screens follow them by themselves.
 */
@Stable
interface Bridge : Wire {
  /** Whether it's known if this phone has a computer. Until then there's nothing to show. */
  val isReady: Boolean get() = true

  /** The engine couldn't load or start, so nothing works. [startAgain] is the way out. */
  val cannotStart: Boolean get() = false

  /** Computers that can be connected with, nearest first. */
  val nearby: List<Computer>

  /** The number that the computer shows too, from when it was tapped here until its person has answered. */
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

  /** Whether this phone stays connected while the app is closed. On from the start, and null only without a computer. */
  val connectsByItself: Boolean?

  /**
   * The page with what staying connected and alerts need is still to be read, until
   * [permissionsRead]. It's only due for someone who paired before the first start asked for all
   * of that. Pairing leads straight to Home now.
   */
  val permissionsDue: Boolean get() = false

  fun permissionsRead() = Unit

  /**
   * Whether files from this computer are taken without a question. On from the start. It belongs
   * to the computer, like every choice about one: switched off for this one, it's on for another,
   * and off again when this one is paired again.
   */
  val takesWithoutAsking: Boolean

  /**
   * Whether this phone's notifications also show on the computer. That takes two things: it's
   * switched on here, and the phone lets SyncBridge read notifications.
   */
  val showsAlerts: Boolean

  /** They're switched on here, as they are from the start, but the phone doesn't let SyncBridge read notifications. */
  val alertsNeedAccess: Boolean get() = false

  /** Whether the phone lets SyncBridge read notifications, switched on here or not. */
  val canReadAlerts: Boolean get() = false

  /** Someone at the computer would like this phone's alerts there, and nobody here has answered yet. */
  val alertsAsked: Boolean get() = false

  /** A web address the computer would like opened here, and nobody here has answered yet. */
  val linkAsked: LinkAsked? get() = null

  /** Only for the one with this [id]. Opening it is up to the screen. */
  fun answerLink(id: Long, opens: Boolean) = Unit

  /** The computer's person is looking for this phone, and it rings. */
  val isRinging: Boolean get() = false

  /** What the phone's own setting makes of it. On silent there's nothing to hear. */
  val ringsHow: RingHow get() = RingHow.Sounds

  /** Whether the computer may do that. A choice about that computer, on from the start. */
  val mayRing: Boolean get() = true

  fun letRing(on: Boolean) = Unit

  fun stopRinging() = Unit

  /** Shows that alerts really arrive. Null until the first one went. */
  val lastAlert: LastAlert? get() = null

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
  val clip: String? get() = clips.firstOrNull { it.isFromComputer }?.takeIf { it.picture == null }?.text

  /** Why the last text couldn't be sent. */
  val clipProblem: String?

  val remote: Remote

  /**
   * Opens the remote, if the computer allows it. Only while its screen is showing.
   */
  fun openRemote()

  /** Whether a question would get through. For a while after a no, the computer says no by itself. It says how long. */
  val canAskRemote: Boolean get() = true

  /** Asks the person at the computer to allow it. Only after a tap. With a yes, it opens. */
  fun askRemote()

  /** The screen is gone. The computer lets go of everything that was held down. */
  fun closeRemote()

  /** Whether the computer can type what this phone sends it. An older one can't, and doesn't say. */
  val takesText: Boolean get() = false

  /** Types this on the computer. A new line is Enter. All of it goes, or none, and then this is false. */
  suspend fun type(text: String): Boolean = false

  /** Presses Backspace there, this many times. The same goes for what it says. */
  suspend fun erase(times: Int): Boolean = false

  /** Whether the computer has media keys to press, and whether it draws a spot around its pointer. */
  val takesMedia: Boolean get() = false
  val showsSpot: Boolean get() = false

  /** How loud the computer plays, from 0 to 100, and whether its sound is off. Null when it can't tell, and then neither can be set. */
  val volume: Int? get() = null
  val isMuted: Boolean get() = false

  /** Presses this once. */
  fun media(what: Media) = Unit

  fun setVolume(level: Int) = Unit

  fun mute(on: Boolean) = Unit

  /** The bright spot around the computer's pointer. It's off again when the remote closes. */
  fun showSpot(on: Boolean) = Unit

  /** Whether two fingers move the page itself, as on this phone, and not the way a mouse wheel does. */
  val scrollsNaturally: Boolean get() = true
  val pointerSpeed: PointerSpeed get() = PointerSpeed.Medium

  fun scrollNaturally(on: Boolean) = Unit

  fun choosePointerSpeed(speed: PointerSpeed) = Unit

  /** Tries to start the engine once more, after [cannotStart]. */
  fun startAgain() = Unit

  /** Looks for computers nearby, or stops. While it looks, computers can find this phone too. */
  fun setLooking(on: Boolean)

  fun connect(to: Computer)

  /** Pairs with the computer whose QR code said this. */
  fun useCode(code: String)

  /**
   * The way out while the number shows: ends connecting. [number] is the one that was on the screen.
   * There's no yes to say here. The tap on the computer was it.
   */
  fun refuseNumber(number: String)

  /** [problem], or that the computer disconnected, has been read. */
  fun forgetProblem()

  fun setConnectsByItself(always: Boolean)

  fun disconnect()

  /** Looks for the computer again, when it was away. */
  fun tryAgain()

  /** [isPicked] when they were picked in the app, and not shared from another one. */
  fun send(files: List<Uri>, isPicked: Boolean = false)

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

  /** Whether the computer takes a picture on its clipboard, and how large one can be, in bytes. */
  val takesPictures: Boolean get() = false

  /** Whether the computer has said yet what it can do. That comes a moment after it's here. */
  val saidWhatItCan: Boolean get() = true
  val mostPictureBytes: Long get() = 0

  /** The picture that's on its way to the computer. How far it is isn't known. */
  val pictureGoing: Picture? get() = null

  /** The last one that didn't make it. [clipProblem] says why. */
  val pictureFailed: Picture? get() = null

  /** Sends a picture that was copied on this phone, to paste on the computer. */
  fun sendPicture(picture: Picture, isPrivate: Boolean = false) = Unit

  /** Puts a picture from the computer on this phone's clipboard. */
  fun copyPicture(picture: Picture) = Unit

  /** Forgets everything in [clips]. */
  fun clearClips()

  fun syncClipboard(on: Boolean)

  fun takeWithoutAsking(on: Boolean)

  fun showAlerts(on: Boolean)

  /**
   * Answers [alertsAsked]. A yes switches alerts on, and a no switches them off. The computer only hears it once the phone lets
   * SyncBridge read notifications too, so after a yes without that, the page for it has to be opened.
   */
  fun answerAlerts(yes: Boolean) = Unit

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
  override val remote = Remote.Off

  override fun openRemote() = Unit
  override fun askRemote() = Unit
  override fun closeRemote() = Unit
  override fun movePointer(dx: Float, dy: Float) = Unit
  override fun scroll(dx: Float, dy: Float) = Unit
  override fun press(what: Press, isDown: Boolean) = Unit
  override fun stillDown() = Unit
  override fun setLooking(on: Boolean) = Unit
  override fun connect(to: Computer) = Unit
  override fun useCode(code: String) = Unit
  override fun refuseNumber(number: String) = Unit
  override fun forgetProblem() = Unit
  override fun setConnectsByItself(always: Boolean) = Unit
  override fun disconnect() = Unit
  override fun tryAgain() = Unit
  override fun send(files: List<Uri>, isPicked: Boolean) = Unit
  override fun sendClip(text: String, copiedAt: Long?, isPrivate: Boolean) = Unit
  override fun clearClips() = Unit
  override fun syncClipboard(on: Boolean) = Unit
  override fun takeWithoutAsking(on: Boolean) = Unit
  override fun showAlerts(on: Boolean) = Unit
  override fun answerOffer(id: Long, accept: Boolean) = Unit
  override fun cancel(id: Long) = Unit
  override fun resend(id: Long) = Unit
}
