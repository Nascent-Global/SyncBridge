package com.nascent.syncbridge

import com.nascent.syncbridge.connect.underFinger
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Comparing
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.NoBridge
import com.nascent.syncbridge.link.Problem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What the screen shows from the tap on a computer until that computer's person has answered. */
class PairingTest {
  private val number = Comparing("482913", "Mac")

  private fun shows(number: Comparing?, problem: Problem? = null, computer: Computer? = null, hasCandidate: Boolean = true) = scene(
    object : Bridge by NoBridge {
      override val number = number
      override val problem = problem
      override val computer = computer
    },
    Access.Allowed, hasCandidate, waitedLong = false,
  )

  private val mac = Computer("a1", "Mac", true)
  private val desk = Computer("b2", "Desk", false)
  private val other = Computer("c3", "Other", false)

  @Test
  fun `a row added below leaves the moments of the rows above alone`() {
    val before = underFinger(listOf(mac, desk))
    assertEquals(before, underFinger(listOf(mac, desk, other)).take(2))
    assertEquals("Nor does a new name for the same computer", before, underFinger(listOf(mac.copy(name = "Renamed"), desk)))
  }

  @Test
  fun `a row that moves, or that another computer takes, starts its moment anew`() {
    val before = underFinger(listOf(mac, desk, other))
    // The first one left, so the two below it are under another finger now.
    val after = underFinger(listOf(desk, other))
    assertTrue(after.none { it in before })
    // Two change places.
    assertTrue(underFinger(listOf(desk, mac, other)).take(2).none { it in before })
    assertEquals("The one that stayed where it was keeps its moment", before[2], underFinger(listOf(desk, mac, other))[2])
    // Another computer where one was.
    assertNotEquals(before[1], underFinger(listOf(mac, other))[1])
  }

  @Test
  fun `a link from outside waits until the first start is over`() {
    assertTrue("Not decided yet what shows", linkWaits(null))
    assertTrue(linkWaits(Part.Starting))
    assertTrue(linkWaits(Part.First))
    // Where connecting begins, and everywhere after it, it's asked about as before.
    for (part in listOf(Part.Connecting, Part.Home, Part.Updated, Part.CannotStart)) assertFalse("$part", linkWaits(part))
  }

  @Test
  fun `a link that waited longer than a code works is dropped without a word`() {
    val arrived = 1_000_000L
    assertEquals("link", stillAsked("link", arrived, arrived))
    assertEquals("A long first start", "link", stillAsked("link", arrived, arrived + 4 * 60_000))
    assertEquals("To the last moment", "link", stillAsked("link", arrived, arrived + CODE_LASTS))
    assertNull(stillAsked("link", arrived, arrived + CODE_LASTS + 1))
    assertNull("Hours later", stillAsked("link", arrived, arrived + 3 * 60 * 60_000))
    assertNull("A time from before the phone restarted", stillAsked("link", arrived, 5_000))
    assertNull("There was none", stillAsked(null, arrived, arrived))
    assertEquals("As long as the engine's own", 5 * 60_000L, CODE_LASTS)
  }

  @Test
  fun `the number shows as soon as it's there, with nothing to answer first`() {
    // The tap on the computer was the yes. So a number is all it takes, whatever is nearby by now.
    for (hasCandidate in listOf(true, false)) assertEquals(Scene.SameNumber, shows(number, hasCandidate = hasCandidate))
  }

  @Test
  fun `a no takes it off the screen`() {
    assertNull(number.refused("482913"))
    assertEquals(Scene.Found, shows(number.refused("482913")))
  }

  @Test
  fun `a no about an older number changes nothing`() {
    assertEquals(number, number.refused("111111"))
    assertEquals(Scene.SameNumber, shows(number.refused("111111")))
  }

  @Test
  fun `then the computer's answer shows`() {
    assertEquals("It said no, or nothing came", Scene.Failed, shows(null, problem = Problem.Declined))
    assertEquals("It said yes", Scene.Connected, shows(null, computer = Computer("1", "Mac", true)))
  }

  @Test
  fun `a number that's still there doesn't hide that it worked`() {
    assertEquals(Scene.Connected, shows(number, computer = Computer("1", "Mac", true)))
  }
}
