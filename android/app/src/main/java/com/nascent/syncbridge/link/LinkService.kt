package com.nascent.syncbridge.link

import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.IBinder
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import androidx.compose.runtime.snapshotFlow
import com.nascent.syncbridge.SyncBridgeApp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

private const val AN_HOUR = 60 * 60 * 1000L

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

  /** The offers that the pop-up was already opened for. */
  private var asked = emptySet<Long>()

  override fun onCreate() {
    super.onCreate()
    val app = application as SyncBridgeApp
    val bridge = app.bridge
    notices = Notices(this)
    awake = getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "syncbridge:file")
    awake.setReferenceCounted(false)

    fun standing(): Standing {
      val files = bridge.transfers
      // Which file is moving matters, how far it is doesn't: that would change many times a second.
      val moving = files.lastOrNull { it.status is Status.Moving }?.copy(status = Status.Waiting)
      // While the app is on screen, it asks there.
      val offers = if (app.isWatched) emptyList() else files.filter { it.status == Status.Offered }
      // With sync on it's on the clipboard already, so there's nothing to ask.
      val clip = if (app.isWatched || bridge.syncsClipboard) null else bridge.clip
      val saved = files.filter { it.direction == Direction.ToPhone && it.status == Status.Finished }
      return Standing(bridge.computer, bridge.reach, moving, offers, clip, saved, !app.isWatched && bridge.takesWithoutAsking)
    }

    try {
      startForeground(Notices.LINK_ID, notices.link(standing()), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
    } catch (error: RuntimeException) {
      // Android can refuse, for instance when the app was started from the background.
      Log.w("SyncBridge", "Can't stay connected in the background", error)
      stopSelf()
      return
    }
    scope.launch {
      snapshotFlow { standing() to bridge.transfers.any { it.status is Status.Moving || it.status == Status.Waiting } }
        .collect { (now, isBusy) ->
          startForeground(Notices.LINK_ID, notices.link(now), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
          notices.offers(now)
          // If it was allowed, the question also comes up by itself, over whatever is open.
          val unasked = now.offers.map { it.id }.filter { it !in asked }
          if (unasked.isNotEmpty() && Settings.canDrawOverlays(this@LinkService)) OfferActivity.show(this@LinkService)
          // Everything that's offered, not only what this would ask about now: while the question
          // is open the app counts as on screen, and closing it must not open it a second time.
          asked = bridge.transfers.filter { it.status == Status.Offered }.map { it.id }.toSet()
          notices.clip(now)
          notices.saved(now)
          // Let go after an hour whatever happens, so a mistake here can never drain the battery.
          if (isBusy) awake.acquire(AN_HOUR) else if (awake.isHeld) awake.release()
        }
    }
  }

  /** Android starts it again if it had to stop it. */
  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int) = START_STICKY

  override fun onDestroy() {
    scope.cancel()
    notices.forgetOffers()
    if (awake.isHeld) awake.release()
    super.onDestroy()
  }

  override fun onBind(intent: Intent?): IBinder? = null
}
