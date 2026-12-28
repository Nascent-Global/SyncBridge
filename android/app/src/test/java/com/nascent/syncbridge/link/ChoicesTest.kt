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
  fun `the first computer starts with what was left on, on All set`() {
    val known = Known()
    assertEquals("Nothing was switched off", nothing.forAnother(), known.choicesFor(other, nothing, Start()))
    val start = Start(byItself = false, takesWithoutAsking = false, syncsClipboard = false, showsAlerts = false, mayRing = false)
    val its = known.choicesFor(other, everything, start)
    assertEquals("Only while SyncBridge is open", false, its.byItself)
    assertFalse(its.takesWithoutAsking)
    assertFalse(its.syncsClipboard)
    assertFalse(its.showsAlerts)
    assertFalse(its.mayRing)
    // One switch is one choice.
    for (one in listOf(Start(byItself = false), Start(takesWithoutAsking = false), Start(syncsClipboard = false), Start(showsAlerts = false), Start(mayRing = false))) {
      val got = known.choicesFor(other, everything, one)
      assertEquals("$one", listOf(one.byItself, one.takesWithoutAsking, one.syncsClipboard, one.showsAlerts, one.mayRing), listOf(got.byItself, got.takesWithoutAsking, got.syncsClipboard, got.showsAlerts, got.mayRing))
    }
    // It can't switch on what was forbidden before.
    assertFalse(known.choicesFor(other, everything.copy(syncsClipboard = false), Start()).syncsClipboard)
  }

  @Test
  fun `what was switched off on All set is off for a remembered computer too, and nothing of its own comes on`() {
    val known = Known().with(mac, everything)
    assertEquals("Nothing was switched off there, so it has what it had", everything, known.choicesFor(mac, nothing, Start()))
    // One switch off there is that one thing off for it, and the rest as it was.
    assertEquals(everything.copy(takesWithoutAsking = false), known.choicesFor(mac, nothing, Start(takesWithoutAsking = false)))
    assertEquals(everything.copy(byItself = false), known.choicesFor(mac, nothing, Start(byItself = false)))
    assertEquals(everything.copy(syncsClipboard = false), known.choicesFor(mac, nothing, Start(syncsClipboard = false)))
    assertEquals(everything.copy(showsAlerts = false), known.choicesFor(mac, nothing, Start(showsAlerts = false)))
    assertEquals(everything.copy(mayRing = false), known.choicesFor(mac, nothing, Start(mayRing = false)))
    // What was off for this computer stays off, whatever was left on there.
    assertEquals(nothing, Known().with(mac, nothing).choicesFor(mac, everything, Start()))
    // Both together: on only where both say on. Its quiet apps and "Only while locked" are its own.
    val its = everything.copy(takesWithoutAsking = false, onlyLocked = true)
    assertEquals(its.copy(showsAlerts = false), Known().with(mac, its).choicesFor(mac, nothing, Start(showsAlerts = false)))
    // With nothing switched off there, every remembered choice is exactly what it was.
    for (byItself in listOf(true, false, null)) assertEquals(everything.copy(byItself = byItself), everything.copy(byItself = byItself).without(Start()))
    assertEquals(false, everything.copy(byItself = null).without(Start(byItself = false)).byItself)
  }

  @Test
  fun `the app can start into a pairing that it didn't live to see`() {
    assertTrue("The engine has a computer, the choices have no owner", isUnseenPairing(hasComputer = true, hasOwner = false, wasTurnedOn = true, isLeaving = false))
    assertFalse("A phone from before choices had an owner: they're this computer's", isUnseenPairing(hasComputer = true, hasOwner = false, wasTurnedOn = false, isLeaving = false))
    assertFalse("The usual start", isUnseenPairing(hasComputer = true, hasOwner = true, wasTurnedOn = true, isLeaving = false))
    assertFalse("No computer", isUnseenPairing(hasComputer = false, hasOwner = false, wasTurnedOn = true, isLeaving = false))
    // Someone disconnected it, and the app died before the engine heard: that's a leaving to finish.
    assertFalse("A disconnect that wasn't finished", isUnseenPairing(hasComputer = true, hasOwner = false, wasTurnedOn = true, isLeaving = true))
    for (hasComputer in listOf(true, false)) for (hasOwner in listOf(true, false)) for (wasTurnedOn in listOf(true, false))
      assertFalse(isUnseenPairing(hasComputer, hasOwner, wasTurnedOn, isLeaving = true))
    // Then the computer gets what pairing would have given it: nobody's choices, and what "All set" left on.
    val nobodys = everything.forNobody()
    val start = Start(takesWithoutAsking = false)
    assertEquals(nobodys.forAnother(start), Known().choicesFor(other, nobodys, start))
    assertFalse(Known().choicesFor(other, nobodys, start).takesWithoutAsking)
    assertEquals(true, Known().choicesFor(other, nobodys, start).byItself)
  }

  @Test
  fun `what was chosen on All set is nothing while there's no computer`() {
    val its = Known().choicesFor(null, everything, Start())
    assertEquals(everything.forNobody(), its)
    assertFalse(its.takesWithoutAsking)
    assertFalse(its.showsAlerts)
    assertNull(its.byItself)
  }

  @Test
  fun `the start survives being written down, and nothing kept is everything on`() {
    for (bits in 0..31) {
      val start = Start(bits and 1 > 0, bits and 2 > 0, bits and 4 > 0, bits and 8 > 0, bits and 16 > 0)
      assertEquals(start, Start.from(start.toText()))
    }
    assertEquals(Start(), Start.from(null))
    assertEquals("All five on", "btsar", Start().toText())
    assertEquals("Every switch off is kept as that, and isn't taken for nothing kept", Start(false, false, false, false, false), Start.from(""))
    for (broken in listOf("x", "tb", "btsarr", "b t")) assertEquals(broken, Start(), Start.from(broken))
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
