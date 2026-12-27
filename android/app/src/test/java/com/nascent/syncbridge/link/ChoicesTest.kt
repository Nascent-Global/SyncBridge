package com.nascent.syncbridge.link

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What was allowed for a computer comes back for that computer, and for no other. */
class ChoicesTest {
  private val mac = "a1".repeat(32)
  private val other = "b2".repeat(32)
  private val everything = Choices(
    byItself = true, takesWithoutAsking = true, showsAlerts = true, onlyLocked = false, quiet = setOf("org.bank", "org.chat"), syncsClipboard = true,
  )

  @Test
  fun `the same fingerprint gets its choices back`() {
    val after = everything.forAnother()
    assertEquals(everything, Known().with(mac, everything).choicesFor(mac, after))
    assertEquals("Also after the app was closed", everything, Known.from(Known().with(mac, everything).toText()).choicesFor(mac, after))
  }

  @Test
  fun `another one starts with alerts on, and nothing else allowed`() {
    val known = Known().with(mac, everything)
    // One letter off, cut short, longer, in capitals, or none at all.
    for (fingerprint in listOf(other, "b" + mac.drop(1), mac.dropLast(1), mac + "a", mac.uppercase(), "")) {
      val its = known.choicesFor(fingerprint, everything)
      assertNull(its.byItself)
      assertFalse(its.takesWithoutAsking)
      assertTrue(its.showsAlerts)
      assertTrue("Only while the phone is locked", its.onlyLocked)
    }
  }

  @Test
  fun `without a computer nothing is on`() {
    val its = Known().with(mac, everything).choicesFor(null, everything)
    assertFalse(its.showsAlerts)
    assertFalse(its.takesWithoutAsking)
    // And the next new one starts like any other.
    assertTrue(Known().choicesFor(other, its).showsAlerts)
  }

  @Test
  fun `alerts that were switched off stay off for that computer, and only for it`() {
    val off = everything.copy(showsAlerts = false)
    val known = Known.from(Known().with(mac, off).toText())
    assertFalse(known.choicesFor(mac, off.forNobody()).showsAlerts)
    assertTrue(known.choicesFor(other, off.forNobody()).showsAlerts)
  }

  @Test
  fun `what was forbidden stays forbidden for another one`() {
    val its = Known().choicesFor(other, everything.copy(syncsClipboard = false))
    assertEquals(everything.quiet, its.quiet)
    assertFalse(its.syncsClipboard)
  }

  @Test
  fun `the last choice counts, and each computer has its own`() {
    val less = everything.copy(showsAlerts = false)
    val known = Known().with(mac, everything).with(other, everything).with(mac, less)
    assertEquals(less, known.choicesFor(mac, everything))
    assertEquals(everything, known.choicesFor(other, less))
    assertEquals(2, known.all.size)
  }

  @Test
  fun `only the last few are kept`() {
    var known = Known()
    for (i in 0..MOST_KNOWN) known = known.with("computer$i", everything)
    assertEquals(MOST_KNOWN, known.all.size)
    assertFalse("The oldest is gone", known.choicesFor("computer0", everything).takesWithoutAsking)
    assertTrue(known.choicesFor("computer1", everything.forAnother()).takesWithoutAsking)
  }

  @Test
  fun `every choice survives being written down`() {
    for (byItself in listOf(true, false, null)) for (bits in 0..31) {
      val its = Choices(byItself, bits and 1 > 0, bits and 2 > 0, bits and 4 > 0, if (bits and 1 > 0) setOf("a.b", "c.d") else emptySet(), bits and 8 > 0, bits and 16 > 0)
      assertEquals(its, Known.from(Known().with(mac, its).toText()).choicesFor(mac, everything))
    }
  }

  @Test
  fun `ringing is on from the start, and a no is remembered`() {
    val off = everything.copy(mayRing = false)
    val known = Known.from(Known().with(mac, off).toText())
    assertFalse(known.choicesFor(mac, everything).mayRing)
    assertTrue("Another computer", known.choicesFor(other, off).mayRing)
    assertTrue("Written down before there was this choice", Known.from("$mac btals ").choicesFor(mac, off).mayRing)
  }

  @Test
  fun `a broken line allows nothing`() {
    for (text in listOf(null, "", "\n", mac, "$mac bta", "$mac bat org.bank", "$mac ta org.bank", "$mac  btals", " btals ", "$mac btals a b"))
      assertFalse("$text", Known.from(text).choicesFor(mac, everything).takesWithoutAsking)
  }
}
