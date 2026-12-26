package com.nascent.syncbridge.clipboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Which copied texts get "Open". Everything that could lead somewhere else than it seems gets none. */
class WebAddressTest {
  private fun opens(text: String, address: String = text) = assertEquals(address, webAddressIn(text))
  private fun stays(vararg texts: String) = texts.forEach { assertNull(it.take(80), webAddressIn(it)) }

  @Test
  fun `plain addresses open`() {
    opens("https://example.com")
    opens("http://example.com/")
    opens("https://example.com/tickets/2041?day=3&seat=B-12#top")
    opens("https://sub.example.co.uk:8443/a/b.html")
    opens("https://example.com/@someone/a%20b")
    opens("https://example.com?q=(one),two;three")
    opens("http://192.168.1.23:3000/")
    opens("http://localhost:8080")
  }

  @Test
  fun `room around it doesn't matter, and the scheme gets small letters`() {
    opens("  https://example.com/a \n", "https://example.com/a")
    opens("HTTPS://Example.com/A", "https://Example.com/A")
  }

  @Test
  fun `other schemes don't open`() = stays(
    "javascript:alert(1)", "intent://example.com#Intent;scheme=https;end", "file:///sdcard/a", "content://media/external/file/1",
    "syncbridge://192.168.1.2:4000/a/b", "tel:112", "mailto:a@example.com", "ftp://example.com", "data:text/html,a", "market://details?id=a",
    "httpss://example.com", "https:example.com", "https:/example.com", "//example.com", "example.com", "www.example.com", "",
  )

  @Test
  fun `a name in front of the host doesn't open`() = stays(
    "https://bank.example@evil.example", "https://bank.example:443@evil.example/", "https://bank.example%40evil.example",
    "https://user:word@example.com/", "https://@example.com",
  )

  @Test
  fun `text around an address, or two of them, doesn't open`() = stays(
    "See https://example.com", "https://example.com and more", "https://example.com https://evil.example",
    "https://example.com\nhttps://evil.example", "https://exam\nple.com", "https://example.com/a\r\nb", "https://example.com/\ta",
  )

  @Test
  fun `hidden marks and letters that look like others don't open`() = stays(
    "https://example.com/\u202Egpj.exe", "\u200Fhttps://example.com", "https://example.com\u200E", "https://exa\u200Bmple.com",
    "https://example.com\u2066/a\u2069", "https://ex\u0430mple.com", "https://example.com\u2044evil.example", "https://example\u3002com", "https://example.com/\u0000",
  )

  @Test
  fun `backslashes and quotes don't open`() = stays("https://bank.example\\@evil.example", "https:\\\\example.com", "https://example.com/\"a\"", "https://example.com/<a>")

  @Test
  fun `a host that isn't one doesn't open`() = stays(
    "https://", "https:///a", "https://?a", "https://.", "https://.example.com", "https://example..com", "https://example.com.", "https://-a.example",
    "https://a-.example", "https://exam_ple.com", "https://[::1]/", "https://example.com:", "https://example.com:0", "https://example.com:99999", "https://example.com:80a",
  )

  @Test
  fun `numbers in disguise don't open`() = stays(
    "http://2130706433/", "http://0x7f.0.0.1", "http://127.1", "http://0177.0.0.1", "http://1.2.3.256", "http://1.2.3.4.5", "http://example.0x7f",
  )

  @Test
  fun `very long ones don't open`() {
    stays("https://example.com/" + "a".repeat(2_000), "a".repeat(1_000_000))
    // The end of the host is what counts, and it has to be in sight.
    stays("https://www.bank.example." + "a.".repeat(40) + "evil.example/")
    opens("https://example.com/" + "a".repeat(1_500))
  }
}
