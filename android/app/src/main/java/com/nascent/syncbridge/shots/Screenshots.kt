package com.nascent.syncbridge.shots

/*
 * Which file in the chosen folder is a screenshot, and when one is offered to the computer. None of
 * this knows Android, so that a test can go through it.
 */

/** One file in a folder, as Android's file picker lists it. [id] is its own there. */
internal class Shot(val id: String, val name: String, val type: String?, val size: Long, val changedAt: Long)

/** What a phone calls the folder it keeps them in. */
internal fun isScreenshotsFolder(name: String) = name.trim().lowercase() in setOf("screenshots", "screenshot")

/**
 * Whether a file in the folder called [folder] is a screenshot: a picture that lies in a folder
 * called Screenshots, or whose own name begins with "Screenshot". So someone can choose all of
 * Pictures, and a photo is never offered. One that begins with a dot isn't finished yet.
 */
internal fun isScreenshot(folder: String, name: String, type: String?) =
  type?.startsWith("image/") == true && !name.startsWith(".") && (isScreenshotsFolder(folder) || name.startsWith("Screenshot", ignoreCase = true))

/** Older than this, in milliseconds, it wasn't just taken. */
internal const val JUST_NOW = 10_000L

/** The phone's clock and its files' times can be this far apart. */
private const val ABOUT = 2_000L

/** Offers each screenshot once, and only right after it was taken. */
internal class Offers {
  /** What was offered already. A file that was named or saved anew keeps its place here. */
  private val offered = LinkedHashSet<String>()

  /** The newest of [shots] that's due [now], if one is. It counts as offered from here on. */
  fun next(shots: List<Shot>, now: Long): Shot? {
    val shot = shots.filter { it.size > 0 && it.changedAt in now - JUST_NOW..now + ABOUT && it.id !in offered }.maxByOrNull { it.changedAt } ?: return null
    // An older one that came at the same moment isn't offered after it.
    offered += shots.filter { it.changedAt <= shot.changedAt && it.changedAt >= now - JUST_NOW }.map { it.id }
    while (offered.size > 50) offered.remove(offered.first())
    return shot
  }
}

/**
 * The least time between two looks at the folder, in milliseconds. A new screenshot is still offered
 * at the end of it: it counts as just taken for longer than that.
 */
internal const val BETWEEN = 4_000L

/** Keeps the looks apart. Times are by a clock that only counts on. */
internal class Gap {
  private var last: Long? = null

  fun listed(now: Long) {
    last = now
  }

  /** How long until the next look may be. */
  fun left(now: Long) = last?.let { (it + BETWEEN - now).coerceIn(0, BETWEEN) } ?: 0
}

/** How the chosen folder stands. */
sealed interface Chosen {
  data object None : Chosen

  /** [isOwn] when it's the screenshots' own folder. Any other is taken too, and then it's said what in it counts. */
  data class There(val name: String, val isOwn: Boolean) : Chosen

  /** It was renamed or deleted, or Android's settings took the access away. */
  data object Gone : Chosen
}

/** [name] is what the folder is called now, if Android still lets this app see it. */
internal fun chosen(isAnyChosen: Boolean, name: String?) = when {
  !isAnyChosen -> Chosen.None
  name == null -> Chosen.Gone
  else -> Chosen.There(name, isScreenshotsFolder(name))
}
