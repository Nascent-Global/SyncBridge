package com.nascent.syncbridge.link

import android.app.ActivityManager.RunningAppProcessInfo.IMPORTANCE_CACHED
import android.app.ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND_SERVICE
import android.app.ApplicationExitInfo
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The words in here are the ones Android 16 wrote down on an emulator. */
class StoppedTest {
  private fun ending(reason: Int, description: String = "", status: Int = 0, importance: Int = IMPORTANCE_FOREGROUND_SERVICE) =
    Ending(reason, status, importance, description, time = 1_000_000)

  private fun wasStopped(ending: Ending, swipedAt: Long = 0, tellsMemory: Boolean = true) =
    com.nascent.syncbridge.link.wasStopped(ending, swipedAt, tellsMemory)

  private val killed = ending(ApplicationExitInfo.REASON_SIGNALED, status = 9)

  @Test
  fun stoppingItOnPurposeCounts() {
    assertTrue(wasStopped(ending(ApplicationExitInfo.REASON_USER_REQUESTED, "stop com.nascent.syncbridge due to from pid 6926")))
    assertTrue(wasStopped(ending(ApplicationExitInfo.REASON_USER_REQUESTED, "fully stop com.nascent.syncbridge/0 by user request")))
    // A phone maker's own list just kills it.
    assertTrue(wasStopped(killed))
    assertTrue(wasStopped(ending(ApplicationExitInfo.REASON_OTHER, "one key clean")))
  }

  @Test
  fun closingItDoesNot() {
    assertFalse(wasStopped(ending(ApplicationExitInfo.REASON_USER_REQUESTED, "remove task")))
    // Some phones kill an app that's swiped away.
    assertFalse(wasStopped(killed, swipedAt = 999_000))
    // Swiped away first, and then stopped as well.
    assertTrue(wasStopped(killed, swipedAt = 995_000))
  }

  @Test
  fun whatNobodyAskedForDoesNot() {
    assertFalse(wasStopped(ending(ApplicationExitInfo.REASON_USER_REQUESTED, "stop com.nascent.syncbridge due to installPackageLI")))
    for (reason in listOf(
      ApplicationExitInfo.REASON_LOW_MEMORY, ApplicationExitInfo.REASON_CRASH, ApplicationExitInfo.REASON_CRASH_NATIVE,
      ApplicationExitInfo.REASON_ANR, ApplicationExitInfo.REASON_EXIT_SELF, ApplicationExitInfo.REASON_PERMISSION_CHANGE,
      ApplicationExitInfo.REASON_PACKAGE_UPDATED,
    )) assertFalse("$reason", wasStopped(ending(reason)))
    // It may have been about memory, and this phone wouldn't say.
    assertFalse(wasStopped(killed, tellsMemory = false))
    // It wasn't doing anything, so the phone just tidied up.
    assertFalse(wasStopped(ending(ApplicationExitInfo.REASON_OTHER, "too many cached", importance = IMPORTANCE_CACHED)))
    assertFalse(wasStopped(ending(ApplicationExitInfo.REASON_SIGNALED, status = 6)))
  }

  @Test
  fun shortGapsAreNotMentioned() {
    val said = listOf(Reach.Reconnecting, Reach.Here, Reach.Reconnecting, Reach.Here, Reach.Reconnecting, Reach.Away, Reach.Reconnecting, Reach.Away)
      .runningFold(null as Reach?) { before, now -> steady(before, now) }.drop(1)
    assertEquals(listOf(Reach.Reconnecting, Reach.Here, Reach.Here, Reach.Here, Reach.Here, Reach.Away, Reach.Away, Reach.Away), said)
  }
}
