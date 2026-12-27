package com.nascent.syncbridge.link

import android.app.NotificationManager
import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.Ringtone
import android.media.RingtoneManager
import android.os.Build
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.VibratorManager
import androidx.annotation.StringRes
import com.nascent.syncbridge.R

/** It never rings longer than this, whatever the computer says or doesn't say. */
internal const val RINGS_FOR = 60_000L

/** The computer's own minute and this one never end at the same moment. */
private const val ABOUT = 5_000L

/** How a ring ended. */
internal enum class RingEnd { StoppedHere, StoppedThere, Over, Lost }

/** What the computer's stop means after ringing for [long]. It says the same when its person stopped it and when the minute is over. */
internal fun endedThere(long: Long) = if (long >= RINGS_FOR - ABOUT) RingEnd.Over else RingEnd.StoppedThere

/** Whether a notification stays that says why the phone rang: only when nobody stopped it, here or there. */
internal fun leavesNotice(end: RingEnd) = end == RingEnd.Over

/**
 * What a ring does on a phone that's set like this one. When it makes no sound, [why] says so,
 * because someone who looks at the phone sees that it rings, and hears nothing.
 */
enum class RingHow(@param:StringRes val why: Int?) {
  Sounds(null),
  Vibrates(R.string.ring_vibrates),
  Silent(R.string.ring_silent),
  DoNotDisturb(R.string.ring_not_disturbed),
}

/** The phone's own setting decides, as for a call. [mode] is the ringer's, and [volume] how loud it is set. */
internal fun ringHow(mode: Int, volume: Int, isUndisturbed: Boolean) = when {
  isUndisturbed -> RingHow.DoNotDisturb
  mode == AudioManager.RINGER_MODE_VIBRATE -> RingHow.Vibrates
  mode == AudioManager.RINGER_MODE_SILENT || volume == 0 -> RingHow.Silent
  else -> RingHow.Sounds
}

/** Rings like a call does: the phone's ringtone, as loud as calls are. It changes no volume and no setting. */
class Ringer(private val context: Context) {
  private val audio = context.getSystemService(AudioManager::class.java)
  private val vibrator = context.getSystemService(VibratorManager::class.java).defaultVibrator
  private val how = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build()

  /** Music makes way for it, and goes on after. */
  private val focus = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT).setAudioAttributes(how).build()
  private var sound: Ringtone? = null

  /** Starts, and says what this phone's setting made of it. */
  fun start(): RingHow {
    stop()
    val filter = context.getSystemService(NotificationManager::class.java).currentInterruptionFilter
    val isUndisturbed = filter != NotificationManager.INTERRUPTION_FILTER_ALL && filter != NotificationManager.INTERRUPTION_FILTER_UNKNOWN
    return ringHow(audio.ringerMode, audio.getStreamVolume(AudioManager.STREAM_RING), isUndisturbed).also {
      if (it == RingHow.Sounds) sound() else if (it == RingHow.Vibrates) vibrate()
    }
  }

  private fun sound() {
    // Someone may have chosen no ringtone at all, but wants to find the phone.
    val which = listOf(RingtoneManager.TYPE_RINGTONE, RingtoneManager.TYPE_ALARM, RingtoneManager.TYPE_NOTIFICATION)
      .firstNotNullOfOrNull { RingtoneManager.getActualDefaultRingtoneUri(context, it) } ?: return
    sound = runCatching { RingtoneManager.getRingtone(context, which) }.getOrNull()?.apply {
      audioAttributes = how
      isLooping = true
      audio.requestAudioFocus(focus)
      play()
    }
  }

  private fun vibrate() {
    // A second on, a second off, for as long as it rings.
    val pattern = VibrationEffect.createWaveform(longArrayOf(0, 1000, 1000), 0)
    if (Build.VERSION.SDK_INT >= 33) {
      vibrator.vibrate(pattern, VibrationAttributes.createForUsage(VibrationAttributes.USAGE_RINGTONE))
    } else {
      @Suppress("DEPRECATION")
      vibrator.vibrate(pattern, how)
    }
  }

  fun stop() {
    vibrator.cancel()
    val was = sound ?: return
    sound = null
    was.stop()
    audio.abandonAudioFocusRequest(focus)
  }
}
