package com.nascent.syncbridge.settings

import androidx.annotation.StringRes
import com.nascent.syncbridge.R
import java.io.InputStream
import java.net.ConnectException
import java.net.HttpURLConnection
import java.net.NoRouteToHostException
import java.net.URL
import java.net.UnknownHostException
import javax.net.ssl.HttpsURLConnection
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONArray

/*
 * "Check for updates". This is the one place where the app reaches beyond the local network. It asks
 * GitHub one thing, once for each press, and only then: which release of SyncBridge is the newest.
 * It says no more about this phone than its version, keeps nothing, and downloads nothing.
 */

/** The newest release first, also one that's still called a pre-release. */
private const val QUESTION = "https://api.github.com/repos/Nascent-Global/Syncbridge/releases?per_page=1"

/** Where all of them are. */
private const val RELEASES = "https://github.com/Nascent-Global/Syncbridge/releases"

/** How long GitHub may take altogether, in milliseconds, and how much it may say. */
private const val PATIENCE = 10_000L
internal const val MOST_SAID = 300 * 1024

/** Three numbers, like 0.10.2. They're compared as numbers, one after the other. */
internal data class Version(val major: Int, val minor: Int, val patch: Int) : Comparable<Version> {
  override fun compareTo(other: Version) = compareValuesBy(this, other, { it.major }, { it.minor }, { it.patch })
  override fun toString() = "$major.$minor.$patch"

  companion object {
    private val shape = Regex("(0|[1-9][0-9]{0,5})\\.(0|[1-9][0-9]{0,5})\\.(0|[1-9][0-9]{0,5})")

    /** Null unless the text is exactly one version and nothing else. */
    fun of(text: String): Version? {
      val (major, minor, patch) = shape.matchEntire(text)?.destructured ?: return null
      return Version(major.toInt(), minor.toInt(), patch.toInt())
    }
  }
}

/** What the row on the Settings page has to say. Only for as long as the page is open. */
internal sealed interface Update {
  data object NotAsked : Update
  data object Asking : Update
  data object Newest : Update

  /** There's a newer one. */
  data class Out(val version: Version) : Update

  data object NoInternet : Update
  data object NoAnswer : Update

  /** GitHub only answers so many questions an hour from one network, and that's used up. */
  data object TooMany : Update

  /** GitHub answered, but shows no release of SyncBridge: there's none, or it's not for everyone to see. */
  data object NoReleases : Update
}

/** The page of one release. It's made here from the version, so nothing the answer says can lead anywhere else. */
internal fun pageOf(version: Version) = "$RELEASES/tag/v$version"

/** What an answer means for someone who has [mine]. [tag] is GitHub's word for the newest release, or null if it named none. */
internal fun updateFrom(tag: String?, mine: Version): Update {
  val theirs = tag?.takeIf { it.startsWith("v") }?.let { Version.of(it.drop(1)) } ?: return Update.NoReleases
  return if (theirs > mine) Update.Out(theirs) else Update.Newest
}

/** What it means that GitHub answered with this number and no list. Not found is what it says of a repository that isn't public. */
internal fun updateFrom(code: Int): Update = when (code) {
  in 300..399, HttpURLConnection.HTTP_NOT_FOUND, HttpURLConnection.HTTP_GONE -> Update.NoReleases
  HttpURLConnection.HTTP_FORBIDDEN, 429 -> Update.TooMany
  else -> Update.NoAnswer
}

/** What went wrong when it couldn't be asked at all. */
internal fun updateFrom(trouble: Throwable): Update = when (trouble) {
  is UnknownHostException, is ConnectException, is NoRouteToHostException -> Update.NoInternet
  else -> Update.NoAnswer
}

/** Everything that's said, or null if it's more than [most] bytes. What's too long isn't read to its end. */
internal fun InputStream.readAtMost(most: Int): ByteArray? {
  val room = ByteArray(most + 1)
  var count = 0
  while (count < room.size) {
    val more = read(room, count, room.size - count)
    if (more < 0) return room.copyOf(count)
    count += more
  }
  return null
}

/** The only thing that's looked at: the tag of the first release in the list. */
private fun firstTagIn(list: String): String? = runCatching { JSONArray(list).optJSONObject(0)?.optString("tag_name") }.getOrNull()

/**
 * Asks once. [version] is this app's own. It never takes longer than [PATIENCE], and when whoever
 * asked is gone, the connection is cut off.
 */
internal suspend fun askForUpdate(version: String): Update {
  val mine = Version.of(version) ?: return Update.NoReleases
  val answer = CompletableDeferred<Update>()
  val connection = runCatching { URL(QUESTION).openConnection() as HttpsURLConnection }.getOrNull() ?: return Update.NoAnswer
  // Beside whoever asked: looking up a name can't be stopped, and nobody should have to wait for it.
  CoroutineScope(Dispatchers.IO).launch { answer.complete(runCatching { connection.ask(mine) }.getOrElse(::updateFrom)) }
  try {
    return withTimeoutOrNull(PATIENCE) { answer.await() } ?: Update.NoAnswer
  } finally {
    CoroutineScope(Dispatchers.IO).launch { runCatching { connection.disconnect() } }
  }
}

private fun HttpsURLConnection.ask(mine: Version): Update {
  connectTimeout = PATIENCE.toInt()
  readTimeout = PATIENCE.toInt()
  // Not to anywhere else, whatever the answer says.
  instanceFollowRedirects = false
  useCaches = false
  setRequestProperty("Accept", "application/vnd.github+json")
  // Android's own name for it would say which phone this is.
  setRequestProperty("User-Agent", "SyncBridge/$mine")
  if (responseCode != HttpURLConnection.HTTP_OK) return updateFrom(responseCode)
  val said = inputStream.use { it.readAtMost(MOST_SAID) } ?: return Update.NoReleases
  return updateFrom(firstTagIn(said.toString(Charsets.UTF_8)), mine)
}

/** The words of the row, and what can be pressed. A [title] or [detail] with a version in it gets it from [version]. */
internal data class UpdateWords(@param:StringRes val title: Int, @param:StringRes val detail: Int, val version: Version?, val press: Press) {
  enum class Press {
    /** The whole row asks. */
    Ask,

    /** Nothing: it's asking, or there's nothing left to do. */
    Nothing,
    Open,
    TryAgain,
  }
}

internal fun wordsFor(update: Update): UpdateWords = when (update) {
  Update.NotAsked -> UpdateWords(R.string.update_check, R.string.update_check_detail, null, UpdateWords.Press.Ask)
  Update.Asking -> UpdateWords(R.string.update_asking, R.string.update_asking_detail, null, UpdateWords.Press.Nothing)
  Update.Newest -> UpdateWords(R.string.update_newest, R.string.update_have, null, UpdateWords.Press.Nothing)
  is Update.Out -> UpdateWords(R.string.update_out, R.string.update_have, update.version, UpdateWords.Press.Open)
  Update.NoInternet -> UpdateWords(R.string.update_no_internet, R.string.update_no_internet_detail, null, UpdateWords.Press.TryAgain)
  Update.NoAnswer -> UpdateWords(R.string.update_no_answer, R.string.update_no_answer_detail, null, UpdateWords.Press.TryAgain)
  Update.TooMany -> UpdateWords(R.string.update_too_many, R.string.update_too_many_detail, null, UpdateWords.Press.TryAgain)
  Update.NoReleases -> UpdateWords(R.string.update_no_releases, R.string.update_no_releases_detail, null, UpdateWords.Press.TryAgain)
}
