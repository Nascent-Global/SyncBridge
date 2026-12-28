package com.nascent.syncbridge.settings

import com.nascent.syncbridge.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What each line on the Permissions page says, how many are allowed, and which one Home's card names. */
class NeedsTest {
  /** A phone where everything is allowed, and everything is switched on. */
  private val all = Phone(
    android = 37, reachesNetwork = true, connectsByItself = true, isRestricted = false, notifies = true, staysAwake = true,
    hasAutostart = false, autostartOpened = null, wantsAlerts = true, readsAlerts = true, hasCamera = true, sees = true, asksOver = true,
    seesWhatIsInFront = true,
  )

  /** The same phone, before anyone allowed anything. */
  private val none = all.copy(
    reachesNetwork = false, connectsByItself = false, notifies = false, staysAwake = false, readsAlerts = false, sees = false, asksOver = false,
    seesWhatIsInFront = false,
  )

  private fun line(phone: Phone, need: Need) = permissions(phone).firstOrNull { it.need == need }
  private fun missingOn(phone: Phone) = missing(phone).map { it.need }

  @Test
  fun `what is allowed has no button`() {
    for (line in permissions(all)) assertEquals(Permission(line.need, Allowance.Allowed, null), line)
  }

  @Test
  fun `what isn't allowed yet says what its button does`() {
    val buttons = mapOf(
      Need.Network to R.string.go_on, Need.ByItself to R.string.allow, Need.Notices to R.string.go_on, Need.Battery to R.string.allow,
      Need.ReadAlerts to R.string.go_on, Need.Camera to R.string.go_on, Need.Over to R.string.open_settings,
      Need.Usage to R.string.open_settings,
    )
    assertEquals(buttons.map { (need, button) -> Permission(need, Allowance.NotYet, button) }, permissions(none))
  }

  @Test
  fun `refused twice, the button opens the settings, and the line stays`() {
    val refused = none.copy(refused = setOf(Need.Network, Need.Notices, Need.Camera))
    for (need in refused.refused) assertEquals(Permission(need, Allowance.NotYet, R.string.open_settings), line(refused, need))
    assertEquals(permissions(none).size, permissions(refused).size)
  }

  @Test
  fun `before Android 13 there's no question about notifications, only a page`() {
    assertEquals(R.string.open_settings, line(none.copy(android = 32), Need.Notices)?.button)
    assertEquals(R.string.go_on, line(none.copy(android = 33), Need.Notices)?.button)
  }

  @Test
  fun `a line is only there on a phone that has the thing`() {
    assertNull(line(none.copy(android = 36), Need.Network))
    assertNull(line(none.copy(hasCamera = false), Need.Camera))
    assertNull(line(none, Need.Autostart))
    assertNull(line(none, Need.Background))
    assertEquals(Permission(Need.Background, Allowance.NotYet, R.string.open_settings), line(all.copy(isRestricted = true), Need.Background))
  }

  @Test
  fun `what can't be checked never says allowed`() {
    for (at in listOf(null, 5L)) {
      val phone = all.copy(hasAutostart = true, autostartOpened = at)
      assertEquals(Permission(Need.Autostart, Allowance.Opened(at), R.string.open), line(phone, Need.Autostart))
      assertEquals("It's not in the count", count(permissions(all)), count(permissions(phone)))
    }
  }

  @Test
  fun `settings counts what is allowed`() {
    assertEquals(0 to 8, count(permissions(none)))
    assertEquals(3 to 8, count(permissions(none.copy(reachesNetwork = true, connectsByItself = true, sees = true))))
    assertEquals(8 to 8, count(permissions(all)))
  }

  @Test
  fun `after pairing comes what staying connected and alerts need`() {
    fun listed(phone: Phone) = afterPairing(phone).map { it.need }
    val new = none.copy(connectsByItself = true)
    assertEquals(listOf(Need.ByItself, Need.Notices, Need.Battery, Need.ReadAlerts), listed(new))
    assertEquals(Permission(Need.ReadAlerts, Allowance.NotYet, R.string.go_on), afterPairing(new).last())
    assertEquals("Only while it's open, as someone chose for it before", listOf(Need.ReadAlerts), listed(none))
    assertEquals("Alerts were switched off for it before", listOf(Need.ByItself, Need.Notices, Need.Battery), listed(new.copy(wantsAlerts = false)))
    assertEquals("Allowed for another computer before", Allowance.Allowed, afterPairing(all).last().answer)
  }

  @Test
  fun `the card names what matters most first`() {
    val worst = none.copy(connectsByItself = true, isRestricted = true)
    assertEquals(listOf(Need.Network, Need.Background, Need.Notices, Need.Battery, Need.ReadAlerts), missingOn(worst))
    assertEquals(listOf(Need.Notices, Need.Battery), missingOn(all.copy(notifies = false, staysAwake = false)))
  }

  @Test
  fun `the card is only about what's switched on`() {
    assertTrue(missingOn(all).isEmpty())
    // Nobody asked for the connection to stay, or for alerts.
    assertEquals(listOf(Need.Network), missingOn(none.copy(wantsAlerts = false)))
    // The camera is asked for when it's used, and what lets a question open by itself is only offered.
    assertTrue(missingOn(all.copy(sees = false, asksOver = false, seesWhatIsInFront = false)).isEmpty())
  }

  @Test
  fun `the card says what the page says`() {
    val phone = none.copy(connectsByItself = true)
    assertTrue(permissions(phone).containsAll(missing(phone)))
  }

  @Test
  fun `only the second no is for good`() {
    assertEquals(Asked.Allowed, asked(isAllowed = true, before = false, after = false, took = 100))
    assertEquals("The first no", Asked.No, asked(isAllowed = false, before = false, after = true, took = 2_000))
    assertEquals("The second", Asked.NoForGood, asked(isAllowed = false, before = true, after = false, took = 2_000))
    assertEquals("Put away without an answer, which isn't a no", Asked.PutAway, asked(isAllowed = false, before = false, after = false, took = 2_000))
    assertEquals("The same after a no", Asked.PutAway, asked(isAllowed = false, before = true, after = true, took = 2_000))
    assertEquals("However fast it was put away then", Asked.PutAway, asked(isAllowed = false, before = true, after = true, took = 50))
    assertEquals("Android didn't ask at all", Asked.Unseen, asked(isAllowed = false, before = false, after = false, took = 50))
  }
}
