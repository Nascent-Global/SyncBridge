package com.nascent.syncbridge.link

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When a question opens its sheet by itself, and when it's a notification. */
class HomeScreenTest {
  private fun opens(
    inFront: InFront = InFront.HomeScreen, mayOpen: Boolean = true, mayLook: Boolean = true, isScreenOn: Boolean = true, isLocked: Boolean = false,
  ) = opensByItself(inFront, mayOpen, mayLook, isScreenOn, isLocked)

  @Test
  fun `only over the home screen`() {
    assertTrue(opens(InFront.HomeScreen))
    assertFalse(opens(InFront.AnotherApp))
    assertFalse("When it can't tell", opens(InFront.Unknown))
  }

  @Test
  fun `it takes both permissions`() {
    assertFalse(opens(mayOpen = false))
    assertFalse(opens(mayLook = false))
    assertFalse(opens(mayOpen = false, mayLook = false))
  }

  @Test
  fun `not with the screen off, or locked`() {
    assertFalse(opens(isScreenOn = false))
    assertFalse(opens(isLocked = true))
    assertFalse(opens(isScreenOn = false, isLocked = true))
  }

  @Test
  fun `of everything together, one case opens it`() {
    val both = listOf(true, false)
    val all = InFront.entries.flatMap { front ->
      both.flatMap { open -> both.flatMap { look -> both.flatMap { on -> both.map { locked -> opensByItself(front, open, look, on, locked) } } } }
    }
    assertEquals(48, all.size)
    assertEquals(1, all.count { it })
  }

  /** What's in front after these, of a phone whose home screen is "home". Each is an app, its screen, and what happened. */
  private fun after(vararg moves: Triple<String, String, Moved>, home: String? = "home") =
    Following(home).apply { for ((app, screen, how) in moves) moved(app, screen, how) }.inFront

  private val homeCame = Triple("home", "Main", Moved.Resumed)
  private val homePaused = Triple("home", "Main", Moved.Paused)
  private val homeStopped = Triple("home", "Main", Moved.Stopped)

  @Test
  fun `the home screen, once it came and nothing happened to it since`() {
    assertEquals(InFront.HomeScreen, after(homeCame))
    assertEquals(InFront.HomeScreen, after(Triple("browser", "Tab", Moved.Paused), homeCame, Triple("browser", "Tab", Moved.Stopped)))
    // The screen went off and on again.
    assertEquals(InFront.HomeScreen, after(homeCame, homePaused, homeStopped, homeCame))
  }

  @Test
  fun `something in another profile never shows up, but the home screen was paused`() {
    assertEquals(InFront.AnotherApp, after(homeCame, homePaused))
    assertEquals(InFront.AnotherApp, after(homeCame, homePaused, homeStopped))
    assertEquals("Stopped is enough", InFront.AnotherApp, after(homeCame, homeStopped))
    assertEquals("Its pause is all there is", InFront.AnotherApp, after(homePaused))
  }

  @Test
  fun `another app, also while it's still starting`() {
    assertEquals(InFront.AnotherApp, after(homeCame, homePaused, Triple("browser", "Tab", Moved.Resumed)))
    assertEquals("Beside it", InFront.AnotherApp, after(homeCame, Triple("browser", "Tab", Moved.Resumed)))
  }

  @Test
  fun `the home screen's own other screens don't confuse it`() {
    val recents = listOf(Triple("home", "Recents", Moved.Resumed), Triple("home", "Recents", Moved.Paused), homeCame, Triple("home", "Recents", Moved.Stopped))
    assertEquals(InFront.HomeScreen, after(homeCame, homePaused, *recents.toTypedArray()))
  }

  @Test
  fun `not known when nothing says so`() {
    assertEquals(InFront.Unknown, after())
    assertEquals(InFront.Unknown, after(Triple("browser", "Tab", Moved.Stopped)))
    assertEquals("No home screen chosen", InFront.Unknown, after(homeCame, Triple("android", "Dialog", Moved.Resumed), home = null))
  }

  @Test
  fun `without a chosen home screen there is none`() {
    assertEquals("home", homeScreen("home", listOf("home", "other")))
    assertEquals(null, homeScreen("android", listOf("home", "other")))
    assertEquals(null, homeScreen("android", listOf("android")))
    assertEquals("Whoever asks which one", null, homeScreen("chooser", listOf("home", "other")))
    assertEquals(null, homeScreen(null, listOf("home")))
  }
}
