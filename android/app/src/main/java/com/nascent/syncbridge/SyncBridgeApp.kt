package com.nascent.syncbridge

import android.app.Activity
import android.app.Application
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import com.nascent.syncbridge.link.EngineBridge
import com.nascent.syncbridge.link.LinkService
import com.nascent.syncbridge.link.Stopped
import com.nascent.syncbridge.ui.theme.settleTheme
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.system.exitProcess
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/**
 * When a stopped app that Android started leaves again. For about 10 seconds after an app died,
 * Android may still attach its notification listener once more, and leaving while that's attached
 * makes Android start the app yet again.
 */
private const val LEAVE_AFTER = 15_000L

class SyncBridgeApp : Application() {
  /** One for the whole app, so the connection outlives the screens. */
  val bridge: EngineBridge by lazy { EngineBridge(this) }

  /** How many screens of the app are showing right now. */
  private var screens by mutableIntStateOf(0)

  /** Whether the app is on screen. If it is, a file that's offered needs no notification. */
  val isWatched get() = screens > 0

  /**
   * Someone stopped the app on purpose, and hasn't opened it since. Android may still start it, to
   * bring back its service or for the phone's notifications. Then it connects to nothing, shows
   * nothing, and leaves again. Nothing may touch [bridge] while this is true.
   */
  var isStopped by mutableStateOf(false)
    private set
  private val stopped by lazy { Stopped(this) }

  private val main = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

  override fun onCreate() {
    super.onCreate()
    // Before anything is saved: a phone that has nothing saved yet is one that never had SyncBridge.
    settleTheme(this)
    isStopped = stopped.check()
    announceChanges()
    registerActivityLifecycleCallbacks(
      object : ActivityLifecycleCallbacks {
        override fun onActivityStarted(activity: Activity) = watch(1)
        override fun onActivityStopped(activity: Activity) = watch(-1)
        override fun onActivityPreCreated(activity: Activity, saved: Bundle?) = opened()
        override fun onActivityCreated(activity: Activity, saved: Bundle?) = Unit
        override fun onActivityResumed(activity: Activity) = Unit
        override fun onActivityPaused(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, state: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
      },
    )
    if (isStopped) Handler(Looper.getMainLooper()).postDelayed({ if (isStopped) exitProcess(0) }, LEAVE_AFTER)
    main.launch {
      snapshotFlow { isStopped }.first { !it }
      // While it was stopped the app had Android set its notification listener aside. Android
      // doesn't attach it again by itself, so it's asked to, now that the app is open again.
      bridge.lookAtAlertAccess()
      stayConnectedIfChosen()
    }
  }

  /** Someone opened one of the app's screens. */
  private fun opened() {
    if (!isStopped) return
    isStopped = false
    stopped.forget()
  }

  private fun watch(change: Int) {
    screens += change
    bridge.isWatched = isWatched
  }

  /**
   * Stays connected while the app is closed, for as long as there's a computer and "Connect by
   * itself" is on. Nothing is decided before the engine has said whether there is a computer.
   */
  private suspend fun stayConnectedIfChosen() {
    val service = Intent(this, LinkService::class.java)
    // Made here, not while watching it: state can't be created inside of `snapshotFlow`.
    val bridge = bridge
    snapshotFlow { if (bridge.isReady) bridge.computer != null && bridge.connectsByItself == true else null }
      .filterNotNull()
      .collect { wanted ->
        // Android refuses when the app is in the background. Then it starts with the next visit.
        runCatching { if (wanted) startForegroundService(service) else stopService(service) }
          .onFailure { Log.w("SyncBridge", "Couldn't start staying connected", it) }
      }
  }

  /**
   * Compose tells its listeners about changed state only while a screen is showing. This does the
   * same without one, so the background service can follow the bridge too.
   */
  private fun announceChanges() {
    val handler = Handler(Looper.getMainLooper())
    val isAsked = AtomicBoolean(false)
    Snapshot.registerGlobalWriteObserver {
      if (isAsked.compareAndSet(false, true)) {
        handler.post {
          isAsked.set(false)
          Snapshot.sendApplyNotifications()
        }
      }
    }
  }
}
