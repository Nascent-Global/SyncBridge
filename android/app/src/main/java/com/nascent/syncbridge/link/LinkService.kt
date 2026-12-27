package com.nascent.syncbridge.link

import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import androidx.compose.runtime.snapshotFlow
import androidx.core.content.ContextCompat
import com.nascent.syncbridge.SyncBridgeApp
import com.nascent.syncbridge.shots.Offers
import com.nascent.syncbridge.shots.ShotsFolder
import com.nascent.syncbridge.shots.watchForShots
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

private const val AN_HOUR = 60 * 60 * 1000L

/** How long the sheet may take to come up, before it counts as kept away. */
private const val OPENING = 1_500L

/**
 * Keeps the app, and with it the connection to the computer, alive while no screen is showing.
 * Android only allows that with a notification that says so.
 *
 * The connection itself lives in the bridge, not in here. This only watches it: it keeps the
 * notification up to date, asks about files that are offered, and keeps the phone awake while
 * one is moving. `SyncBridgeApp` starts and stops it.
 */
class LinkService : Service() {
  private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
  private lateinit var notices: Notices
  private lateinit var awake: PowerManager.WakeLock

  /** The questions that were already there, so that the sheet opens by itself only once for each. */
  private var asked = emptySet<Any>()

  /** What the notification says about the computer. Short gaps aren't in it. */
  private var shown: Reach? = null

  /**
   * Someone swiped the quiet notification away, which Android allows from version 14 on. It stays
   * away until the app was open again, whatever happens to the connection.
   */
  private var isPutAway = false
  private val putAway = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
      isPutAway = true
    }
  }

  override fun onCreate() {
    super.onCreate()
    val app = application as SyncBridgeApp
    notices = Notices(this)
    awake = getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "syncbridge:file")
    awake.setReferenceCounted(false)
    // Android brings its services back after someone stopped the app. This one doesn't want that.
    if (app.isStopped) return stopSelf()
    val bridge = app.bridge
    ContextCompat.registerReceiver(this, putAway, IntentFilter(Notices.PUT_AWAY), ContextCompat.RECEIVER_NOT_EXPORTED)

    fun standing(): Standing {
      val files = bridge.transfers
      // Which file is moving matters, how far it is doesn't: that would change many times a second.
      val moving = files.lastOrNull { it.status is Status.Moving }?.copy(status = Status.Waiting)
      // While the app is on screen, it asks there.
      val offers = if (app.isWatched) emptyList() else files.filter { it.status == Status.Offered }
      // With sync on it's on the clipboard already, so there's nothing to ask.
      val clip = if (app.isWatched || bridge.syncsClipboard) null else bridge.clip
      val saved = files.filter { it.direction == Direction.ToPhone && it.status == Status.Finished }
      return Standing(bridge.computer, steady(shown, bridge.reach), moving, offers, clip, saved, !app.isWatched && bridge.takesWithoutAsking, !app.isWatched && bridge.alertsAsked, bridge.canReadAlerts,
        bridge.linkAsked.takeIf { !app.isWatched }, !app.isWatched && bridge.isRinging, bridge.ringsHow)
    }

    /**
     * Every question that waits for an answer, also one that's being asked on the screen: closing
     * the sheet must not open it a second time. Any other question with a sheet belongs in here too.
     */
    fun questions(): Set<Any> = buildSet {
      for (file in bridge.transfers) if (file.status == Status.Offered) add(file.id)
      if (bridge.alertsAsked) add("alerts")
      bridge.linkAsked?.let { add("link ${it.id}") }
      if (bridge.isRinging) add("ring")
    }

    try {
      startForeground(Notices.LINK_ID, notices.link(standing()), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
    } catch (error: RuntimeException) {
      // Android can refuse, for instance when the app was started from the background.
      Log.w("SyncBridge", "Can't stay connected in the background", error)
      stopSelf()
      return
    }
    // Screenshots are only looked for while the computer is there: nothing is kept for later.
    val folder = ShotsFolder.of(this)
    val offers = Offers()
    scope.launch {
      snapshotFlow { folder.tree.takeIf { bridge.reach == Reach.Here } }.collectLatest { chosen ->
        if (chosen == null) return@collectLatest
        watchForShots(this@LinkService, chosen, offers) { shot ->
          val computer = bridge.computer
          if (computer != null && bridge.reach == Reach.Here) notices.screenshot(shot, computer.name)
        }
      }
    }
    scope.launch {
      snapshotFlow {
        val isBusy = bridge.transfers.any { it.status is Status.Moving || it.status == Status.Waiting }
        Seen(standing(), isBusy, app.isWatched, questions())
      }
        .collect { (now, isBusy, isWatched, questions) ->
          // Let go after an hour whatever happens, so a mistake here can never drain the battery.
          if (isBusy) awake.acquire(AN_HOUR) else if (awake.isHeld) awake.release()
          shown = now.reach
          val comesBack = isPutAway && isWatched
          if (comesBack) isPutAway = false
          if (!isPutAway) notices.update(now, evenIfSame = comesBack)
          notices.clip(now)
          notices.saved(now)
          val isNew = !isWatched && (questions - asked).isNotEmpty()
          asked = questions
          // Over the home screen the sheet opens instead of the notification. Once it's up, the app
          // counts as on screen, and this runs again. If it doesn't come up, nobody would know of
          // the question, so then it's the notification after all.
          if (isNew && isTimeToAsk() && opensSheet { app.isWatched }) return@collect
          notices.offers(now)
          notices.alerts(now)
          notices.link(now.link, now.computer)
          notices.ringing(now)
        }
    }
  }

  /** Opens the sheet with the questions. Whether it's really there: Android doesn't say when it keeps it away. */
  private suspend fun opensSheet(isThere: () -> Boolean): Boolean {
    // Someone may have opened the app while this was looking.
    if (isThere()) return true
    OfferActivity.show(this)
    return withTimeoutOrNull(OPENING) { snapshotFlow(isThere).first { it } } != null
  }

  /** Android starts it again if it had to stop it. */
  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int) = START_STICKY

  /** Swiped out of the recent apps. The connection stays, and this is remembered in case the phone ends the app for it. */
  override fun onTaskRemoved(rootIntent: Intent?) = Stopped.swiped(this)

  override fun onDestroy() {
    scope.cancel()
    runCatching { unregisterReceiver(putAway) }
    notices.forgetOffers()
    notices.forgetScreenshot()
    if (awake.isHeld) awake.release()
    super.onDestroy()
  }

  override fun onBind(intent: Intent?): IBinder? = null
}

/** What the service follows. All open [questions] are in it apart from [now], which only has them while nobody is looking. */
private data class Seen(val now: Standing, val isBusy: Boolean, val isWatched: Boolean, val questions: Set<Any>)

/**
 * What the notification says about the computer, when it said [before]. At the edge of the Wi-Fi the
 * connection comes and goes, and every change would touch the notification. So while it's looking,
 * it goes on saying what it said, and only a computer that stays away counts as away.
 */
internal fun steady(before: Reach?, now: Reach): Reach = if (now == Reach.Reconnecting) before ?: now else now
