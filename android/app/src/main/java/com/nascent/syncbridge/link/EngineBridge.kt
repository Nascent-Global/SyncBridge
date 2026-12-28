package com.nascent.syncbridge.link

import android.app.NotificationManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.ContentResolver
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.MediaScannerConnection
import android.net.ConnectivityManager
import android.net.Network
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.BatteryManager
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.ParcelFileDescriptor
import android.os.StatFs
import android.os.SystemClock
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.provider.Settings
import android.service.notification.NotificationListenerService
import android.text.format.Formatter
import android.util.Log
import androidx.annotation.StringRes
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.FileProvider
import com.nascent.syncbridge.MainActivity
import com.nascent.syncbridge.R
import com.nascent.syncbridge.clipboard.PictureShelf
import com.nascent.syncbridge.clipboard.PictureTrip
import com.nascent.syncbridge.clipboard.mayTake
import com.nascent.syncbridge.clipboard.previewOf
import com.nascent.syncbridge.engine.Computer as EngineComputer
import com.nascent.syncbridge.engine.Engine
import com.nascent.syncbridge.engine.EngineEvent
import com.nascent.syncbridge.engine.EngineException
import com.nascent.syncbridge.engine.MediaKey
import com.nascent.syncbridge.engine.Problem as EngineProblem
import com.nascent.syncbridge.engine.RemoteAnswer
import com.nascent.syncbridge.engine.RemoteButton
import com.nascent.syncbridge.engine.RemoteKey
import com.nascent.syncbridge.engine.RemoteProblem
import com.nascent.syncbridge.engine.TypingKey
import com.nascent.syncbridge.engine.maxPictureBytes
import java.io.File
import java.io.FileNotFoundException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

private const val TAG = "SyncBridge"

/** How often to ask the engine what happened, while files move and otherwise. */
private const val BUSY = 33L
private const val QUIET = 150L

/** The same while no screen is showing. Nothing needs to look smooth then. */
private const val UNSEEN = 1000L

/** How long a file waits for the computer to answer, when the app has only just opened. */
private const val A_MOMENT = 8_000L

/** A file that takes longer than this to say its name goes on the list without one. */
private const val SLOW = 1_000L

/** How long something that was copied is kept, and how many of them at most. */
private const val CLIP_LASTS = 3 * 60 * 60 * 1000L
private const val MOST_CLIPS = 50

const val SETTINGS = "settings"
const val BY_ITSELF = "connects_by_itself"
private const val COPIED_UP_TO = "copied_up_to"
private const val SYNCS_CLIPBOARD = "syncs_clipboard"
private const val TAKES_WITHOUT_ASKING = "takes_without_asking"
private const val SHOWS_ALERTS = "shows_alerts"
private const val NATURAL_SCROLLING = "natural_scrolling"
private const val POINTER_SPEED = "pointer_speed"
private const val MAY_RING = "may_ring"
private const val LAST_ALERT = "last_alert"

/**
 * The computer that's being disconnected, by its fingerprint: written down before its choices lose
 * their owner, and cleared once the engine was told. A start that finds it finishes the leaving.
 */
private const val LEAVING = "leaving"

/** What was chosen before everything was on from the start has been switched on, once. */
private const val ON_FROM_START = "on_from_start"

/** Whose choices the settings above are, by its fingerprint, and those of the computers that were here before. */
private const val CHOICES_OF = "choices_of"
private const val KNOWN_COMPUTERS = "known_computers"
private const val LAST_ALERT_APP = "last_alert_app"

/** A picture is 5 MB at most. After this long on its way, it isn't going to arrive. */
private const val LONGEST_TRIP = 2 * 60_000L

/** After this long without the computer, say that it's away. The engine keeps trying anyway. */
private const val GIVE_UP = 12_000L

/** Where files from the computer go, inside the phone's shared storage. */
private val SAVED_IN = "${Environment.DIRECTORY_DOWNLOADS}/SyncBridge"

/** Something on this phone went wrong, and [words] says what, in the phone's language. */
private class Trouble(@param:StringRes val words: Int) : Exception()

/** Text or a picture on its way to the computer, when it was copied, if that's known, and whether it was marked as private. */
private class OnItsWay(val text: String, val copiedAt: Long?, val isPrivate: Boolean, val picture: Picture? = null)

/**
 * The real thing: joins the screens to the engine, which is written in Rust and shared with the
 * desktop app. Requests go down to it on one background thread, so they keep their order. What
 * happened comes back up by asking a few times a second, and lands in Compose state on the main
 * thread.
 */
class EngineBridge(private val context: Context) : Bridge {
  override var nearby by mutableStateOf(emptyList<Computer>())
    private set
  override var number by mutableStateOf<Comparing?>(null)
    private set
  override var problem by mutableStateOf<Problem?>(null)
    private set
  override var problemWith by mutableStateOf<String?>(null)
    private set
  override var leftBy by mutableStateOf<String?>(null)
    private set
  override var computer by mutableStateOf<Computer?>(null)
    private set
  override var reach by mutableStateOf(Reach.Reconnecting)
    private set
  override var connectsByItself by mutableStateOf<Boolean?>(null)
    private set
  override var transfers by mutableStateOf(emptyList<Transfer>())
    private set
  override var clips by mutableStateOf(emptyList<Clip>())
    private set
  override var hereSince by mutableStateOf<Long?>(null)
    private set
  override var lastHere by mutableStateOf<Long?>(null)
    private set
  override var syncsClipboard by mutableStateOf(true)
    private set
  override var takesWithoutAsking by mutableStateOf(false)
    private set

  /** Switched on in Settings. It only does something while the phone allows it, too. */
  private var wantsAlerts by mutableStateOf(false)

  /**
   * Whether the phone lets SyncBridge read notifications: what Android's own list of allowed apps
   * says. Not whether the listener happens to be attached right now. Android can set the listener
   * aside while the access stays given, and the app asks for that itself after it was stopped; a
   * screen that went by the attachment then said "not allowed" about something that was allowed.
   */
  override val canReadAlerts: Boolean get() = readsAlerts
  private var readsAlerts by mutableStateOf(false)

  /** Whether Android has the listener attached, so that notifications really arrive here. */
  private var isListening = false

  /** [AlertListener] says when Android attached it or took it away. */
  fun listenerChanged(isAttached: Boolean) {
    isListening = isAttached
    lookAtAlertAccess()
  }

  /**
   * Looks again at what Android allows, because it can change in Android's settings at any time.
   * If the access is given and the listener isn't attached, Android is asked to attach it: it
   * doesn't by itself once the listener was set aside.
   */
  fun lookAtAlertAccess() {
    val isAllowed = isAllowedToReadAlerts()
    if (isAllowed != readsAlerts) {
      readsAlerts = isAllowed
      tellAboutAlerts()
    }
    if (isAllowed && !isListening) {
      runCatching { NotificationListenerService.requestRebind(ComponentName(context, AlertListener::class.java)) }
    }
  }

  private fun isAllowedToReadAlerts() =
    Settings.Secure.getString(context.contentResolver, "enabled_notification_listeners")
      ?.contains(context.packageName + "/") == true
  private val alerts = AlertsTalk(
    tell = { isOn -> ask { it.setAlertsOn(isOn) } },
    answer = { yes -> ask { it.answerAlerts(yes) } },
  )
  override val alertsAsked get() = alerts.isAsked

  /** What the computer was last told that this app can do. */
  private var toldCan: List<Boolean>? = null

  /** Takes a notification off this phone by its key. [AlertListener] sets this while Android lets it. */
  var closeAlert: ((String) -> Unit)? = null
  override var linkAsked by mutableStateOf<LinkAsked?>(null)
    private set

  /** What became of the last address that was offered, and its number, once it has one. */
  var linkOffer by mutableStateOf<LinkOffer?>(null)
    private set
  private var linkOffered: Long? = null
  override var isRinging by mutableStateOf(false)
    private set
  override var ringsHow by mutableStateOf(RingHow.Sounds)
    private set
  override var mayRing by mutableStateOf(true)
    private set
  private val ringer = Ringer(context)
  private var rangAt = 0L
  private var ringClock: Job? = null
  override val showsAlerts get() = wantsAlerts && canReadAlerts
  override val alertsNeedAccess get() = wantsAlerts && !canReadAlerts
  override var lastAlert by mutableStateOf<LastAlert?>(null)
    private set

  /** How fast the last file went, in bytes a second. */
  private var speed by mutableStateOf<Long?>(null)

  /** What the computer last said about itself. It says so again every minute or so. */
  private var details by mutableStateOf<EngineEvent.Details?>(null)
  override val facts: List<Fact>
    get() {
      val about = details
      fun size(bytes: ULong) = Formatter.formatShortFileSize(context, bytes.toLong())
      fun share(part: ULong, all: ULong) = (part.toFloat() / all.toFloat()).coerceIn(0f, 1f)
      return listOfNotNull(
        about?.os?.let { Fact(FactKind.Os, it) },
        about?.model?.let { Fact(FactKind.Model, it) },
        about?.chip?.let { Fact(FactKind.Chip, it) },
        about?.memoryUsed?.let { used ->
          about.memoryAll?.let { all -> Fact(FactKind.Memory, context.getString(R.string.fact_memory_value, size(used), size(all)), share(used, all)) }
        },
        about?.diskFree?.let { free ->
          about.diskAll?.let { all -> Fact(FactKind.Disk, context.getString(R.string.fact_disk_value, size(free), size(all)), 1f - share(free, all)) }
        },
        about?.battery?.let { percent ->
          val words = if (about.isCharging) R.string.fact_battery_charging else R.string.fact_battery_value
          Fact(FactKind.Battery, context.getString(words, percent.toInt()), percent.toInt() / 100f)
        },
        about?.uptime?.let { Fact(FactKind.Uptime, upFor(it.toLong())) },
        speed?.let { Fact(FactKind.Link, context.getString(R.string.fact_link_value, Formatter.formatShortFileSize(context, it))) },
        about?.version?.let { Fact(FactKind.Version, it) },
      )
    }

  /** Like "3 days, 4 hours": the two largest parts, or one when it's less than an hour. */
  private fun upFor(seconds: Long): String {
    val res = context.resources
    val (days, hours, minutes) = Triple((seconds / 86_400).toInt(), (seconds % 86_400 / 3_600).toInt(), (seconds % 3_600 / 60).toInt())
    val inDays = res.getQuantityString(R.plurals.fact_days, days, days)
    val inHours = res.getQuantityString(R.plurals.fact_hours, hours, hours)
    val inMinutes = res.getQuantityString(R.plurals.fact_minutes, minutes, minutes)
    return when {
      days > 0 -> context.getString(R.string.fact_two_parts, inDays, inHours)
      hours > 0 -> context.getString(R.string.fact_two_parts, inHours, inMinutes)
      else -> inMinutes
    }
  }

  /** When each file started to move, to work out how fast it went. */
  private val movingSince = mutableMapOf<Long, Long>()
  override var clipProblem by mutableStateOf<String?>(null)
    private set

  override var remote by mutableStateOf(Remote.Off)
    private set

  private var question by mutableStateOf(RemoteQuestion())
  override val canAskRemote get() = question.canAsk
  private var untilCanAsk: Job? = null
  override val takesMedia get() = details?.takesMedia == true
  override val showsSpot get() = details?.showsSpot == true
  override val volume get() = details?.volume?.toInt()
  override val isMuted get() = details?.isMuted == true
  override var scrollsNaturally by mutableStateOf(true)
    private set
  override var pointerSpeed by mutableStateOf(PointerSpeed.Medium)
    private set
  override val saidWhatItCan get() = details != null
  override val takesPictures get() = details?.takesPictures == true
  override val mostPictureBytes by lazy { runCatching { maxPictureBytes().toLong() }.getOrDefault(0) }
  private val trip = PictureTrip()
  override val pictureGoing get() = trip.going
  override val pictureFailed get() = trip.failed
  private var tripClock: Job? = null

  /** Where the picture on this phone's clipboard is, for the apps that paste it. One thing at a time happens there. */
  private val shelf = PictureShelf(File(context.cacheDir, "clipboard-picture"))
  private val shelving = Dispatchers.IO.limitedParallelism(1)

  /** Goes up with each picture from the computer, and when they're forgotten. Only the newest one counts. */
  @Volatile
  private var newestPicture = 0
  override var isReady by mutableStateOf(false)
    private set
  override var cannotStart by mutableStateOf(false)
    private set

  /** Whether only a new run of the app can help: Android tries to load a library once in each run. */
  private var needsNewRun = false

  /** Whether a screen of the app is showing. Without one, the engine is asked less often. */
  var isWatched = false

  private val main = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
  private val work = Dispatchers.IO.limitedParallelism(1)
  private val settings = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private var engine: Engine? = null

  /** The engine, once it's running and `computer` is known. Null if it didn't start. */
  private var running = CompletableDeferred<Engine?>()
  private val isHere = MutableStateFlow(false)

  /** Files that are still waiting to be offered to the computer. */
  private val offering = mutableMapOf<Long, Job>()

  /**
   * The ones of those that aren't on the list yet, because their name isn't known, and when they
   * were picked. They can be stopped all the same.
   */
  private var unlisted by mutableStateOf(emptyMap<Long, Long>())
  private var isLooking = false

  /** Whether a pairing was started here, and isn't over. */
  private var isPairing = false

  /**
   * Goes up each time the computer is forgotten here. What the engine reported before that, but is
   * only read afterwards, is about a computer that's gone.
   */
  private var age = 0
  private var givingUp: Job? = null

  /** What each file on the list came from, or goes into. */
  private val files = mutableMapOf<Long, Uri>()

  /** Texts on their way to the computer, by the number the engine gave them. */
  private val sending = mutableMapOf<Long, OnItsWay>()
  private var nextClip = 1L

  /** For files that failed before the engine gave them a number. */
  private var ownIds = -1L

  /** Clears away what an earlier run left half-saved. A new file waits for this before it's saved. */
  private val tidying: Job

  /** Lets the computer's "where are you?" reach this phone. Android drops such messages otherwise. */
  private val multicast =
    context.getSystemService(WifiManager::class.java).createMulticastLock("syncbridge").apply { setReferenceCounted(false) }

  init {
    // What's kept is the paired computer's, written when it was paired: see `chooseFor`. Where
    // nothing is kept there's no computer, and without one neither of these two is on. A computer
    // never starts from here. Its start is `Choices.forAnother`, with everything on.
    if (settings.contains(BY_ITSELF)) connectsByItself = settings.getBoolean(BY_ITSELF, true)
    syncsClipboard = settings.getBoolean(SYNCS_CLIPBOARD, true)
    takesWithoutAsking = settings.getBoolean(TAKES_WITHOUT_ASKING, false)
    wantsAlerts = settings.getBoolean(SHOWS_ALERTS, false)
    mayRing = settings.getBoolean(MAY_RING, true)
    scrollsNaturally = settings.getBoolean(NATURAL_SCROLLING, true)
    pointerSpeed = PointerSpeed.entries.firstOrNull { it.name == settings.getString(POINTER_SPEED, null) } ?: PointerSpeed.Medium
    if (settings.contains(LAST_ALERT)) lastAlert = LastAlert(settings.getLong(LAST_ALERT, 0), settings.getString(LAST_ALERT_APP, null).orEmpty())
    // The phone keeps the apps it allows in one list.
    readsAlerts = isAllowedToReadAlerts()
    // What an earlier run of the app left behind can't be answered or finished any more.
    Notices.forgetLeftovers(context)
    tidying = main.launch(Dispatchers.IO) { forgetHalfSaved() }
    start()
  }

  private fun start() {
    main.launch {
      val started = withContext(work) {
        runCatching {
          val folder = File(context.filesDir, "engine").apply { mkdirs() }
          val name = Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL
          Engine(folder.path, name, "${Build.MANUFACTURER} ${Build.MODEL}").also { Log.i(TAG, "This phone is ${it.fingerprint()}") }
        }
      }
      val engine = started.getOrElse {
        Log.e(TAG, "The engine didn't start", it)
        needsNewRun = it is LinkageError
        cannotStart = true
        reach = Reach.Away
        isReady = true
        running.complete(null)
        return@launch
      }
      this@EngineBridge.engine = engine
      var paired = withContext(work) { engine.computer() }
      // Someone disconnected this computer, and the app ended before the engine heard of it. The
      // leaving is finished now. If that doesn't work, it's still leaving, and gets nothing.
      val leaving = settings.getString(LEAVING, null)
      var isLeaving = false
      if (leaving != null) {
        if (paired?.id == leaving) {
          paired = withContext(work) {
            runCatching { engine.disconnect() }.onFailure { Log.w(TAG, "The engine couldn't forget the computer", it) }
            // It forgot this with the computer.
            runCatching { engine.setAlertsOn(false) }
            engine.computer()
          }
          isLeaving = paired?.id == leaving
        }
        if (!isLeaving) settings.edit().remove(LEAVING).apply()
      }
      val hasOwner = settings.contains(CHOICES_OF)
      when {
        // Also when the app died right after the engine had paired: then the choices are still
        // nobody's, and the computer gets now what it would have got then, "All set" included.
        hasOwner || isUnseenPairing(paired != null, hasOwner, settings.getBoolean(ON_FROM_START, false), isLeaving) -> chooseFor(paired?.id)
        // Without a name on them, on a phone from before they had one, the choices are this computer's.
        paired != null -> settings.edit().putString(CHOICES_OF, paired.id).apply()
      }
      turnOnOnce(hasComputer = paired != null)
      belongTo(paired?.let(::computerOf))
      isReady = true
      running.complete(engine)
      tellAboutAlerts()
      if (isLooking) ask { it.look() }
      watchNetwork()
      main.launch { forgetOldClips() }
      main.launch { keepTellingAboutThisPhone() }
      listen(engine)
    }
  }

  /**
   * After the engine didn't start. When its library didn't load, trying again in this run can't
   * help, so the app closes and opens anew. Otherwise it's only started once more.
   */
  override fun startAgain() {
    if (!cannotStart) return
    if (needsNewRun) {
      context.startActivity(Intent.makeRestartActivityTask(ComponentName(context, MainActivity::class.java)))
      Runtime.getRuntime().exit(0)
    }
    cannotStart = false
    isReady = false
    running = CompletableDeferred()
    start()
  }

  private suspend fun listen(engine: Engine) {
    while (true) {
      val before = age
      val (events, found) = withContext(work) {
        engine.events() to if (isLooking) engine.nearby() else emptyList()
      }
      if (age == before) events.forEach(::handle)
      val now = found.map(::computerOf)
      if (now != nearby) nearby = now
      delay(
        when {
          transfers.any { it.status is Status.Moving } || remote == Remote.Asking || remote == Remote.On -> BUSY
          isWatched -> QUIET
          else -> UNSEEN
        },
      )
    }
  }

  private fun handle(event: EngineEvent) {
    when (event) {
      // It only comes after a computer was tapped here, and the engine has said this phone's yes to
      // it already. So it's shown as waiting for the computer's person, and no answer goes from here.
      is EngineEvent.Number -> {
        forgetProblem()
        number = Comparing(event.number, event.name)
      }
      // It can also come after a no, or after leaving the screen: then it had worked just before,
      // the computer counts on it, and so it counts here.
      is EngineEvent.Paired -> {
        number = null
        isPairing = false
        // Whatever was being disconnected, this one is here to stay.
        isGone()
        forgetProblem()
        // The engine counts files from 0 again for each pairing. What's on the list belongs to
        // the computer before, and would be mistaken for this one's.
        forgetTransfers()
        // What this phone copied before it knew this computer isn't for it, unless someone taps.
        copiedUpTo = System.currentTimeMillis()
        // Neither is anything that was shared with the one before, or allowed for it. A computer that
        // was here before gets back what was chosen for it. Any other starts anew, with everything on,
        // or the first one with what "All set" left on. Either way it goes straight to Home.
        remember(null)
        forgetQuestions()
        chooseFor(event.computer.id)
        clips = emptyList()
        details = null
        belongTo(computerOf(event.computer))
      }
      is EngineEvent.PairingFailed -> {
        Log.w(TAG, "Pairing failed: ${event.reason}")
        number?.let { problemWith = it.name }
        number = null
        // It was over here already, and the app left the screen meanwhile. That's no news to anyone here.
        val endedHere = !isPairing && !isLooking
        isPairing = false
        // With a computer already, that one stays, and a sheet says what went wrong.
        if (!endedHere) problem = when (event.why) {
          EngineProblem.DECLINED -> Problem.Declined
          EngineProblem.NO_ANSWER -> Problem.NoAnswer
          EngineProblem.BAD_CODE -> Problem.BadCode
          EngineProblem.UNREACHABLE -> Problem.Unreachable
          EngineProblem.OTHER -> Problem.Other
        }
      }
      EngineEvent.Forgotten -> wasLeft()
      EngineEvent.Here -> {
        givingUp?.cancel()
        reach = Reach.Here
        isHere.value = true
        if (hereSince == null) hereSince = System.currentTimeMillis()
        tellAboutThisPhone()
      }
      EngineEvent.Away -> waitForComputer()
      is EngineEvent.Stopped -> {
        // Trying again starts a new connection, and nothing that was open on this one counts there.
        alerts.over()
        forgetQuestions()
        Log.w(TAG, "The connection stopped: ${event.reason}")
        givingUp?.cancel()
        reach = Reach.Away
        isHere.value = false
        left()
      }
      is EngineEvent.Offered -> {
        transfers = listOf(
          Transfer(event.id, event.name, event.size.toLong(), Direction.ToPhone, Status.Offered, files = event.files?.toInt(), way = wayNow()),
        ) + transfers
        // Everything from this computer is taken, unless that was switched off for it.
        if (takesWithoutAsking) answerOffer(event.id, true)
      }
      is EngineEvent.Progress -> {
        movingSince.getOrPut(event.id) { System.currentTimeMillis() }
        set(event.id, Status.Moving(event.bytes.toLong()))
      }
      is EngineEvent.Sent -> {
        measure(event.id)
        set(event.id, Status.Finished)
      }
      is EngineEvent.Saved -> {
        measure(event.id)
        // A folder was written by the engine itself, so Android has to be told to look at it.
        if (transfers.any { it.id == event.id && it.files != null }) {
          MediaScannerConnection.scanFile(context, arrayOf(received().path), null, null)
        }
        val saved = files.remove(event.id)
        if (saved == null) {
          // A folder: the engine knows where it is, and there's no single address for it.
          set(event.id, Status.Finished)
        } else {
          // Other apps can see it from now on. Only then is it really here: a file that stays
          // hidden is no use to anyone, so it's thrown away and the list says it failed.
          main.launch {
            val isShown = withContext(Dispatchers.IO) {
              val done = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
              runCatching { context.contentResolver.update(saved, done, null, null) > 0 }.getOrDefault(false)
                .also { shown -> if (!shown) runCatching { context.contentResolver.delete(saved, null, null) } }
            }
            if (isShown) {
              // Its address stays with it, so that it can be opened from the list.
              transfers = transfers.map { if (it.id == event.id) it.copy(status = Status.Finished, saved = saved) else it }
            } else {
              set(event.id, Status.Stopped(context.getString(R.string.problem_not_saved)))
            }
          }
        }
      }
      // What comes after the screen has gone is about a remote that nobody is waiting for.
      EngineEvent.RemoteOpened -> if (remote != Remote.Off) remote = Remote.On
      is EngineEvent.RemoteRefused -> if (remote != Remote.Off) remote = when (event.why) {
        // Someone who left the screen and came back is still waiting for the same answer.
        RemoteProblem.NOT_ALLOWED -> question.whyNot
        RemoteProblem.TOO_OLD -> Remote.TooOld
        RemoteProblem.AWAY -> Remote.NoAnswer
      }
      is EngineEvent.RemoteAnswered -> {
        question = question.answered(event.answer, event.wait)
        waitToAsk(event.wait.toLong())
        // Nothing opens while the screen is gone. It does when it's back.
        if (remote != Remote.Off) when (event.answer) {
          // It may have opened already, when it was allowed there in another way.
          RemoteAnswer.YES -> if (remote != Remote.On && remote != Remote.Asking) openRemote()
          RemoteAnswer.NO -> remote = Remote.SaidNo
          RemoteAnswer.NO_ANSWER -> remote = Remote.Unanswered
          RemoteAnswer.TOO_OLD -> remote = Remote.TooOld
          RemoteAnswer.AWAY -> remote = Remote.NoAnswer
        }
      }
      // While it's being opened anew, this is still about the one before.
      is EngineEvent.RemoteClosed -> if (remote == Remote.On) remote = if (event.byComputer) Remote.Ended else Remote.Lost
      is EngineEvent.Details -> {
        val before = details?.allowsRemote
        details = event
        // It was allowed on the computer while the tab here says that it isn't. Then nobody has to ask.
        if (triesAgain(remote, before, event.allowsRemote)) openRemote()
        offerOpening()
      }
      EngineEvent.AlertsAsked -> alerts.asked(showsAlerts)
      EngineEvent.AlertsAskOver -> alerts.over()
      is EngineEvent.Picture -> takePicture()
      is EngineEvent.AddressAsked -> linkAsked = LinkAsked(event.id, event.address.text)
      is EngineEvent.AddressAskOver -> if (linkAsked?.id == event.id) linkAsked = null
      is EngineEvent.AddressAnswered -> if (event.id == linkOffered) linkOffer = when (event.answer) {
        RemoteAnswer.YES -> LinkOffer.Opened
        RemoteAnswer.NO -> LinkOffer.SaidNo
        RemoteAnswer.NO_ANSWER -> LinkOffer.Unanswered
        RemoteAnswer.TOO_OLD -> LinkOffer.TooOld
        RemoteAnswer.AWAY -> LinkOffer.Away
      }
      is EngineEvent.AlertClosed -> if (showsAlerts) closeAlert?.invoke(event.key.text)
      EngineEvent.RingStart -> ring()
      EngineEvent.RingStop -> stopRing(endedThere(SystemClock.elapsedRealtime() - rangAt))
      is EngineEvent.Clip -> {
        remember(event.text, isFromComputer = true)
        copiedUpTo = System.currentTimeMillis()
        // With sync on it's ready to paste right away. Writing the clipboard is allowed in the
        // background, only reading it isn't.
        if (syncsClipboard) {
          runCatching {
            val clipboard = context.getSystemService(ClipboardManager::class.java)
            clipboard.setPrimaryClip(ClipData.newPlainText(context.getString(R.string.app_name), event.text))
          }
        }
      }
      is EngineEvent.ClipSent -> sending.remove(event.id)?.let {
        if (it.picture != null) {
          remember(it.picture, isFromComputer = false, it.isPrivate)
          trip.arrived(it.picture)
        } else {
          remember(it.text, isFromComputer = false, it.isPrivate)
        }
        if (it.copiedAt != null) copiedUpTo = maxOf(copiedUpTo, it.copiedAt)
      }
      is EngineEvent.ClipFailed -> {
        sending.remove(event.id)?.picture?.let(trip::ended)
        clipProblem = event.reason
      }
      is EngineEvent.Failed -> {
        val file = transfers.firstOrNull { it.id == event.id } ?: return
        if (file.direction == Direction.ToPhone) forget(file.id)
        set(event.id, Status.Stopped(event.reason))
      }
    }
  }

  /**
   * The computer disconnected this phone. That does what the button here does, and says so: on the
   * screen for connecting, and with the app closed in a notification.
   */
  private fun wasLeft() {
    val gone = computer ?: return
    val engine = engine ?: return
    leaving(gone)
    forgetComputer()
    leftBy = gone.name
    if (!isWatched) Notices(context).left(gone.name)
    val before = age
    main.launch {
      val late = withContext(work) {
        // A computer may have been paired in the meantime, also the same one once more. The engine
        // only knows once its events are read, and that pairing must stay.
        val events = engine.events()
        if (events.any { it is EngineEvent.Paired }) {
          isGone()
          return@withContext events
        }
        if (engine.computer()?.id == gone.id) {
          runCatching { engine.disconnect() }.onSuccess { isGone() }.onFailure { Log.w(TAG, "The engine couldn't forget the computer", it) }
          // It forgot this with the computer.
          runCatching { engine.setAlertsOn(false) }
        } else {
          isGone()
        }
        emptyList()
      }
      if (age == before) late.forEach(::handle)
    }
  }

  override fun setLooking(on: Boolean) {
    if (on == isLooking) return
    isLooking = on
    holdMulticast()
    if (!on) nearby = emptyList()
    ask { if (on) it.look() else it.stopLooking() }
  }

  override fun connect(to: Computer) = pair(Problem.Unreachable, to.name) { it.connect(to.id) }

  /**
   * Every code comes through here, from the scanner and from a link that someone said yes to.
   * Nothing leaves the network, so one that points anywhere but a local address is turned down
   * before the engine sees it.
   */
  override fun useCode(code: String) {
    if (localHostOf(code) == null) refuseCode() else pair(Problem.BadCode, null) { it.useCode(code) }
  }

  /** Turns a code down without using it. That's said like anything else that goes wrong with connecting. */
  fun refuseCode() {
    Log.w(TAG, "A code was refused: it doesn't point at this network")
    main.launch {
      // Not in the middle of connecting another way, which this must not disturb.
      running.await()
      if (number == null && !isPairing) {
        forgetProblem()
        problem = Problem.Outside
      }
    }
  }

  override fun forgetProblem() {
    problem = null
    problemWith = null
    if (leftBy != null) Notices.forgetLeft(context)
    leftBy = null
  }

  /** Starts pairing with the computer called [name], if that's known. [otherwise] is what's wrong when it can't even start. */
  private fun pair(otherwise: Problem, name: String?, start: (Engine) -> Unit) {
    forgetProblem()
    problemWith = name
    isPairing = true
    main.launch {
      // A code that opened the app arrives before the engine runs.
      val engine = running.await()
      val started = withContext(work) { runCatching { start(engine ?: error("The engine isn't running")) } }
      started.onFailure {
        Log.w(TAG, "Pairing didn't start", it)
        number = null
        isPairing = false
        problem = otherwise
      }
    }
  }

  override fun refuseNumber(number: String) {
    // By now another one can be there, and this no isn't for that.
    if (this.number?.number == number) isPairing = false
    this.number = this.number?.refused(number)
    // A no is all the engine is ever told about a number. It said the yes itself when the number came.
    ask { it.answerNumber(number, false) }
  }

  override fun setConnectsByItself(always: Boolean) {
    connectsByItself = always
    settings.edit().putBoolean(BY_ITSELF, always).apply()
  }

  /**
   * Once, on the first start of the version in which everything is on from the start: the computer
   * that's paired, and the ones that are remembered, have their files taken without asking from now
   * on, and the phone stays connected to them unless someone had chosen "Only while SyncBridge is
   * open". It's written down that this was done, so it never happens again, and whatever someone
   * switches off afterwards stays off. Without a computer the choices here are nobody's, and stay.
   */
  private fun turnOnOnce(hasComputer: Boolean) {
    if (settings.getBoolean(ON_FROM_START, false)) return
    if (hasComputer) {
      val listener = AlertChoices(context)
      val now = Choices(connectsByItself, takesWithoutAsking, wantsAlerts, listener.onlyLocked, listener.quiet, syncsClipboard, mayRing).turnedOn()
      connectsByItself = now.byItself
      takesWithoutAsking = now.takesWithoutAsking
    }
    settings.edit().apply {
      if (hasComputer) putBoolean(BY_ITSELF, connectsByItself == true).putBoolean(TAKES_WITHOUT_ASKING, takesWithoutAsking)
      putString(KNOWN_COMPUTERS, Known.from(settings.getString(KNOWN_COMPUTERS, null)).turnedOn().toText())
      putBoolean(ON_FROM_START, true)
    }.apply()
  }

  override fun takeWithoutAsking(on: Boolean) {
    takesWithoutAsking = on
    settings.edit().putBoolean(TAKES_WITHOUT_ASKING, on).apply()
  }

  override fun showAlerts(on: Boolean) {
    wantsAlerts = on
    settings.edit().putBoolean(SHOWS_ALERTS, on).apply()
    if (!on) alerts.switchedOff()
    tellAboutAlerts()
  }

  /** Says how alerts stand, when that has changed. Before the engine runs there's nobody to tell, and it's told as soon as it does. */
  private fun tellAboutAlerts() {
    if (engine == null) return
    alerts.stand(showsAlerts)
    tellWhatItCan()
  }

  /** The computer only offers what this phone says it can do, so this says no more than what works right now. */
  private fun tellWhatItCan() {
    val can = listOf(true, true, showsAlerts, mayRing)
    if (can == toldCan) return
    toldCan = can
    val (opensLinks, takesPictures, closesAlerts, rings) = can
    ask { it.setCan(opensLinks, takesPictures, closesAlerts, rings) }
  }

  override fun answerLink(id: Long, opens: Boolean) {
    if (linkAsked?.id != id) return
    linkAsked = null
    ask { it.answerAddress(id, opens) }
  }

  /** Offers an address that passed the engine's check to the computer. What comes of it is in [linkOffer]. */
  fun offerLink(address: String) {
    linkOffered = null
    linkOffer = LinkOffer.Waiting
    main.launch {
      val engine = running.await()
      // Like a file: shared from another app, SyncBridge may have only just opened.
      if (computer != null && reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
      if (engine == null || computer == null || reach != Reach.Here) {
        linkOffer = LinkOffer.Away
        return@launch
      }
      withContext(work) { runCatching { engine.offerAddress(address) } }
        .onSuccess { linkOffered = it }
        .onFailure { linkOffer = LinkOffer.Away }
    }
  }

  /** The computer's person looks for this phone. It has a clock of its own, in case nothing says when to stop. */
  private fun ring() {
    // Switched off just before the computer heard of that.
    if (!mayRing) return ask { it.ringStopped() }
    ringClock?.cancel()
    rangAt = SystemClock.elapsedRealtime()
    isRinging = true
    ringsHow = ringer.start()
    ringClock = main.launch {
      delay(RINGS_FOR)
      stopRing(RingEnd.Over)
    }
  }

  override fun letRing(on: Boolean) {
    mayRing = on
    settings.edit().putBoolean(MAY_RING, on).apply()
    if (!on) stopRinging()
    tellWhatItCan()
  }

  override fun stopRinging() {
    if (!isRinging) return
    stopRing(RingEnd.StoppedHere)
    ask { it.ringStopped() }
  }

  private fun stopRing(end: RingEnd) {
    if (!isRinging) return
    isRinging = false
    ringClock?.cancel()
    ringer.stop()
    val at = System.currentTimeMillis() - (SystemClock.elapsedRealtime() - rangAt)
    if (leavesNotice(end)) computer?.let { Notices(context).rang(it.name, at, ringsHow) }
  }

  /** The yes only goes once the phone allows it too. See [AlertsTalk]. */
  override fun answerAlerts(yes: Boolean) {
    // They're on from the start, so a no has to switch them off. Otherwise they'd go to the computer
    // after all, as soon as the phone allows it.
    if (alerts.tapped(yes)) showAlerts(yes)
  }

  /**
   * From now on the choices are those for the computer with this [fingerprint], and the ones until
   * now are kept for theirs. Without a computer nothing is allowed. It's always the fingerprint that
   * pairing proved: the engine keeps it, and only connects to that. A computer that was never here
   * starts with everything on. What "All set" left on counts for the next computer that's paired,
   * whichever it is: one that was never here starts with it, and one that's remembered has what
   * was switched off there switched off. Then it's used up: from here on the choices are that computer's.
   */
  private fun chooseFor(fingerprint: String?) {
    val listener = AlertChoices(context)
    val before = Choices(connectsByItself, takesWithoutAsking, wantsAlerts, listener.onlyLocked, listener.quiet, syncsClipboard, mayRing)
    val owner = settings.getString(CHOICES_OF, null)
    val known = Known.from(settings.getString(KNOWN_COMPUTERS, null)).let { if (owner == null) it else it.with(owner, before) }
    // Another computer than the one these choices were: that's a pairing.
    val isPaired = fingerprint != null && fingerprint != owner
    val now = if (fingerprint != null && fingerprint == owner) before else known.choicesFor(fingerprint, before, Start.from(settings.getString(START_CHOICES, null)))
    connectsByItself = now.byItself
    takesWithoutAsking = now.takesWithoutAsking
    wantsAlerts = now.showsAlerts
    syncsClipboard = now.syncsClipboard
    mayRing = now.mayRing
    listener.onlyLocked = now.onlyLocked
    listener.quiet = now.quiet
    settings.edit().apply {
      if (now.byItself == null) remove(BY_ITSELF) else putBoolean(BY_ITSELF, now.byItself)
      putBoolean(TAKES_WITHOUT_ASKING, now.takesWithoutAsking)
      putBoolean(SHOWS_ALERTS, now.showsAlerts)
      putBoolean(SYNCS_CLIPBOARD, now.syncsClipboard)
      putBoolean(MAY_RING, now.mayRing)
      putString(CHOICES_OF, fingerprint)
      putString(KNOWN_COMPUTERS, known.toText())
      if (isPaired) remove(START_CHOICES)
    }.apply()
    // The engine forgets how alerts stand with every computer, so it's told anew, whatever it is.
    if (engine != null) {
      alerts.startOver(showsAlerts)
      tellWhatItCan()
    }
  }

  /**
   * Passes a notification from this phone to the computer. While the computer is away it's
   * dropped: hours later it would be no use there. It's also dropped while another computer is
   * being paired: that one can be there a moment before this hears of it, and was allowed nothing.
   * Says whether it was passed on.
   */
  fun sendAlert(key: String, app: String, title: String, text: String): Boolean {
    if (computer == null || reach != Reach.Here || isPairing) return false
    ask { it.sendAlert(key, app, title, text) }
    remember(LastAlert(System.currentTimeMillis(), app))
    return true
  }

  /** Only when, and which app. What a notification said is kept nowhere. */
  private fun remember(alert: LastAlert?) {
    lastAlert = alert
    settings.edit().apply {
      if (alert == null) remove(LAST_ALERT).remove(LAST_ALERT_APP) else putLong(LAST_ALERT, alert.time).putString(LAST_ALERT_APP, alert.app)
    }.apply()
  }

  /** Takes a notification away on the computer, because it's gone from this phone. */
  fun sendAlertGone(key: String) = ask { it.sendAlertGone(key) }

  override fun openRemote() {
    remote = Remote.Asking
    ask { it.openRemote() }
  }

  /** For this many [seconds] the computer would say no by itself, so nothing is asked. */
  private fun waitToAsk(seconds: Long) {
    untilCanAsk?.cancel()
    if (seconds > 0) untilCanAsk = main.launch {
      delay(seconds * 1000)
      question = question.waited()
    }
  }

  /** What was asked about the remote, and the wait after a no, were about a connection that's gone. The engine doesn't answer that any more. */
  private fun forgetQuestions() {
    untilCanAsk?.cancel()
    question = RemoteQuestion()
    remote = afterChange(remote)
  }

  override fun askRemote() {
    if (!canAskRemote) return
    question = question.copy(isOpen = true)
    remote = Remote.Asked
    ask { it.askRemote() }
  }

  override fun closeRemote() {
    remote = Remote.Off
    ask { it.closeRemote() }
  }

  override fun movePointer(dx: Float, dy: Float) {
    val times = pointerSpeed.times
    if (remote == Remote.On) ask { it.remoteMove(dx * times, dy * times) }
  }

  override fun scroll(dx: Float, dy: Float) {
    // The computer moves its page with the fingers. The other way round is a mouse wheel.
    val way = if (scrollsNaturally) 1 else -1
    if (remote == Remote.On) ask { it.remoteScroll(dx * way, dy * way) }
  }

  override fun press(what: Press, isDown: Boolean) {
    if (remote == Remote.On) ask {
      when (what) {
        Press.Click -> it.remoteButton(RemoteButton.LEFT, isDown)
        Press.RightClick -> it.remoteButton(RemoteButton.RIGHT, isDown)
        Press.Next -> it.remoteKey(RemoteKey.NEXT, isDown)
        Press.Back -> it.remoteKey(RemoteKey.BACK, isDown)
      }
    }
  }

  override fun media(what: Media) {
    val key = when (what) {
      Media.PlayPause -> MediaKey.PLAY_PAUSE
      Media.Next -> MediaKey.NEXT
      Media.Previous -> MediaKey.PREVIOUS
      Media.Louder -> MediaKey.VOLUME_UP
      Media.Quieter -> MediaKey.VOLUME_DOWN
      Media.Mute -> MediaKey.MUTE
    }
    if (remote == Remote.On) ask {
      it.remoteMedia(key, true)
      it.remoteMedia(key, false)
    }
  }

  override fun setVolume(level: Int) {
    if (remote == Remote.On) ask { it.remoteVolume(level.coerceIn(0, 100).toUByte()) }
  }

  override fun mute(on: Boolean) {
    if (remote == Remote.On) ask { it.remoteMute(on) }
  }

  override fun showSpot(on: Boolean) {
    if (remote == Remote.On) ask { it.remoteSpot(on) }
  }

  override fun scrollNaturally(on: Boolean) {
    scrollsNaturally = on
    settings.edit().putBoolean(NATURAL_SCROLLING, on).apply()
  }

  override fun choosePointerSpeed(speed: PointerSpeed) {
    pointerSpeed = speed
    settings.edit().putString(POINTER_SPEED, speed.name).apply()
  }

  override val takesText get() = details?.takesText == true

  /** What was typed is in no log and kept nowhere, also when it didn't go. */
  override suspend fun type(text: String) = typing { it.remoteText(text) }

  override suspend fun erase(times: Int) = times <= UShort.MAX_VALUE.toInt() && typing { it.remoteTyping(TypingKey.BACKSPACE, times.toUShort()) }

  /** On the engine's own thread, so it keeps its place between the clicks. */
  private suspend fun typing(what: (Engine) -> Boolean) = remote == Remote.On && withContext(work) {
    val engine = engine
    engine != null && runCatching { what(engine) }.getOrDefault(false)
  }

  override fun stillDown() {
    if (remote == Remote.On) ask { it.remoteStillDown() }
  }

  override fun disconnect() {
    computer?.let(::leaving)
    forgetComputer()
    ask {
      it.disconnect()
      isGone()
    }
    // It forgot this with the computer.
    ask { it.setAlertsOn(false) }
  }

  /**
   * Writes down that this computer is being disconnected, at once and before its choices lose
   * their owner. If the app dies before the engine was told, the next start finds a computer
   * without an owner, and this says that it isn't a pairing nobody saw.
   */
  private fun leaving(gone: Computer) {
    settings.edit().putString(LEAVING, gone.id).commit()
  }

  /** The engine was told, or has nothing left to be told. */
  private fun isGone() {
    settings.edit().remove(LEAVING).apply()
  }

  /** Forgets the computer and everything that was about it, except in the engine. */
  private fun forgetComputer() {
    age++
    remember(null)
    forgetQuestions()
    chooseFor(null)
    stopRing(RingEnd.Lost)
    linkAsked = null
    belongTo(null)
    number = null
    isPairing = false
    forgetProblem()
    forgetTransfers()
    speed = null
    details = null
    hereSince = null
    lastHere = null
    clips = emptyList()
    clipProblem = null
  }

  /** Empties the list of files, and throws away what had only half arrived. */
  private fun forgetTransfers() {
    transfers.filter { it.direction == Direction.ToPhone }.forEach { forget(it.id) }
    transfers = emptyList()
    files.clear()
    offering.values.forEach { it.cancel() }
    offering.clear()
    unlisted = emptyMap()
    sending.clear()
    trip.forget()
    tripClock?.cancel()
    forgetPictures()
    movingSince.clear()
  }

  override fun tryAgain() {
    waitForComputer()
    ask { it.wake() }
  }

  override fun send(files: List<Uri>, isPicked: Boolean) {
    for (uri in files) offer(uri, null, if (isPicked) Way.Picked else null)
  }

  /**
   * How a file that's offered now comes to be answered. With the app closed the question waits in a
   * notification, unless notifications are off. Over the home screen it may open by itself instead,
   * but then there's nothing left to tell about that: see `Hints`.
   */
  private fun wayNow(): Way? = when {
    takesWithoutAsking -> null
    isWatched -> Way.Answered
    context.getSystemService(NotificationManager::class.java).areNotificationsEnabled() -> Way.AnsweredLater
    else -> Way.Answered
  }

  /** How many files that were sent since then aren't on the list yet. */
  fun unlistedSince(time: Long) = unlisted.values.count { it >= time }

  /**
   * Stops everything that was sent since then and hasn't arrived, also what isn't on the list yet
   * because the phone is still being asked what it's called.
   */
  fun stopSendingSince(time: Long) {
    for (id in unlisted.filterValues { it >= time }.keys) {
      unlisted -= id
      offering.remove(id)?.cancel()
    }
    transfers.filter { it.direction == Direction.ToComputer && it.time >= time && it.status != Status.Finished }.forEach { cancel(it.id) }
  }

  /** Offers one file to the computer. [before] is the try that failed, when this is another one. */
  private fun offer(uri: Uri, before: Transfer?, way: Way? = before?.way) {
    // Its own number, until the engine gives it one.
    val waiting = ownIds--
    val pickedAt = System.currentTimeMillis()
    unlisted += waiting to pickedAt
    fun list(name: String, size: Long) {
      this@EngineBridge.files[waiting] = uri
      unlisted -= waiting
      transfers = listOf(Transfer(waiting, name, size, Direction.ToComputer, Status.Waiting, pickedAt, way = way)) + transfers
    }
    val job = main.launch(start = CoroutineStart.LAZY) {
      try {
        val engine = running.await()
        // Without a computer there's nowhere to send it, and nothing is kept for later.
        if (engine == null || computer == null) return@launch
        // On a second try the name is known, so it's back on the list at once.
        if (before != null) list(before.name, before.size)
        // Asking about a file and opening it can take long, when it lives in the cloud. That
        // happens beside the engine's own thread, so the engine goes on hearing and answering.
        // If it can't be asked about any more, it keeps the name it had.
        val asking = main.async(Dispatchers.IO) { runCatching { about(uri) }.getOrDefault((before?.name ?: "File") to null) }
        val quick = withTimeoutOrNull(SLOW) { asking.await() }
        // It isn't shown before its name is known, unless that takes so long that nothing seems to happen.
        if (waiting in unlisted) list(quick?.first ?: context.getString(R.string.file_unnamed), quick?.second ?: 0)
        val (name, listed) = quick ?: asking.await()
        transfers = transfers.map { if (it.id == waiting) it.copy(name = name, size = listed ?: it.size) else it }
        send(engine, waiting, uri, name, listed)
      } finally {
        unlisted -= waiting
        offering.remove(waiting)
      }
    }
    offering[waiting] = job
    job.start()
  }

  /** Opens a file that's on the list as [waiting], and hands it to the engine, which numbers it anew. */
  private suspend fun send(engine: Engine, waiting: Long, uri: Uri, name: String, listed: Long?) {
    // Shared from another app, SyncBridge may have only just opened. Give the computer a
    // moment to answer, instead of failing right away.
    if (reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
    var file: ParcelFileDescriptor? = null
    var given: Long? = null
    val offered = try {
      runCatching {
        val size = withContext(Dispatchers.IO) {
          file = try {
            context.contentResolver.openFileDescriptor(uri, "r")
          } catch (_: SecurityException) {
            // What another app shared was only lent for as long as its share sheet was open.
            throw Trouble(R.string.problem_share_again)
          } catch (_: FileNotFoundException) {
            throw Trouble(R.string.problem_cannot_open)
          }
          // What the open file says counts more than what was listed. Something that isn't a plain
          // file says -1, and nothing can be offered without knowing how much it is.
          listOfNotNull(file?.statSize, listed).firstOrNull { it >= 0 }
        }
        val open = file ?: throw Trouble(R.string.problem_cannot_open)
        if (size == null) throw Trouble(R.string.problem_cannot_open)
        // From here on it's the engine's, which closes it when it's done.
        withContext(work) { engine.send(open.detachFd(), name, size.toULong()).also { given = it } } to size
      }.onFailure { if (it is CancellationException) throw it }
    } catch (stopped: CancellationException) {
      // Stopped at the very moment the engine got it. Then the engine has to hear it too.
      given?.let { id -> ask { it.cancel(id) } }
      throw stopped
    } finally {
      // If the engine never got it, also when this was stopped meanwhile. Otherwise this does nothing.
      runCatching { file?.close() }
    }
    offered.onSuccess { (id, size) ->
      this@EngineBridge.files.remove(waiting)
      this@EngineBridge.files[id] = uri
      transfers = transfers.map { if (it.id == waiting) it.copy(id = id, size = size) else it }
    }.onFailure {
      Log.w(TAG, "A file couldn't be offered: ${it.javaClass.simpleName}")
      set(waiting, Status.Stopped(reasonFor(it, R.string.problem_not_sent)))
    }
  }

  /** Remembered between runs, or the app would send old text again each time it opens. */
  override var copiedUpTo: Long
    // In the future only if the clock was set back. Then it says nothing.
    get() = settings.getLong(COPIED_UP_TO, 0).takeIf { it <= System.currentTimeMillis() } ?: 0
    private set(value) = settings.edit().putLong(COPIED_UP_TO, value).apply()

  override fun sendClip(text: String, copiedAt: Long?, isPrivate: Boolean) {
    clipProblem = null
    main.launch {
      val engine = running.await()
      if (engine == null || computer == null) return@launch
      // Like a file: shared from another app, SyncBridge may have only just opened.
      if (reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
      withContext(work) { runCatching { engine.sendClip(text) } }
        .onSuccess { sending[it] = OnItsWay(text, copiedAt, isPrivate) }
        .onFailure { clipProblem = reasonFor(it, R.string.problem_not_sent) }
    }
  }

  /**
   * The computer copied a picture. It's checked before it's opened, the preview is made beside the
   * main thread, and with sync on it's ready to paste right away.
   */
  private fun takePicture() {
    val number = ++newestPicture
    main.launch {
      // The one before makes way, whatever becomes of this one.
      withContext(shelving) { shelf.clear() }
      val taken = withContext(work) { runCatching { engine?.takePicture() }.getOrNull() } ?: return@launch
      val picture = withContext(Dispatchers.IO) {
        val preview = if (mayTake(taken.bytes, taken.isPng, mostPictureBytes)) previewOf(taken.bytes) else null
        preview?.let { Picture(taken.bytes, taken.isPng, it) }
      }
      if (picture == null) Log.w(TAG, "A picture from the computer was refused")
      // Another one came meanwhile, or there's no computer any more.
      if (picture == null || number != newestPicture) return@launch
      remember(picture, isFromComputer = true)
      copiedUpTo = System.currentTimeMillis()
      if (syncsClipboard) copyPicture(picture)
    }
  }

  override fun copyPicture(picture: Picture) {
    val number = newestPicture
    main.launch {
      val address = withContext(shelving) {
        // Forgotten while this waited its turn. Then nothing may be left lying there.
        if (number != newestPicture) null else runCatching {
          val file = shelf.put(picture.bytes, picture.isPng, System.currentTimeMillis())
          FileProvider.getUriForFile(context, "${context.packageName}.pictures", file)
        }.getOrNull()
      } ?: return@launch
      if (number != newestPicture) return@launch
      runCatching {
        // Android asks the provider which type it is. An app that pastes gets to read this one address, until something else is copied.
        context.getSystemService(ClipboardManager::class.java)
          .setPrimaryClip(ClipData.newUri(context.contentResolver, context.getString(R.string.app_name), address))
      }
    }
  }

  /** Nothing of a picture from the computer stays: not the file, and not an address on the clipboard that leads nowhere. */
  private fun forgetPictures() {
    newestPicture++
    main.launch(shelving) { shelf.clear() }
    runCatching {
      val clipboard = context.getSystemService(ClipboardManager::class.java)
      // Android only says what's there while the app is in front. Otherwise it's left alone.
      val held = clipboard.primaryClipDescription
      if (held?.label == context.getString(R.string.app_name) && held.hasMimeType("image/*")) clipboard.clearPrimaryClip()
    }
  }

  override fun sendPicture(picture: Picture, isPrivate: Boolean) {
    clipProblem = null
    trip.begins(picture)
    tripClock?.cancel()
    // The engine always says how it ended. If it ever doesn't, the card mustn't wait for good.
    tripClock = main.launch {
      delay(LONGEST_TRIP)
      if (trip.ended(picture)) clipProblem = context.getString(R.string.problem_not_sent)
    }
    main.launch {
      val engine = running.await()
      if (engine == null || computer == null) {
        trip.ended(picture)
        return@launch
      }
      if (reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
      // The computer left meanwhile, and it already says that it didn't go.
      if (trip.going !== picture) return@launch
      withContext(work) { runCatching { engine.sendPicture(picture.bytes) } }
        .onSuccess { sending[it] = OnItsWay("", picture.copiedAt, isPrivate, picture) }
        .onFailure {
          trip.ended(picture)
          clipProblem = reasonFor(it, R.string.problem_not_sent)
        }
    }
  }

  override fun clearClips() {
    clips = emptyList()
    forgetPictures()
  }

  override fun syncClipboard(on: Boolean) {
    syncsClipboard = on
    settings.edit().putBoolean(SYNCS_CLIPBOARD, on).apply()
  }

  /** Works out how fast a file went, once it's done. Small ones are over too soon to tell. */
  private fun measure(id: Long) {
    val since = movingSince.remove(id) ?: return
    val file = transfers.firstOrNull { it.id == id } ?: return
    val took = System.currentTimeMillis() - since
    if (took >= 300 && file.size > 0) speed = file.size * 1000 / took
  }

  /** Puts a text at the top of the history. The same text from the same device only moves up. */
  private fun remember(text: String, isFromComputer: Boolean, isPrivate: Boolean = false) {
    val others = clips.filterNot { it.text == text && it.isFromComputer == isFromComputer }
    clips = (listOf(Clip(nextClip++, text, isFromComputer, isPrivate = isPrivate)) + others).take(MOST_CLIPS)
  }

  /**
   * Tells the computer what its sidebar shows about this phone: which Android it runs and how
   * full the battery is. The engine adds whether alerts are on, as [tellAboutAlerts] last said. The
   * phone tells no more about itself than that.
   */
  private fun tellAboutThisPhone() {
    if (computer == null || reach != Reach.Here) return
    val battery = context.getSystemService(BatteryManager::class.java)
    val percent = battery?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)?.takeIf { it in 0..100 }
    val isCharging = battery?.isCharging == true
    main.launch {
      val engine = running.await() ?: return@launch
      withContext(work) {
        runCatching { engine.sendDetails("Android ${Build.VERSION.RELEASE}", percent?.toUByte(), isCharging) }
      }
    }
  }

  /** The battery changes, so the computer hears again every minute while it's connected. */
  private suspend fun keepTellingAboutThisPhone() {
    while (true) {
      delay(60_000)
      tellAboutThisPhone()
    }
  }

  /** The same for a picture. Only the newest one is kept, from either device. */
  private fun remember(picture: Picture, isFromComputer: Boolean, isPrivate: Boolean = false) {
    clips = (listOf(Clip(nextClip++, "", isFromComputer, isPrivate = isPrivate, picture = picture)) + clips.filter { it.picture == null }).take(MOST_CLIPS)
  }

  /** Forgets what was copied more than three hours ago, for as long as there's anything to forget. */
  private suspend fun forgetOldClips() {
    while (true) {
      delay(60_000)
      val oldest = System.currentTimeMillis() - CLIP_LASTS
      if (clips.any { it.time < oldest }) clips = clips.filter { it.time >= oldest }
    }
  }

  override fun resend(id: Long) {
    val uri = files.remove(id) ?: return
    val before = transfers.firstOrNull { it.id == id }
    transfers = transfers.filter { it.id != id }
    offer(uri, before)
  }

  override fun answerOffer(id: Long, accept: Boolean) {
    val offer = transfers.firstOrNull { it.id == id && it.status == Status.Offered } ?: return
    if (!accept) {
      transfers = transfers.filter { it.id != id }
      ask { it.decline(id) }
      return
    }
    val engine = engine ?: return
    set(id, Status.Waiting)
    main.launch {
      val started = runCatching {
        // Before the computer is told yes: a file that can't fit is turned down, not half taken.
        val room = withContext(Dispatchers.IO) { freeSpace() }
        if (room != null && offer.size > room) throw Trouble(R.string.problem_no_room)
        if (offer.files != null) {
          // A folder has many files, so the engine gets a place to put them instead of one open file.
          val place = withContext(Dispatchers.IO) { received().apply { mkdirs() }.path }
          if (isWaiting(id)) withContext(work) { engine.acceptFolder(id, place) }
        } else {
          take(engine, offer)
        }
      }
      started.onFailure {
        Log.w(TAG, "An offer couldn't be taken: ${it.javaClass.simpleName}")
        // Stopped or broken off meanwhile: then the list and the engine already know.
        if (!isWaiting(id)) return@onFailure
        set(id, Status.Stopped(reasonFor(it, R.string.problem_not_saved)))
        ask { engine -> engine.decline(id) }
      }
    }
  }

  /** Whether a file that was said yes to is still on the list, and not stopped since. */
  private fun isWaiting(id: Long) = transfers.any { it.id == id && it.status == Status.Waiting }

  /**
   * Makes the file that an offer is saved into, and hands it to the engine. Until it's complete
   * it's hidden from other apps. Whatever goes wrong on the way, nothing is left behind: not the
   * open file, and not the hidden entry in Download.
   */
  private suspend fun take(engine: Engine, offer: Transfer) {
    // An earlier run's leftovers are cleared first, so that clearing can never catch this one.
    tidying.join()
    var place: Uri? = null
    var file: ParcelFileDescriptor? = null
    try {
      withContext(Dispatchers.IO) {
        val about = ContentValues().apply {
          put(MediaStore.MediaColumns.DISPLAY_NAME, offer.name)
          put(MediaStore.MediaColumns.RELATIVE_PATH, SAVED_IN)
          put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        place = context.contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about)
        file = place?.let { context.contentResolver.openFileDescriptor(it, "w") }
      }
      val made = place ?: throw Trouble(R.string.problem_no_room)
      val open = file ?: throw Trouble(R.string.problem_not_saved)
      // Stopped while it was being made. Then nobody is waiting for it any more.
      if (!isWaiting(offer.id)) throw Trouble(R.string.problem_not_saved)
      files[offer.id] = made
      // From here on the open file is the engine's, which closes it when it's done.
      withContext(work) { engine.accept(offer.id, open.detachFd()) }
      place = null
    } finally {
      // If the engine never got it. After it did, closing does nothing.
      runCatching { file?.close() }
      place?.let { halfMade ->
        files.remove(offer.id)
        main.launch(Dispatchers.IO) { runCatching { context.contentResolver.delete(halfMade, null, null) } }
      }
    }
  }

  /** How much fits into the phone's shared storage, in bytes. Null if the phone won't say. */
  private fun freeSpace(): Long? =
    runCatching { StatFs(Environment.getExternalStorageDirectory().path).availableBytes }.getOrNull()

  /**
   * Deletes the hidden, unfinished files that an earlier run of the app left in Download/SyncBridge:
   * it was closed, or the phone went off, while a file was arriving. Only entries that Android
   * says this app made, that are still marked unfinished, and that are in that folder.
   */
  private fun forgetHalfSaved() {
    runCatching {
      val resolver = context.contentResolver
      val columns = arrayOf(
        MediaStore.MediaColumns._ID,
        MediaStore.MediaColumns.OWNER_PACKAGE_NAME,
        MediaStore.MediaColumns.IS_PENDING,
        MediaStore.MediaColumns.RELATIVE_PATH,
      )
      val which = Bundle().apply {
        putInt(MediaStore.QUERY_ARG_MATCH_PENDING, MediaStore.MATCH_ONLY)
        putString(ContentResolver.QUERY_ARG_SQL_SELECTION, "${MediaStore.MediaColumns.OWNER_PACKAGE_NAME} = ?")
        putStringArray(ContentResolver.QUERY_ARG_SQL_SELECTION_ARGS, arrayOf(context.packageName))
      }
      val stale = mutableListOf<Long>()
      resolver.query(MediaStore.Downloads.EXTERNAL_CONTENT_URI, columns, which, null)?.use { rows ->
        while (rows.moveToNext()) {
          // Asked for above, and checked again here, one by one: nothing else may be deleted.
          val isOurs = rows.getString(1) == context.packageName
          val isPending = rows.getInt(2) == 1
          val isHere = rows.getString(3)?.trimEnd('/') == SAVED_IN
          if (isOurs && isPending && isHere) stale += rows.getLong(0)
        }
      }
      for (id in stale) {
        runCatching { resolver.delete(ContentUris.withAppendedId(MediaStore.Downloads.EXTERNAL_CONTENT_URI, id), null, null) }
      }
      if (stale.isNotEmpty()) Log.i(TAG, "Cleared ${stale.size} unfinished files from an earlier run")
    }.onFailure { Log.w(TAG, "Couldn't look for unfinished files: ${it.javaClass.simpleName}") }
  }

  /**
   * Why something didn't work, in words for the screen. The engine has its own. For what went
   * wrong on this phone there are the phone's sentences, never Android's own text, which is
   * written for programmers and can name files and apps.
   */
  private fun reasonFor(error: Throwable, @StringRes otherwise: Int): String = when (error) {
    is EngineException.Failed -> error.reason
    is Trouble -> context.getString(error.words)
    else -> context.getString(otherwise)
  }

  override fun cancel(id: Long) {
    val file = transfers.firstOrNull { it.id == id } ?: return
    transfers = transfers.filter { it.id != id }
    // It hadn't been offered yet, so the engine doesn't know it.
    offering.remove(id)?.let { notYet ->
      notYet.cancel()
      files.remove(id)
      return
    }
    val isOver = file.status is Status.Finished || file.status is Status.Stopped
    if (file.direction == Direction.ToPhone && !isOver) forget(id)
    if (!isOver) ask { if (file.status == Status.Offered) it.decline(id) else it.cancel(id) }
    if (file.direction == Direction.ToComputer) files.remove(id)
  }

  /** Where received folders go: Download/SyncBridge, the same place as received files. */
  private fun received() =
    File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "SyncBridge")

  /** Runs something on the engine, in the order it was asked. */
  private fun ask(what: (Engine) -> Unit) {
    main.launch(work) {
      val engine = engine ?: return@launch
      try {
        what(engine)
      } catch (error: EngineException) {
        Log.w(TAG, "The engine said no", error)
      }
    }
  }

  private fun belongTo(now: Computer?) {
    computer = now
    nameSendingAfter(now)
    offerOpening()
    givingUp?.cancel()
    holdMulticast()
    if (now != null) waitForComputer()
  }

  /** A paired computer asks where this phone is, and while the phone looks, any computer may. */
  private fun holdMulticast() {
    if (computer != null || isLooking) multicast.acquire() else if (multicast.isHeld) multicast.release()
  }

  /**
   * The entry over selected text says "Send to Mac" when the computer is one, and "Send to
   * computer" otherwise. Android only takes such names from the manifest, so there are two
   * entries there, and this turns on the one that fits.
   */
  private fun nameSendingAfter(now: Computer?) {
    val isMac = now?.isMac == true
    for ((entry, isOn) in listOf("SendToMac" to isMac, "SendToComputer" to !isMac)) offer(entry, isOn)
  }

  /** "Open on my computer" is only among the ways to share while there's a computer that opens links. */
  private fun offerOpening() {
    // One that hasn't said anything yet since the app started may well do. Then it stays as it was.
    val opens = if (computer == null) false else details?.opensLinks ?: return
    if (opens == offersOpening) return
    offersOpening = opens
    offer("OpenOnComputer", opens)
  }

  private var offersOpening: Boolean? = null

  /** Turns one of the ways into this app from others on or off, by its name in the manifest. */
  private fun offer(entry: String, isOn: Boolean) {
    val state = if (isOn) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED
    runCatching {
      val name = ComponentName(context, "com.nascent.syncbridge.share.$entry")
      context.packageManager.setComponentEnabledSetting(name, state, PackageManager.DONT_KILL_APP)
    }
  }

  /** Shows "reconnecting" for a while, then "away". */
  private fun waitForComputer() {
    left()
    isHere.value = false
    reach = Reach.Reconnecting
    givingUp?.cancel()
    givingUp = main.launch {
      delay(GIVE_UP)
      reach = Reach.Away
    }
  }

  /** The computer is gone for now. Remembers when it was last here, and forgets what it said about the remote. */
  private fun left() {
    stopRing(RingEnd.Lost)
    linkAsked = null
    // Nothing is kept for later, and that goes for a picture on its way too.
    trip.going?.let {
      trip.ended(it)
      clipProblem = context.getString(R.string.problem_not_sent)
    }
    question = question.left()
    if (details?.allowsRemote != null) details = details?.copy(allowsRemote = null)
    if (hereSince != null) lastHere = System.currentTimeMillis()
    hereSince = null
  }

  /** Throws away what arrived of a file that didn't make it. */
  private fun forget(id: Long) {
    val partial = files.remove(id) ?: return
    main.launch(Dispatchers.IO) { runCatching { context.contentResolver.delete(partial, null, null) } }
  }

  private fun set(id: Long, status: Status) {
    transfers = transfers.map { if (it.id == id) it.copy(status = status) else it }
  }

  /** A file's name, and its size if Android knows it. */
  private fun about(uri: Uri): Pair<String, Long?> =
    context.contentResolver.query(uri, null, null, null, null)?.use { row ->
      if (!row.moveToFirst()) return@use null
      val name = row.getColumnIndex(OpenableColumns.DISPLAY_NAME)
      val size = row.getColumnIndex(OpenableColumns.SIZE)
      (if (name < 0) null else row.getString(name)).orEmpty().ifEmpty { "File" } to
        if (size < 0 || row.isNull(size)) null else row.getLong(size)
    } ?: ("File" to null)

  /** Joining another network is the moment to call the computer again. */
  private fun watchNetwork() {
    val callback = object : ConnectivityManager.NetworkCallback() {
      override fun onAvailable(network: Network) {
        if (computer != null) ask { it.wake() }
      }
    }
    context.getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(callback)
  }

  private fun computerOf(computer: EngineComputer) = Computer(computer.id, computer.name, computer.isMac)
}
