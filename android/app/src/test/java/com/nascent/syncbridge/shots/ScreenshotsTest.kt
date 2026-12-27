package com.nascent.syncbridge.shots

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Which file is a screenshot, when one is offered, and how the chosen folder stands. */
class ScreenshotsTest {
  private val now = 1_000_000L
  private val offers = Offers()
  private fun shot(id: String, age: Long = 1_000, size: Long = 500) = Shot(id, "$id.png", "image/png", size, now - age)

  @Test
  fun `a picture in the screenshots' own folder is one, whatever it's called`() {
    for (folder in listOf("Screenshots", "screenshots", "Screenshot")) assertTrue(folder, isScreenshot(folder, "IMG_2041.png", "image/png"))
  }

  @Test
  fun `anywhere else its name has to say so`() {
    for (name in listOf("Screenshot_20261227-140212.png", "screenshot 3.jpg", "Screenshot.webp")) assertTrue(name, isScreenshot("Pictures", name, "image/png"))
    for (name in listOf("IMG_2041.jpg", "My Screenshot.png", "Screen.png")) assertFalse(name, isScreenshot("Pictures", name, "image/jpeg"))
    assertFalse("A folder that only sounds like it", isScreenshot("Screenshots of work", "a.png", "image/png"))
  }

  @Test
  fun `only pictures, and only finished ones`() {
    for (type in listOf("video/mp4", "application/pdf", "vnd.android.document/directory", null)) assertFalse("$type", isScreenshot("Screenshots", "Screenshot_1", type))
    assertFalse(isScreenshot("Screenshots", ".pending-1766-Screenshot_1.png", "image/png"))
  }

  @Test
  fun `one is offered once`() {
    assertEquals("a", offers.next(listOf(shot("a")), now)?.id)
    assertNull(offers.next(listOf(shot("a")), now))
    // Written once more a moment later, as when its name is changed or it's compressed.
    assertNull(offers.next(listOf(shot("a", age = 0)), now))
  }

  @Test
  fun `only what was just taken`() {
    assertNull("What's there from before", offers.next(listOf(shot("old", age = 10_001)), now))
    assertNull("Far in the future", offers.next(listOf(shot("wrong", age = -60_000)), now))
    assertEquals("A clock that's a little off", "a", offers.next(listOf(shot("a", age = -1_000)), now)?.id)
    assertNull("Nothing in it yet", offers.next(listOf(shot("b", size = 0)), now))
  }

  @Test
  fun `of several the newest, and not the others after it`() {
    val several = listOf(shot("a", age = 3_000), shot("c", age = 100), shot("b", age = 2_000))
    assertEquals("c", offers.next(several, now)?.id)
    assertNull(offers.next(several, now))
    assertEquals("The next one is new again", "d", offers.next(several + shot("d", age = 0), now)?.id)
  }

  @Test
  fun `what was offered long ago is forgotten, but it's old by then`() {
    for (i in 1..200) assertEquals("$i", offers.next(listOf(shot("$i")), now)?.id)
    assertNull(offers.next(listOf(shot("200")), now))
  }

  @Test
  fun `the folder is looked at every few seconds at most`() {
    val gap = Gap()
    assertEquals("The first time", 0, gap.left(50_000))
    gap.listed(50_000)
    assertEquals(BETWEEN, gap.left(50_000))
    assertEquals(BETWEEN - 1_500, gap.left(51_500))
    assertEquals(0, gap.left(50_000 + BETWEEN))
    assertEquals(0, gap.left(900_000))
    assertTrue("One taken right after a look is still new at the next", BETWEEN < JUST_NOW / 2)
  }

  @Test
  fun `the line has three states`() {
    assertEquals(Chosen.None, chosen(isAnyChosen = false, name = null))
    assertEquals(Chosen.Gone, chosen(isAnyChosen = true, name = null))
    assertEquals(Chosen.There("Screenshots", isOwn = true), chosen(isAnyChosen = true, name = "Screenshots"))
    assertEquals("Then it says what counts", Chosen.There("Pictures", isOwn = false), chosen(isAnyChosen = true, name = "Pictures"))
  }
}
