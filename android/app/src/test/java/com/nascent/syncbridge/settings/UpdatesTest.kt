package com.nascent.syncbridge.settings

import com.nascent.syncbridge.R
import com.nascent.syncbridge.settings.UpdateWords.Press
import java.io.ByteArrayInputStream
import java.io.InputStream
import java.net.ConnectException
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import javax.net.ssl.SSLHandshakeException
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What GitHub's answer means, and what the row on the Settings page says. */
class UpdatesTest {
  private val mine = Version(0, 9, 0)

  @Test
  fun `versions are compared as numbers`() {
    val sorted = listOf("0.2.0", "0.9.0", "0.9.1", "0.10.0", "1.0.0", "1.0.10", "2.0.0").map { Version.of(it)!! }
    assertEquals(sorted, sorted.shuffled().sorted())
    assertEquals("0.10.0", Version(0, 10, 0).toString())
  }

  @Test
  fun `a newer one is out, and the same or an older one isn't`() {
    assertEquals(Update.Out(Version(0, 10, 0)), updateFrom("v0.10.0", mine))
    for (tag in listOf("v0.9.0", "v0.8.12", "v0.0.1")) assertEquals(tag, Update.Newest, updateFrom(tag, mine))
  }

  @Test
  fun `a tag that isn't exactly a version counts as no release`() {
    for (tag in listOf(
      null, "", "v", "0.10.0", "V0.10.0", "v0.10", "v0.10.0.1", "v0.10.0-beta", "v0.10.0 ", " v0.10.0", "v0.10.0\n", "vv0.10.0", "v00.10.0",
      "v-1.0.0", "v1.0.99999999999999999999", "v१.0.0", "latest", "v" + "1".repeat(100_000),
    )) assertEquals("${tag?.take(30)}", Update.NoReleases, updateFrom(tag, mine))
  }

  @Test
  fun `the page is made from the version alone`() {
    val page = pageOf(Version(0, 10, 0))
    assertEquals("https://github.com/Nascent-Global/Syncbridge/releases/tag/v0.10.0", page)
    // Whatever a tag tries, either it's that version or there's no page at all.
    for (tag in listOf("v0.10.0/../../download/x.apk", "v0.10.0?a", "v0.10.0#a", "download/v0.10.0/x.apk")) assertEquals(tag, Update.NoReleases, updateFrom(tag, mine))
  }

  @Test
  fun `an answer without a list`() {
    for (code in listOf(301, 302, 404, 410)) assertEquals("$code", Update.NoReleases, updateFrom(code))
    for (code in listOf(403, 429)) assertEquals("$code", Update.TooMany, updateFrom(code))
    for (code in listOf(500, 503, -1)) assertEquals("$code", Update.NoAnswer, updateFrom(code))
  }

  @Test
  fun `no answer at all`() {
    assertEquals(Update.NoInternet, updateFrom(UnknownHostException()))
    assertEquals(Update.NoInternet, updateFrom(ConnectException()))
    assertEquals(Update.NoAnswer, updateFrom(SocketTimeoutException()))
    assertEquals(Update.NoAnswer, updateFrom(SSLHandshakeException("")))
    assertEquals(Update.NoAnswer, updateFrom(IllegalStateException()))
  }

  @Test
  fun `far too much isn't read to its end`() {
    val some = ByteArray(1_000) { it.toByte() }
    assertArrayEquals(some, ByteArrayInputStream(some).readAtMost(1_000))
    assertArrayEquals(ByteArray(0), ByteArrayInputStream(ByteArray(0)).readAtMost(1_000))
    var read = 0
    val endless = object : InputStream() {
      override fun read() = 0.also { read++ }
      override fun read(to: ByteArray, from: Int, count: Int) = minOf(count, 700).also { read += it }
    }
    assertNull(endless.readAtMost(1_000))
    assertEquals(1_001, read)
  }

  @Test
  fun `every state has its words, and only some can be pressed`() {
    assertEquals(UpdateWords(R.string.update_check, R.string.update_check_detail, null, Press.Ask), wordsFor(Update.NotAsked))
    assertEquals("It can't be asked twice", Press.Nothing, wordsFor(Update.Asking).press)
    assertEquals(UpdateWords(R.string.update_newest, R.string.update_have, null, Press.Nothing), wordsFor(Update.Newest))
    assertEquals(UpdateWords(R.string.update_out, R.string.update_have, Version(0, 10, 0), Press.Open), wordsFor(Update.Out(Version(0, 10, 0))))
    val troubles = listOf(Update.NoInternet, Update.NoAnswer, Update.TooMany, Update.NoReleases).map(::wordsFor)
    assertTrue(troubles.all { it.press == Press.TryAgain })
    assertEquals("Each says what happened", 4, troubles.map { it.title }.toSet().size)
  }
}
