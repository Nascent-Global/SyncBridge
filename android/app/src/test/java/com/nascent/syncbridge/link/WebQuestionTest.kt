package com.nascent.syncbridge.link

import com.nascent.syncbridge.R
import com.nascent.syncbridge.share.Refusal
import com.nascent.syncbridge.share.refusal
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What's said about a web address before it's opened. The engine has checked it by then. */
class WebQuestionTest {
  @Test
  fun `the host is whole, and as it stands there`() {
    assertEquals("example.com", hostIn("https://example.com/tickets/2041?seat=14C"))
    assertEquals("example.com", hostIn("https://example.com:8443"))
    assertEquals("example.com", hostIn("https://example.com?next=https://other.example"))
    assertEquals("example.com", hostIn("http://example.com#top"))
    assertEquals("Never turned into other letters", "xn--pple-43d.com", hostIn("https://xn--pple-43d.com/"))
    val long = "a".repeat(20) + "." + "b".repeat(20) + ".example.org"
    assertEquals(long, hostIn("https://$long/x"))
  }

  @Test
  fun `nothing to say about an ordinary page`() {
    for (address in listOf("https://example.com/a", "https://sub.example.co.uk", "https://8.8.8.8/", "https://172.32.0.1/", "https://local.example.com/"))
      assertTrue(address, beware(address).isEmpty())
  }

  @Test
  fun `one that isn't encrypted says so`() {
    assertEquals(listOf(Beware.NotEncrypted), beware("http://example.com/"))
  }

  @Test
  fun `a device on this network, or this phone, says so first`() {
    for (host in listOf("192.168.1.1", "10.0.0.7:8080", "172.16.0.1", "172.31.9.9", "169.254.1.1", "100.64.0.1", "router", "printer.local", "nas.lan", "box.home.arpa"))
      assertEquals(host, listOf(Beware.ThisNetwork), beware("https://$host/"))
    for (host in listOf("localhost", "LOCALHOST:3000", "app.localhost", "127.0.0.1", "127.9.9.9", "0.0.0.0"))
      assertEquals(host, listOf(Beware.ThisPhone), beware("https://$host/"))
    assertEquals(listOf(Beware.ThisNetwork, Beware.NotEncrypted), beware("http://192.168.1.1/admin"))
  }

  @Test
  fun `only one that surely fits can be opened from the notification`() {
    fun fits(address: String, textSize: Float = 1f, wide: Int = 411) = fitsNotification(address, textSize, wide)
    assertTrue(fits("https://example.com/however/long/the/rest/of/it/may/be"))
    assertFalse("Its end could be cut off", fits("https://bank.example.com.other.example/"))
    assertFalse("Larger text", fits("https://example.com/", textSize = 1.15f))
    assertFalse("A narrow screen, or everything drawn larger", fits("https://example.com/", wide = 320))
    assertFalse(fits("http://example.com/"))
    assertFalse(fits("https://192.168.1.1/"))
  }

  @Test
  fun `a shared address is found beside the title of its page`() {
    val check = { text: String -> text.takeIf { it.startsWith("https://") && ' ' !in it && '\n' !in it } }
    assertEquals("https://a.example/x", addressIn("https://a.example/x", check))
    assertEquals("https://a.example/x", addressIn("Your tickets\nhttps://a.example/x", check))
    assertNull("Which one?", addressIn("https://a.example https://b.example", check))
    assertNull(addressIn("no address here", check))
    assertNull("The engine says no", addressIn("see http://a.example", check))
  }

  @Test
  fun `every answer from the computer has its words`() {
    for (offer in listOf(null, LinkOffer.Waiting, LinkOffer.Opened)) assertNull(refusal(offer))
    assertEquals(Refusal(R.string.remote_said_no, R.string.open_there_not), refusal(LinkOffer.SaidNo))
    assertEquals(Refusal(R.string.remote_unanswered, R.string.open_there_not), refusal(LinkOffer.Unanswered))
    assertEquals(Refusal(R.string.sheet_nothing_sent, R.string.open_there_too_old), refusal(LinkOffer.TooOld))
    assertEquals("Only that can work the next time", LinkOffer.entries.filter { refusal(it)?.canTryAgain == true }, listOf(LinkOffer.Away))
  }
}
