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

  /** Someone switched everything off for one computer. */
  private val nothing = everything.copy(byItself = false, takesWithoutAsking = false, showsAlerts = false, mayRing = false)

  @Test
  fun `another one starts with everything on, whatever the last one had`() {
    val known = Known().with(mac, nothing)
    // One letter off, cut short, longer, in capitals, or none at all.
    for (fingerprint in listOf(other, "b" + mac.drop(1), mac.dropLast(1), mac + "a", mac.uppercase(), "")) {
      val its = known.choicesFor(fingerprint, nothing)
      assertEquals("Stays connected", true, its.byItself)
      assertTrue("Takes files without asking", its.takesWithoutAsking)
      assertTrue(its.showsAlerts)
      assertTrue(its.mayRing)
      assertTrue("Only while the phone is locked", its.onlyLocked)
    }
    assertEquals("And the one it was switched off for still has it off", nothing, known.choicesFor(mac, everything))
  }

  @Test
  fun `without a computer nothing is on`() {
    val its = Known().with(mac, everything).choicesFor(null, everything)
    assertFalse(its.showsAlerts)
    assertFalse(its.takesWithoutAsking)
    assertNull("Nothing to stay connected to", its.byItself)
    // And the next new one starts like any other.
    val next = Known().choicesFor(other, its)
    assertTrue(next.showsAlerts)
    assertTrue(next.takesWithoutAsking)
    assertEquals(true, next.byItself)
  }

  @Test
  fun `once, what was chosen before is switched on, and only while it's open stays`() {
    val old = Choices(byItself = null, takesWithoutAsking = false, showsAlerts = false, onlyLocked = true, quiet = setOf("org.bank"), syncsClipboard = false, mayRing = false)
    assertEquals("Never answered is a yes now", old.copy(byItself = true, takesWithoutAsking = true), old.turnedOn())
    val onlyOpen = old.copy(byItself = false)
    assertEquals("Only while SyncBridge is open was an answer", onlyOpen.copy(takesWithoutAsking = true), onlyOpen.turnedOn())
    assertEquals("What was on already stays as it is", everything, everything.turnedOn())
  }

  @Test
  fun `that goes for every computer that's remembered, and for nothing else about it`() {
    val old = nothing.copy(byItself = null)
    val known = Known.from(Known().with(mac, nothing).with(other, old).toText()).turnedOn()
    assertEquals(listOf(other, mac), known.all.map { it.first })
    assertEquals(nothing.copy(takesWithoutAsking = true), known.choicesFor(mac, everything))
    assertEquals(old.copy(byItself = true, takesWithoutAsking = true), known.choicesFor(other, everything))
    assertEquals("It's written down as it is", known.all, Known.from(known.toText()).all)
  }

  @Test
  fun `switched off after that, it stays off when it's read again`() {
    val off = everything.turnedOn().copy(byItself = false, takesWithoutAsking = false)
    assertEquals(off, Known.from(Known().with(mac, off).toText()).choicesFor(mac, everything))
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
    for (i in 0..MOST_KNOWN) known = known.with("computer$i", nothing)
    assertEquals(MOST_KNOWN, known.all.size)
    assertTrue("The oldest is gone, and starts like one that was never here", known.choicesFor("computer0", nothing).takesWithoutAsking)
    assertFalse(known.choicesFor("computer1", everything).takesWithoutAsking)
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
  fun `a broken line is no line, and its computer starts like one that was never here`() {
    val broken = listOf(
      null, "", "\n", mac, "$mac bta", "$mac bat org.bank", "$mac ta org.bank", "$mac  btals", " btals ", "$mac btals a b",
      // The same with what would switch something off, if it were read.
      "$mac o", "$mac lo org.bank", "$mac  o", " o ", "$mac o a b",
    )
    for (text in broken) {
      assertTrue("$text", Known.from(text).all.isEmpty())
      assertEquals("$text", nothing.forAnother(), Known.from(text).choicesFor(mac, nothing))
    }
  }
}
