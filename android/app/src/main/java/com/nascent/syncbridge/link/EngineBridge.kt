package com.nascent.syncbridge.link

import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.ContentValues
import android.content.pm.PackageManager
import android.content.Context
import android.media.MediaScannerConnection
import android.net.ConnectivityManager
import android.net.Network
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.BatteryManager
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.provider.Settings
import android.text.format.Formatter
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.nascent.syncbridge.R
import com.nascent.syncbridge.engine.Engine
import com.nascent.syncbridge.engine.EngineEvent
import com.nascent.syncbridge.engine.EngineException
import java.io.File
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import com.nascent.syncbridge.engine.Computer as EngineComputer
import com.nascent.syncbridge.engine.Problem as EngineProblem

private const val TAG = "SyncBridge"

/** How often to ask the engine what happened, while files move and otherwise. */
private const val BUSY = 33L
private const val QUIET = 150L

/** The same while no screen is showing. Nothing needs to look smooth then. */
private const val UNSEEN = 1000L

/** How long a file waits for the computer to answer, when the app has only just opened. */
private const val A_MOMENT = 8_000L

/** How long something that was copied is kept, and how many of them at most. */
private const val CLIP_LASTS = 3 * 60 * 60 * 1000L
private const val MOST_CLIPS = 50

const val SETTINGS = "settings"
const val BY_ITSELF = "connects_by_itself"
private const val SYNCS_CLIPBOARD = "syncs_clipboard"
private const val TAKES_WITHOUT_ASKING = "takes_without_asking"
private const val SHOWS_ALERTS = "shows_alerts"

/** After this long without the computer, say that it's away. The engine keeps trying anyway. */
private const val GIVE_UP = 12_000L

/**
 * The real thing: joins the screens to the engine, which is written in Rust and shared with the
 * desktop app. Requests go down to it on one background thread, so they keep their order. What
 * happened comes back up by asking a few times a second, and lands in Compose state on the main
 * thread.
 */
class EngineBridge(private val context: Context) : Bridge {
  override var nearby by mutableStateOf(emptyList<Computer>())
    private set
  override var number by mutableStateOf<String?>(null)
    private set
  override var problem by mutableStateOf<Problem?>(null)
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

  /** Whether the phone lets SyncBridge read notifications. [AlertListener] says when that changes. */
  var canReadAlerts by mutableStateOf(false)
  override val showsAlerts get() = wantsAlerts && canReadAlerts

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

  /** True once it's known whether this phone has a computer. */
  var isReady by mutableStateOf(false)
    private set

  /** Whether a screen of the app is showing. Without one, the engine is asked less often. */
  var isWatched = true

  private val main = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
  private val work = Dispatchers.IO.limitedParallelism(1)
  private val settings = context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE)
  private var engine: Engine? = null

  /** The engine, once it's running and `computer` is known. Null if it didn't start. */
  private val running = CompletableDeferred<Engine?>()
  private val isHere = MutableStateFlow(false)

  /** Files that are still waiting to be offered to the computer. */
  private val offering = mutableMapOf<Long, Job>()
  private var isLooking = false
  private var givingUp: Job? = null

  /** What each file on the list came from, or goes into. */
  private val files = mutableMapOf<Long, Uri>()

  /** Texts on their way to the computer, by the number the engine gave them. */
  private val sending = mutableMapOf<Long, String>()
  private var nextClip = 1L

  /** For files that failed before the engine gave them a number. */
  private var ownIds = -1L

  /** Lets the computer's "where are you?" reach this phone. Android drops such messages otherwise. */
  private val multicast =
    context.getSystemService(WifiManager::class.java).createMulticastLock("syncbridge").apply { setReferenceCounted(false) }

  init {
    if (settings.contains(BY_ITSELF)) connectsByItself = settings.getBoolean(BY_ITSELF, true)
    syncsClipboard = settings.getBoolean(SYNCS_CLIPBOARD, true)
    takesWithoutAsking = settings.getBoolean(TAKES_WITHOUT_ASKING, false)
    wantsAlerts = settings.getBoolean(SHOWS_ALERTS, false)
    // Until the listener says so itself. The phone keeps the apps it allows in one list.
    canReadAlerts = Settings.Secure.getString(context.contentResolver, "enabled_notification_listeners")
      ?.contains(context.packageName + "/") == true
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
        reach = Reach.Away
        isReady = true
        running.complete(null)
        return@launch
      }
      this@EngineBridge.engine = engine
      val paired = withContext(work) { engine.computer() }
      belongTo(paired?.let(::computerOf))
      isReady = true
      running.complete(engine)
      if (isLooking) ask { it.look() }
      watchNetwork()
      main.launch { forgetOldClips() }
      main.launch { keepTellingAboutThisPhone() }
      listen(engine)
    }
  }

  private suspend fun listen(engine: Engine) {
    while (true) {
      val (events, found) = withContext(work) {
        engine.events() to if (isLooking) engine.nearby() else emptyList()
      }
      events.forEach(::handle)
      val now = found.map(::computerOf)
      if (now != nearby) nearby = now
      delay(
        when {
          transfers.any { it.status is Status.Moving } -> BUSY
          isWatched -> QUIET
          else -> UNSEEN
        },
      )
    }
  }

  private fun handle(event: EngineEvent) {
    when (event) {
      is EngineEvent.Number -> number = event.number
      is EngineEvent.Paired -> {
        number = null
        problem = null
        // A new computer has to earn this again.
        takeWithoutAsking(false)
        belongTo(computerOf(event.computer))
      }
      is EngineEvent.PairingFailed -> {
        Log.w(TAG, "Pairing failed: ${event.reason}")
        number = null
        // With a computer already, the app isn't on a screen that could say so.
        if (computer == null) problem = when (event.why) {
          EngineProblem.DECLINED -> Problem.Declined
          EngineProblem.NO_ANSWER -> Problem.NoAnswer
          EngineProblem.BAD_CODE -> Problem.BadCode
          EngineProblem.UNREACHABLE -> Problem.Unreachable
          EngineProblem.OTHER -> Problem.Other
        }
      }
      EngineEvent.Here -> {
        givingUp?.cancel()
        reach = Reach.Here
        isHere.value = true
        if (hereSince == null) hereSince = System.currentTimeMillis()
        tellAboutThisPhone()
      }
      EngineEvent.Away -> waitForComputer()
      is EngineEvent.Stopped -> {
        Log.w(TAG, "The connection stopped: ${event.reason}")
        givingUp?.cancel()
        reach = Reach.Away
        isHere.value = false
        left()
      }
      is EngineEvent.Offered -> {
        transfers = listOf(
          Transfer(event.id, event.name, event.size.toLong(), Direction.ToPhone, Status.Offered, files = event.files?.toInt()),
        ) + transfers
        // The yes was given once, for everything from this computer.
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
        // Other apps can see it from now on.
        files.remove(event.id)?.let { saved ->
          val done = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
          main.launch(work) { runCatching { context.contentResolver.update(saved, done, null, null) } }
        }
        // A folder was written by the engine itself, so Android has to be told to look at it.
        if (transfers.any { it.id == event.id && it.files != null }) {
          MediaScannerConnection.scanFile(context, arrayOf(received().path), null, null)
        }
        set(event.id, Status.Finished)
      }
      is EngineEvent.Details -> details = event
      is EngineEvent.Clip -> {
        remember(event.text, isFromComputer = true)
        // With sync on it's ready to paste right away. Writing the clipboard is allowed in the
        // background, only reading it isn't.
        if (syncsClipboard) {
          runCatching {
            val clipboard = context.getSystemService(ClipboardManager::class.java)
            clipboard.setPrimaryClip(ClipData.newPlainText(context.getString(R.string.app_name), event.text))
          }
        }
      }
      is EngineEvent.ClipSent -> sending.remove(event.id)?.let { remember(it, isFromComputer = false) }
      is EngineEvent.ClipFailed -> {
        sending.remove(event.id)
        clipProblem = event.reason
      }
      is EngineEvent.Failed -> {
        val file = transfers.firstOrNull { it.id == event.id } ?: return
        if (file.direction == Direction.ToPhone) forget(file.id)
        set(event.id, Status.Stopped(event.reason))
      }
    }
  }

  override fun setLooking(on: Boolean) {
    if (on == isLooking) return
    isLooking = on
    if (!on) nearby = emptyList()
    ask { if (on) it.look() else it.stopLooking() }
  }

  override fun connect(to: Computer) = pair(Problem.Unreachable) { it.connect(to.id) }

  override fun useCode(code: String) = pair(Problem.BadCode) { it.useCode(code) }

  override fun forgetProblem() {
    problem = null
  }

  /** Starts pairing. [otherwise] is what's wrong when it can't even start. */
  private fun pair(otherwise: Problem, start: (Engine) -> Unit) {
    problem = null
    main.launch {
      // A code that opened the app arrives before the engine runs.
      val engine = running.await()
      val started = withContext(work) { runCatching { start(engine ?: error("The engine isn't running")) } }
      started.onFailure {
        Log.w(TAG, "Pairing didn't start", it)
        number = null
        if (computer == null) problem = otherwise
      }
    }
  }

  override fun answerNumber(matches: Boolean) {
    if (!matches) number = null
    ask {
      it.answerNumber(matches)
      if (!matches) it.stopPairing()
    }
  }

  override fun setConnectsByItself(always: Boolean) {
    connectsByItself = always
    settings.edit().putBoolean(BY_ITSELF, always).apply()
  }

  override fun takeWithoutAsking(on: Boolean) {
    takesWithoutAsking = on
    settings.edit().putBoolean(TAKES_WITHOUT_ASKING, on).apply()
  }

  override fun showAlerts(on: Boolean) {
    wantsAlerts = on
    settings.edit().putBoolean(SHOWS_ALERTS, on).apply()
  }

  /**
   * Passes a notification from this phone to the computer. While the computer is away it's
   * dropped: hours later it would be no use there.
   */
  fun sendAlert(key: String, app: String, title: String, text: String) {
    if (computer == null || reach != Reach.Here) return
    main.launch {
      val engine = running.await() ?: return@launch
      withContext(work) { runCatching { engine.sendAlert(key, app, title, text) } }
    }
  }

  override fun disconnect() {
    takeWithoutAsking(false)
    belongTo(null)
    problem = null
    connectsByItself = null
    settings.edit().remove(BY_ITSELF).apply()
    transfers.filter { it.direction == Direction.ToPhone }.forEach { forget(it.id) }
    transfers = emptyList()
    files.clear()
    offering.values.forEach { it.cancel() }
    offering.clear()
    sending.clear()
    movingSince.clear()
    speed = null
    details = null
    hereSince = null
    lastHere = null
    clips = emptyList()
    clipProblem = null
    ask { it.disconnect() }
  }

  override fun tryAgain() {
    waitForComputer()
    ask { it.wake() }
  }

  override fun send(files: List<Uri>) {
    for (uri in files) {
      // Its own number, until the engine gives it one.
      val waiting = ownIds--
      offering[waiting] = main.launch {
        val engine = running.await()
        // Without a computer there's nowhere to send it, and nothing is kept for later.
        if (engine == null || computer == null) return@launch
        val (name, listed) = withContext(work) { runCatching { about(uri) }.getOrDefault("File" to null) }
        this@EngineBridge.files[waiting] = uri
        transfers = listOf(Transfer(waiting, name, listed ?: 0, Direction.ToComputer, Status.Waiting)) + transfers
        // Shared from another app, SyncBridge may have only just opened. Give the computer a
        // moment to answer, instead of failing right away.
        if (reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
        val offered = withContext(work) {
          runCatching {
            val file = context.contentResolver.openFileDescriptor(uri, "r") ?: error("That file can't be opened")
            val size = listed ?: file.statSize
            // The engine closes it when it's done.
            engine.send(file.detachFd(), name, size.toULong()) to size
          }
        }
        offering.remove(waiting)
        offered.onSuccess { (id, size) ->
          this@EngineBridge.files.remove(waiting)
          this@EngineBridge.files[id] = uri
          transfers = transfers.map { if (it.id == waiting) it.copy(id = id, size = size) else it }
        }.onFailure {
          set(waiting, Status.Stopped(it.message ?: "It couldn't be sent"))
        }
      }
    }
  }

  override fun sendClip(text: String) {
    clipProblem = null
    main.launch {
      val engine = running.await()
      if (engine == null || computer == null) return@launch
      // Like a file: shared from another app, SyncBridge may have only just opened.
      if (reach == Reach.Reconnecting) withTimeoutOrNull(A_MOMENT) { isHere.first { it } }
      withContext(work) { runCatching { engine.sendClip(text) } }
        .onSuccess { sending[it] = text }
        .onFailure { clipProblem = it.message ?: "It couldn't be sent" }
    }
  }

  override fun clearClips() {
    clips = emptyList()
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
  private fun remember(text: String, isFromComputer: Boolean) {
    val others = clips.filterNot { it.text == text && it.isFromComputer == isFromComputer }
    clips = (listOf(Clip(nextClip++, text, isFromComputer)) + others).take(MOST_CLIPS)
  }

  /** Forgets what was copied more than three hours ago, for as long as there's anything to forget. */
  /**
   * Tells the computer what its sidebar shows about this phone: which Android it runs and how
   * full the battery is. The phone already tells no more about itself than that.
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

  private suspend fun forgetOldClips() {
    while (true) {
      delay(60_000)
      val oldest = System.currentTimeMillis() - CLIP_LASTS
      if (clips.any { it.time < oldest }) clips = clips.filter { it.time >= oldest }
    }
  }

  override fun resend(id: Long) {
    val uri = files.remove(id) ?: return
    transfers = transfers.filter { it.id != id }
    send(listOf(uri))
  }

  override fun answerOffer(id: Long, accept: Boolean) {
    val offer = transfers.firstOrNull { it.id == id && it.status == Status.Offered } ?: return
    if (!accept) {
      transfers = transfers.filter { it.id != id }
      ask { it.decline(id) }
      return
    }
    set(id, Status.Waiting)
    if (offer.files != null) {
      // A folder has many files, so the engine gets a place to put them instead of one open file.
      main.launch {
        val started = withContext(work) {
          runCatching { engine!!.acceptFolder(id, received().apply { mkdirs() }.path) }
        }
        started.onFailure {
          set(id, Status.Stopped(it.message ?: "It couldn't be saved"))
          ask { engine -> engine.decline(id) }
        }
      }
      return
    }
    main.launch {
      val opened = withContext(work) {
        runCatching {
          // Hidden from other apps until it's complete.
          val about = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, offer.name)
            put(MediaStore.MediaColumns.RELATIVE_PATH, "${Environment.DIRECTORY_DOWNLOADS}/SyncBridge")
            put(MediaStore.MediaColumns.IS_PENDING, 1)
          }
          val place = context.contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about) ?: error("No room for it")
          val file = context.contentResolver.openFileDescriptor(place, "w") ?: error("It can't be saved")
          engine!!.accept(id, file.detachFd())
          place
        }
      }
      opened.onSuccess { files[id] = it }.onFailure {
        set(id, Status.Stopped(it.message ?: "It couldn't be saved"))
        ask { engine -> engine.decline(id) }
      }
    }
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
    givingUp?.cancel()
    if (now == null) {
      if (multicast.isHeld) multicast.release()
    } else {
      multicast.acquire()
      waitForComputer()
    }
  }

  /**
   * The entry over selected text says "Send to Mac" when the computer is one, and "Send to
   * computer" otherwise. Android only takes such names from the manifest, so there are two
   * entries there, and this turns on the one that fits.
   */
  private fun nameSendingAfter(now: Computer?) {
    val isMac = now?.isMac == true
    for ((entry, isOn) in listOf("SendToMac" to isMac, "SendToComputer" to !isMac)) {
      val state = if (isOn) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED
      runCatching {
        val name = ComponentName(context, "com.nascent.syncbridge.share.$entry")
        context.packageManager.setComponentEnabledSetting(name, state, PackageManager.DONT_KILL_APP)
      }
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

  /** The computer is gone for now. Remembers when it was last here. */
  private fun left() {
    if (hereSince != null) lastHere = System.currentTimeMillis()
    hereSince = null
  }

  /** Throws away what arrived of a file that didn't make it. */
  private fun forget(id: Long) {
    val partial = files.remove(id) ?: return
    main.launch(work) { runCatching { context.contentResolver.delete(partial, null, null) } }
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
