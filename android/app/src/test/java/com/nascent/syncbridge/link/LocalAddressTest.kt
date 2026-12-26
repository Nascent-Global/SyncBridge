package com.nascent.syncbridge.link

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** A pairing code may only point at an address on a local network. Everything else is refused. */
class LocalAddressTest {
  /** A made-up fingerprint and a secret that opens nothing. */
  private val rest = "y3oETBmnAnWpXfbIWjAjUe0SEsZ8zR8TBFFFKPumIWI/EvolMW6UXYv-ZmHW2s6myw"

  private fun host(address: String) = localHostOf("syncbridge://$address/$rest")

  @Test
  fun localAddressesPass() {
    assertEquals("192.168.1.20", host("192.168.1.20:48370"))
    assertEquals("10.0.2.2", host("10.0.2.2:1"))
    assertEquals("172.16.0.1", host("172.16.0.1:65535"))
    assertEquals("172.31.255.254", host("172.31.255.254:48370"))
    assertEquals("169.254.7.9", host("169.254.7.9:48370"))
    assertEquals("fe80::1c2a:3bff:fe4d:5e6f", host("[fe80::1c2a:3bff:fe4d:5e6f]:48370"))
    assertEquals("FEBF::1", host("[FEBF::1]:48370"))
    assertEquals("fd12:3456:789a:1::20", host("[fd12:3456:789a:1::20]:48370"))
    assertEquals("fc00:0:0:0:0:0:0:1", host("[fc00:0:0:0:0:0:0:1]:48370"))
    // The engine trims the text too.
    assertEquals("192.168.1.20", localHostOf("  syncbridge://192.168.1.20:48370/$rest\n"))
  }

  @Test
  fun publicAddressesAreRefused() {
    for (address in listOf(
      "8.8.8.8:48370", "172.15.0.1:48370", "172.32.0.1:48370", "192.169.1.1:48370", "169.255.1.1:48370",
      "11.0.0.1:48370", "100.64.0.1:48370", "127.0.0.1:48370", "0.0.0.0:48370", "255.255.255.255:48370",
      "[2001:db8::1]:48370", "[fec0::1]:48370", "[fe7f::1]:48370", "[fbff::1]:48370", "[fe00::1]:48370",
      "[::1]:48370", "[::]:48370", "[::fe80:1]:48370", "[::ffff:192.168.1.20]:48370",
    )) assertNull(address, host(address))
  }

  @Test
  fun namesAreRefused() {
    for (address in listOf(
      "example.com:48370", "localhost:48370", "my-mac.local:48370", "192.168.1.20.example.com:48370",
      "10.example.com:48370", "[fe80.example.com]:48370", "fe80::1:48370",
    )) assertNull(address, host(address))
  }

  @Test
  fun anEmptyHostIsRefused() {
    for (address in listOf("", ":48370", "[]:48370", "[", "]")) assertNull(address, host(address))
    assertNull(localHostOf("syncbridge:///$rest"))
  }

  @Test
  fun malformedLinksAreRefused() {
    for (code in listOf(
      "",
      "syncbridge://",
      "192.168.1.20:48370/$rest",
      "http://192.168.1.20:48370/$rest",
      "SyncBridge://192.168.1.20:48370/$rest",
      "syncbridge:192.168.1.20:48370/$rest",
      // No port, a port that isn't one, and more than a port.
      "syncbridge://192.168.1.20/$rest",
      "syncbridge://192.168.1.20:/$rest",
      "syncbridge://192.168.1.20:65536/$rest",
      "syncbridge://192.168.1.20:-1/$rest",
      "syncbridge://192.168.1.20:48370:1/$rest",
      "syncbridge://[fe80::1]/$rest",
      "syncbridge://[fe80::1]48370/$rest",
      "syncbridge://[fe80::1]:48370]:1/$rest",
      // Someone in front of the address, or behind it.
      "syncbridge://192.168.1.20:48370@8.8.8.8:1/$rest",
      "syncbridge://8.8.8.8@192.168.1.20:48370/$rest",
      "syncbridge://192.168.1.20:48370?x/$rest",
      // Numbers that some programs read differently.
      "syncbridge://010.0.0.1:48370/$rest",
      "syncbridge://0x0a.0.0.1:48370/$rest",
      "syncbridge://10.1:48370/$rest",
      "syncbridge://10.0.0.1.:48370/$rest",
      "syncbridge://10.0.0.256:48370/$rest",
      "syncbridge://192.168.1.20 :48370/$rest",
      "syncbridge://١٠.0.0.1:48370/$rest",
      "syncbridge://[fe80::1%wlan0]:48370/$rest",
      "syncbridge://[fe80:::1]:48370/$rest",
      "syncbridge://[fe80::1::2]:48370/$rest",
      "syncbridge://[fe80:1:2:3:4:5:6:7:8]:48370/$rest",
      "syncbridge://[fe80:1:2:3:4:5:6]:48370/$rest",
      "syncbridge://[fe800::1]:48370/$rest",
      // Parts missing, and parts too many.
      "syncbridge://192.168.1.20:48370",
      "syncbridge://192.168.1.20:48370/fingerprint",
      "syncbridge://192.168.1.20:48370//secret",
      "syncbridge://192.168.1.20:48370/$rest/more",
    )) assertNull(code, localHostOf(code))
  }
}
