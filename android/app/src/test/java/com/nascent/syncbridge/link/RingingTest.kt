package com.nascent.syncbridge.link

import android.app.NotificationManager
import android.media.AudioManager
import org.junit.Assert.assertEquals
import org.junit.Test

/** When a notification stays that says why the phone rang. */
class RingingTest {
  @Test
  fun `the computer's stop is its person's, or the end of the minute`() {
    assertEquals(RingEnd.StoppedThere, endedThere(0))
    assertEquals(RingEnd.StoppedThere, endedThere(40_000))
    assertEquals(RingEnd.Over, endedThere(59_000))
    assertEquals(RingEnd.Over, endedThere(61_000))
  }

  @Test
  fun `the phone's own setting decides whether there's a sound`() {
    assertEquals(RingHow.Sounds, ringHow(AudioManager.RINGER_MODE_NORMAL, volume = 5, isUndisturbed = false))
    assertEquals(RingHow.Vibrates, ringHow(AudioManager.RINGER_MODE_VIBRATE, volume = 0, isUndisturbed = false))
    assertEquals(RingHow.Silent, ringHow(AudioManager.RINGER_MODE_SILENT, volume = 0, isUndisturbed = false))
    assertEquals("Turned all the way down", RingHow.Silent, ringHow(AudioManager.RINGER_MODE_NORMAL, volume = 0, isUndisturbed = false))
    for (mode in listOf(AudioManager.RINGER_MODE_NORMAL, AudioManager.RINGER_MODE_VIBRATE, AudioManager.RINGER_MODE_SILENT))
      assertEquals(RingHow.DoNotDisturb, ringHow(mode, volume = 5, isUndisturbed = true))
  }

  @Test
  fun `whenever there's no sound, it says why`() {
    assertEquals(listOf(RingHow.Sounds), RingHow.entries.filter { it.why == null })
  }

  @Test
  fun `a new channel is never louder than the one it came from`() {
    val (off, low, high) = Triple(NotificationManager.IMPORTANCE_NONE, NotificationManager.IMPORTANCE_LOW, NotificationManager.IMPORTANCE_HIGH)
    assertEquals("A new install", high, noLouderThan(null, high))
    for (before in listOf(off, low, high)) assertEquals(before, noLouderThan(before, high))
  }

  @Test
  fun `only a ring that nobody stopped leaves something`() {
    assertEquals(listOf(RingEnd.Over), RingEnd.entries.filter(::leavesNotice))
  }
}
