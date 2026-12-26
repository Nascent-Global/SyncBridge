package com.nascent.syncbridge

import com.nascent.syncbridge.connect.UnderNumber
import com.nascent.syncbridge.connect.underNumber
import com.nascent.syncbridge.link.Bridge
import com.nascent.syncbridge.link.Comparing
import com.nascent.syncbridge.link.Computer
import com.nascent.syncbridge.link.NoBridge
import com.nascent.syncbridge.link.Problem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What the screen shows while the number is compared, from the question to the end. */
class PairingTest {
  private val number = Comparing("482913", "Mac")

  private fun shows(number: Comparing?, problem: Problem? = null, computer: Computer? = null) = scene(
    object : Bridge by NoBridge {
      override val number = number
      override val problem = problem
      override val computer = computer
    },
    Access.Allowed, hasCandidate = true, waitedLong = false,
  )

  @Test
  fun `before an answer it asks`() {
    assertEquals(Scene.SameNumber, shows(number))
    assertEquals(UnderNumber(R.string.same_number, R.string.same_number_detail, canSayYes = true), underNumber(number))
  }

  @Test
  fun `a yes shows at once, and the number stays`() {
    val after = number.answered("482913", matches = true)!!
    assertEquals(number.number, after.number)
    assertEquals(Scene.SameNumber, shows(after))
    assertEquals(UnderNumber(R.string.waiting_for, R.string.waiting_for_detail, canSayYes = false), underNumber(after))
  }

  @Test
  fun `a no takes it away, also after a yes`() {
    assertNull(number.answered("482913", matches = false))
    assertNull(number.copy(saidYes = true).answered("482913", matches = false))
    assertEquals(Scene.Found, shows(null))
  }

  @Test
  fun `an answer about an older number changes nothing`() {
    for (matches in listOf(true, false)) assertEquals(number, number.answered("111111", matches))
  }

  @Test
  fun `then the computer's answer shows`() {
    assertEquals("It said no, or nothing came", Scene.Failed, shows(null, problem = Problem.Declined))
    assertEquals("It said yes", Scene.ByItself, shows(null, computer = Computer("1", "Mac", true)))
  }
}
