package com.nascent.syncbridge

import android.content.Context
import android.content.SharedPreferences
import android.graphics.Bitmap
import android.net.Uri
import android.provider.OpenableColumns
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.nascent.syncbridge.first.FIRST_MARKS
import com.nascent.syncbridge.first.FirstStart
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Clip
import com.nascent.syncbridge.link.Comparing
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Fact
import com.nascent.syncbridge.link.FactKind
import com.nascent.syncbridge.link.LastAlert
import com.nascent.syncbridge.link.LinkAsked
import com.nascent.syncbridge.link.Media
import com.nascent.syncbridge.link.Picture
import com.nascent.syncbridge.link.PointerSpeed
import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.Problem
import com.nascent.syncbridge.link.RINGS_FOR
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Remote
import com.nascent.syncbridge.link.RingHow
import com.nascent.syncbridge.link.SETTINGS
import com.nascent.syncbridge.link.START_CHOICES
import com.nascent.syncbridge.link.Start
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.settings.TRIED
import com.nascent.syncbridge.link.Way
import java.io.ByteArrayOutputStream
import java.text.BreakIterator
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Debug app only: a pretend computer, to see the screens and movements before there's a real one.
 * Nothing leaves the phone. Tap "Try" in the corner.
 */
@Composable
fun TryOut(real: Bridge, first: FirstStart, content: @Composable (Bridge) -> Unit) {
  val scope = rememberCoroutineScope()
  val context = LocalContext.current
  val settings = remember { context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE) }
  var pretend by remember { mutableStateOf<Pretend?>(null) }
  var isOpen by remember { mutableStateOf(false) }
  // If the app was killed or drawn anew while "First start" was being tried, what it had put
  // aside is still in the settings. It goes back before anything is shown.
  remember { putBack(settings, first) }
  fun pretendWith(count: Int) = Pretend(scope, count, real::copyPicture, { Start.from(settings.getString(START_CHOICES, null)) }) { uri ->
    context.contentResolver.query(uri, null, null, null, null)?.use { row ->
      row.moveToFirst()
      val size = row.getColumnIndex(OpenableColumns.SIZE)
      row.getString(row.getColumnIndexOrThrow(OpenableColumns.DISPLAY_NAME)) to
        if (size < 0 || row.isNull(size)) 0L else row.getLong(size)
    } ?: ("File" to 0L)
  }
  // The list can be taller than the screen. Then it scrolls, and it starts at its top each time it opens.
  val scroll = rememberScrollState()
  LaunchedEffect(isOpen, pretend == null) { scroll.scrollTo(0) }
  Box(Modifier.fillMaxSize()) {
    content(pretend ?: real)
    Column(
      // At the side, clear of the bars at the top and at the bottom.
      Modifier.align(Alignment.CenterStart).systemBarsPadding().verticalScroll(scroll).padding(12.dp),
      Arrangement.spacedBy(6.dp),
    ) {
      if (isOpen) {
        val now = pretend
        if (now == null) {
          // A pretend computer starts with what "All set" left on, like a real one.
          for (count in listOf(0, 1, 3)) Chip("$count nearby") {
            isOpen = false
            pretend = pretendWith(count)
          }
          // The first start as a phone sees it that never had SyncBridge: the real pages, and a
          // line's button really asks Android. Only the first start's own marks go back to the
          // beginning. The real computer, what was chosen for it and the engine aren't touched.
          // The one page that someone gets who had a computer before there was a first start.
          // Only with a real computer, because it's about what this phone doesn't allow yet.
          if (real.computer != null) Chip("After an update") {
            isOpen = false
            first.owe()
          }
          Chip("First start") {
            isOpen = false
            // Before the pretend computer is there, because that's when the phone is looked at anew.
            putAside(settings, first)
            pretend = pretendWith(0)
          }
        } else {
          Chip("Disconnect there") { now.disconnectThere(); isOpen = false }
          Chip("Fail to connect") { now.fail(); isOpen = false }
          Chip("Offer a file") { now.offer("Pretend film.mov"); isOpen = false }
          Chip("Offer while closed") { now.offer("Pretend later.pdf", way = Way.AnsweredLater); isOpen = false }
          Chip("Offer a long name") { now.offer("Pretend agreement for the house by the river, signed by both and sent once more.pdf"); isOpen = false }
          Chip("Offer an app") { now.offer("Pretend app.apk"); isOpen = false }
          Chip("Offer a folder") { now.offer("Pretend trip", files = 12); isOpen = false }
          Chip("Copy on the computer") { now.copyThere("Copied on the pretend Mac at ${System.currentTimeMillis() % 100_000}"); isOpen = false }
          Chip("Copy a picture there") { now.copyPictureThere(); isOpen = false }
          Chip("Copy a link there") { now.copyThere("https://example.com/pretend/${System.currentTimeMillis() % 100_000}"); isOpen = false }
          Chip("Alerts allowed") { now.showAlerts(true); isOpen = false }
          Chip("Alerts not allowed") { now.showsAlerts = false; now.alertsNeedAccess = true; isOpen = false }
          Chip("Ask for alerts") { now.askForAlerts(); isOpen = false }
          Chip("Alerts question over") { now.alertsAsked = false; isOpen = false }
          Chip("Ask to open a link") { now.askToOpen("https://example.com/tickets/2041?seat=14C"); isOpen = false }
          Chip("Ask about a router") { now.askToOpen("http://192.168.1.1/admin"); isOpen = false }
          Chip("Ask about a long link") { now.askToOpen("https://a-very-long-name-that-goes-on.and-on.example.org/" + "path/".repeat(60)); isOpen = false }
          Chip("Ring this phone") { now.ringsHow = RingHow.Sounds; now.ring(); isOpen = false }
          Chip("Ring it on silent") { now.ringsHow = RingHow.Silent; now.ring(); isOpen = false }
          Chip("It takes pictures, or not") { now.takesPictures = !now.takesPictures; isOpen = false }
          Chip("It has media keys, or not") { now.takesMedia = !now.takesMedia; isOpen = false }
          Chip("It says its volume, or not") { now.volume = if (now.volume == null) 62 else null; isOpen = false }
          Chip("It draws a spot, or not") { now.showsSpot = !now.showsSpot; isOpen = false }
          Chip("An alert goes") { now.lastAlert = LastAlert(System.currentTimeMillis(), "Pretend app"); isOpen = false }
          Chip("Reconnecting") { now.reach = Reach.Reconnecting; isOpen = false }
          Chip("Away") { now.leave(); isOpen = false }
          Chip("Here") { now.reach = Reach.Here; isOpen = false }
          Chip("Remote not allowed") { now.allowsRemote = false; now.remote = Remote.NotAllowed; isOpen = false }
          Chip("Allow the remote there") { now.allowsRemote = true; if (now.remote != Remote.Off) now.openRemote(); isOpen = false }
          Chip("Say yes to the remote") { now.answerRemote(null); isOpen = false }
          Chip("Say no to the remote") { now.answerRemote(Remote.SaidNo); isOpen = false }
          Chip("Don't answer the remote") { now.answerRemote(Remote.Unanswered); isOpen = false }
          Chip("It can type, or not") { now.takesText = !now.takesText; isOpen = false }
          Chip("Typing fails, or not") { now.typingFails = !now.typingFails; isOpen = false }
          Chip("Remote too old") { now.remote = Remote.TooOld; isOpen = false }
          Chip("Stop the remote there") { now.allowsRemote = false; now.remote = Remote.Ended; isOpen = false }
          Chip("Can't start") { now.cannotStart = true; isOpen = false }
          Chip("Stop pretending") {
            // What was begun with "First start" ends here, and everything it put aside is back
            // before the real computer is: nobody then looks like someone who never finished it.
            putBack(settings, first)
            pretend = null
            isOpen = false
          }
        }
      }
      Chip(if (isOpen) "Hide" else "Try") { isOpen = !isOpen }
      // What would stand on the computer.
      pretend?.typed?.takeIf { it.isNotEmpty() }?.let { Chip(it) { pretend?.typed = "" } }
    }
  }
}

/** The marks that "First start" puts back to the beginning: the first start's own, the start for the next computer, and what was tapped and not allowed. */
private val triedMarks get() = FIRST_MARKS + START_CHOICES + TRIED

/** Says that something is put aside, and what each mark is kept under meanwhile. Both only ever exist in the debug app. */
private const val ASIDE = "try_aside"
private fun aside(mark: String) = "try_aside_$mark"

private fun SharedPreferences.Editor.write(mark: String, value: Any?) {
  when (value) {
    is Boolean -> putBoolean(mark, value)
    is String -> putString(mark, value)
    is Set<*> -> putStringSet(mark, value.filterIsInstance<String>().toSet())
    else -> remove(mark)
  }
}

/**
 * Puts the marks aside, in the settings themselves, so that they're still there if the app is
 * killed or drawn anew before the pretending stops. Then the first start begins as on a phone that
 * never had SyncBridge. Nothing about the real computer, its choices or the engine is touched.
 */
private fun putAside(settings: SharedPreferences, first: FirstStart) {
  val now = settings.all
  // What's aside already is the real thing. A second try must not put the first try's marks in its place.
  if (!settings.getBoolean(ASIDE, false)) {
    settings.edit().apply {
      putBoolean(ASIDE, true)
      for (mark in triedMarks) write(aside(mark), now[mark])
    }.commit()
  }
  settings.edit().apply { for (mark in triedMarks) remove(mark) }.commit()
  first.readAgain()
}

/** Puts back what was put aside, if anything is, exactly as it was. */
private fun putBack(settings: SharedPreferences, first: FirstStart) {
  if (!settings.getBoolean(ASIDE, false)) return
  val now = settings.all
  settings.edit().apply {
    for (mark in triedMarks) {
      write(mark, now[aside(mark)])
      remove(aside(mark))
    }
    remove(ASIDE)
  }.commit()
  first.readAgain()
}

@Composable
private fun Chip(text: String, onClick: () -> Unit) {
  Text(
    text,
    Modifier.clip(CircleShape).background(Color(0x99000000)).clickable(onClick = onClick).padding(12.dp, 6.dp),
    Color.White,
    style = MaterialTheme.typography.bodySmall,
  )
}

private class Pretend(
  private val scope: CoroutineScope,
  count: Int,
  /** Really puts it on this phone's clipboard. */
  private val copy: (Picture) -> Unit,
  /** What was left on, on "All set". */
  private val start: () -> Start,
  private val about: (Uri) -> Pair<String, Long>,
) : Bridge {
  override var cannotStart by mutableStateOf(false)
  override var nearby by mutableStateOf(
    listOf(Computer("1", "Pretend Mac", true), Computer("2", "Pretend Linux", false), Computer("3", "Another Mac", true)).take(count),
  )
  override var number by mutableStateOf<Comparing?>(null)
  override var problem by mutableStateOf<Problem?>(null)
  override val problemWith get() = asked?.name
  override var leftBy by mutableStateOf<String?>(null)
  override var computer by mutableStateOf<Computer?>(null)
  override var reach by mutableStateOf(Reach.Here)
  override var connectsByItself by mutableStateOf<Boolean?>(null)
  override var transfers by mutableStateOf(emptyList<Transfer>())
  override var clips by mutableStateOf(emptyList<Clip>())
  override val hereSince = System.currentTimeMillis() - 134 * 60_000
  override val lastHere = System.currentTimeMillis() - 12 * 60_000
  override var syncsClipboard by mutableStateOf(true)
  override var takesWithoutAsking by mutableStateOf(false)
  override var showsAlerts by mutableStateOf(false)
  override var alertsNeedAccess by mutableStateOf(false)
  override val canReadAlerts get() = !alertsNeedAccess
  override var alertsAsked by mutableStateOf(false)
  override var lastAlert by mutableStateOf<LastAlert?>(null)

  /** Made up, to see the whole list. The real bridge only has what the computer really said. */
  override val facts = listOf(
    Fact(FactKind.Os, "macOS 27.3"), Fact(FactKind.Model, "MacBook Air, 13-inch"), Fact(FactKind.Chip, "Apple M3"),
    Fact(FactKind.Memory, "9.2 of 16 GB", .58f), Fact(FactKind.Disk, "212 GB free of 494", .57f), Fact(FactKind.Battery, "84%, charging", .84f),
    Fact(FactKind.Uptime, "3 days, 4 hours"), Fact(FactKind.Network, "Same Wi‑Fi"), Fact(FactKind.Address, "192.168.1.9"),
    Fact(FactKind.Link, "3.4 MB a second"), Fact(FactKind.Version, "1.0"),
  )
  override val clipProblem = null
  override var remote by mutableStateOf(Remote.Off)
  var allowsRemote = true
  override var canAskRemote by mutableStateOf(true)

  private var asked: Computer? = null
  private var nextId = 1L
  private var sending: Job? = null

  override fun startAgain() {
    cannotStart = false
  }

  override fun openRemote() {
    remote = Remote.Asking
    scope.launch {
      delay(200)
      if (remote == Remote.Asking) remote = if (allowsRemote) Remote.On else Remote.NotAllowed
    }
  }

  override fun askRemote() {
    remote = Remote.Asked
  }

  /** What the person at the pretend computer says. Null is a yes. */
  fun answerRemote(refusal: Remote?) {
    if (remote != Remote.Asked) return
    allowsRemote = refusal == null
    if (refusal == null) openRemote() else remote = refusal
    if (refusal == Remote.SaidNo) scope.launch {
      canAskRemote = false
      delay(5_000)
      canAskRemote = true
    }
  }

  override fun closeRemote() {
    remote = Remote.Off
  }

  override fun movePointer(dx: Float, dy: Float) = Unit

  override fun scroll(dx: Float, dy: Float) = Unit

  override fun press(what: Press, isDown: Boolean) = Unit

  override fun stillDown() = Unit

  override var takesMedia by mutableStateOf(true)
  override var showsSpot by mutableStateOf(true)
  override var volume by mutableStateOf<Int?>(62)
  override var isMuted by mutableStateOf(false)
  override var scrollsNaturally by mutableStateOf(true)
  override var pointerSpeed by mutableStateOf(PointerSpeed.Medium)
  override var takesPictures by mutableStateOf(true)
  override val mostPictureBytes = 5L * 1024 * 1024
  override var pictureGoing by mutableStateOf<Picture?>(null)
  override var linkAsked by mutableStateOf<LinkAsked?>(null)
  override var isRinging by mutableStateOf(false)
  override var ringsHow by mutableStateOf(RingHow.Sounds)
  override var mayRing by mutableStateOf(true)

  override fun letRing(on: Boolean) {
    mayRing = on
    if (!on) isRinging = false
  }

  /** What was pressed there shows in the corner, like what's typed. */
  override fun media(what: Media) {
    typed = "$what"
  }

  override fun setVolume(level: Int) {
    volume = level
  }

  override fun mute(on: Boolean) {
    isMuted = on
  }

  override fun showSpot(on: Boolean) {
    typed = if (on) "Spot on" else "Spot off"
  }

  override fun scrollNaturally(on: Boolean) {
    scrollsNaturally = on
  }

  override fun choosePointerSpeed(speed: PointerSpeed) {
    pointerSpeed = speed
  }

  override fun sendPicture(picture: Picture, isPrivate: Boolean) {
    pictureGoing = picture
    scope.launch {
      delay(2_000)
      pictureGoing = null
      clips = listOf(Clip(nextId++, "", isFromComputer = false, isPrivate = isPrivate, picture = picture)) + clips.filter { it.picture == null }
    }
  }

  fun copyPictureThere() {
    if (computer == null) return
    val drawn = Bitmap.createBitmap(640, 480, Bitmap.Config.ARGB_8888)
    drawn.eraseColor(android.graphics.Color.HSVToColor(floatArrayOf(System.currentTimeMillis() % 360f, .5f, .9f)))
    val bytes = ByteArrayOutputStream().also { drawn.compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()
    val picture = Picture(bytes, true, drawn)
    clips = listOf(Clip(nextId++, "", isFromComputer = true, picture = picture)) + clips.filter { it.picture == null }
    if (syncsClipboard) copy(picture)
  }

  override fun copyPicture(picture: Picture) = copy(picture)

  fun askToOpen(address: String) {
    if (computer != null) linkAsked = LinkAsked(nextId++, address)
  }

  override fun answerLink(id: Long, opens: Boolean) {
    if (linkAsked?.id == id) linkAsked = null
  }

  /** Without a sound: only the screen. */
  fun ring() {
    if (computer == null || !mayRing) return
    isRinging = true
    scope.launch {
      delay(RINGS_FOR)
      isRinging = false
    }
  }

  override fun stopRinging() {
    isRinging = false
  }

  override var takesText by mutableStateOf(true)
  var typingFails by mutableStateOf(false)
  var typed by mutableStateOf("")

  override suspend fun type(text: String): Boolean {
    if (typingFails || remote != Remote.On) return false
    typed += text
    return true
  }

  override suspend fun erase(times: Int): Boolean {
    if (typingFails || remote != Remote.On) return false
    repeat(times) {
      val letters = BreakIterator.getCharacterInstance().apply { setText(typed) }
      letters.last()
      typed = typed.take(letters.previous().coerceAtLeast(0))
    }
    return true
  }

  override fun setLooking(on: Boolean) = Unit

  override fun useCode(code: String) = Unit

  override fun forgetProblem() {
    problem = null
    leftBy = null
  }

  fun disconnectThere() {
    val name = computer?.name ?: return
    disconnect()
    leftBy = name
  }

  fun fail() {
    number = null
    problem = Problem.entries[(problem?.ordinal ?: -1).plus(1) % Problem.entries.size]
  }

  /** What was chosen for each pretend computer. It's back when the same one is paired again. */
  private val known = mutableMapOf<String, Triple<Boolean?, Boolean, Boolean>>()

  /** The one tap. The number comes, and the person at the pretend computer says that it matches. */
  override fun connect(to: Computer) {
    forgetProblem()
    asked = to
    scope.launch {
      delay(500)
      val shown = Comparing("482915", to.name)
      number = shown
      // They take a moment. Meanwhile someone here can say no, or it can fail.
      delay(4_000)
      if (number !== shown) return@launch
      reach = Reach.Here
      computer = to
      // One that was never here starts with what was left on, on "All set". One that's remembered
      // keeps what was chosen for it, less what was switched off there.
      val left = start()
      val (byItself, takes, alerts) = known[to.id].let { its ->
        Triple((its?.first ?: true) && left.byItself, (its?.second ?: true) && left.takesWithoutAsking, (its?.third ?: true) && left.showsAlerts)
      }
      connectsByItself = byItself
      takesWithoutAsking = takes
      // Like a phone that doesn't let the app read notifications yet. "Allow" opens the real page, and "Alerts allowed" stands in for it.
      showsAlerts = false
      alertsNeedAccess = alerts
      number = null
    }
  }

  override fun refuseNumber(number: String) {
    this.number = this.number?.refused(number)
  }

  override fun setConnectsByItself(always: Boolean) {
    connectsByItself = always
  }

  override fun disconnect() {
    sending?.cancel()
    computer?.let { known[it.id] = Triple(connectsByItself, takesWithoutAsking, showsAlerts || alertsNeedAccess) }
    computer = null
    connectsByItself = null
    takesWithoutAsking = false
    showsAlerts = false
    alertsNeedAccess = false
    alertsAsked = false
    linkAsked = null
    isRinging = false
    transfers = emptyList()
  }

  override fun tryAgain() {
    reach = Reach.Reconnecting
    scope.launch {
      delay(3500)
      if (reach == Reach.Reconnecting) reach = Reach.Here
    }
  }

  fun offer(name: String, files: Int? = null, way: Way = Way.Answered) {
    if (computer == null) return
    val offered = Transfer(nextId++, name, 430_000_000, Direction.ToPhone, Status.Offered, files = files, way = way.takeUnless { takesWithoutAsking })
    transfers = listOf(offered) + transfers
    if (takesWithoutAsking) answerOffer(offered.id, true)
  }

  fun leave() {
    reach = Reach.Away
    sending?.cancel()
    transfers = transfers.filter { it.status != Status.Offered }.map {
      if (it.status is Status.Moving || it.status == Status.Waiting) it.copy(status = Status.Stopped("Stopped. The computer left")) else it
    }
  }

  override fun sendClip(text: String, copiedAt: Long?, isPrivate: Boolean) {
    scope.launch {
      delay(400)
      clips = listOf(Clip(nextId++, text, isFromComputer = false, isPrivate = isPrivate)) + clips
    }
  }

  override fun clearClips() {
    clips = emptyList()
  }

  override fun syncClipboard(on: Boolean) {
    syncsClipboard = on
  }

  override fun takeWithoutAsking(on: Boolean) {
    takesWithoutAsking = on
  }

  /** The pretend phone allows it. What the real one says isn't asked. */
  override fun showAlerts(on: Boolean) {
    showsAlerts = on
    alertsNeedAccess = false
  }

  fun askForAlerts() {
    if (computer != null && !showsAlerts) alertsAsked = true
  }

  override fun answerAlerts(yes: Boolean) {
    alertsAsked = false
    showAlerts(yes)
  }

  fun copyThere(text: String) {
    if (computer == null) return
    clips = listOf(Clip(nextId++, text, isFromComputer = true)) + clips
  }

  override fun send(files: List<Uri>, isPicked: Boolean) {
    transfers = files.map { about(it) }.map { (name, size) ->
      Transfer(nextId++, name, size, Direction.ToComputer, Status.Waiting, way = if (isPicked) Way.Picked else null)
    }.reversed() + transfers
    work()
  }

  override fun resend(id: Long) {
    set(id, Status.Waiting)
    work()
  }

  override fun cancel(id: Long) {
    transfers = transfers.filter { it.id != id }
  }

  override fun answerOffer(id: Long, accept: Boolean) {
    if (accept) scope.launch { move(id) } else cancel(id)
  }

  private fun work() {
    if (sending?.isActive == true) return
    sending = scope.launch {
      while (true) move(transfers.lastOrNull { it.status == Status.Waiting }?.id ?: break)
    }
  }

  private suspend fun move(id: Long) {
    val size = transfers.firstOrNull { it.id == id }?.size ?: return
    for (step in 0..60) {
      set(id, Status.Moving(size * step / 60))
      delay(50)
    }
    set(id, Status.Finished)
    // There's no such file, so opening it says that it's gone.
    transfers = transfers.map { if (it.id == id && it.direction == Direction.ToPhone && it.files == null) it.copy(saved = Uri.parse("content://media/external/downloads/0")) else it }
  }

  private fun set(id: Long, status: Status) {
    transfers = transfers.map { if (it.id == id) it.copy(status = status) else it }
  }
}
