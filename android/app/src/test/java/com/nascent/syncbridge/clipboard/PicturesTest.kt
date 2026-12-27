package com.nascent.syncbridge.clipboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** What a picture says about itself before it's opened, and what can be done with it. */
class PicturesTest {
  private fun bytes(vararg these: Int) = ByteArray(these.size) { these[it].toByte() }

  @Test
  fun `the first bytes say what it is`() {
    assertEquals(Kind.Png, kindOf(bytes(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0)))
    assertEquals(Kind.Jpeg, kindOf(bytes(0xFF, 0xD8, 0xFF, 0xE1)))
    for (other in listOf(ByteArray(0), bytes(0x89, 0x50), "GIF89a".toByteArray(), "RIFF....WEBP".toByteArray())) assertEquals(Kind.Other, kindOf(other))
  }

  @Test
  fun `a small file that says it's huge isn't opened`() {
    assertTrue("A screenshot", mayOpen(1440, 3200))
    assertTrue("The largest screen", mayOpen(6016, 3384))
    assertTrue("A long one", mayOpen(1080, 20_000))
    assertFalse("Unpacked whole, that's 800 MB", mayOpen(10_000, 10_000))
    assertFalse(mayOpen(20_000, 20_000))
    assertFalse(mayOpen(Int.MAX_VALUE, Int.MAX_VALUE))
    assertFalse("A thread", mayOpen(1, 40_000))
    assertFalse(mayOpen(0, 100))
    assertFalse(mayOpen(-1, 100))
  }

  @Test
  fun `a preview is only as large as it has to be`() {
    assertEquals(1, shrinkBy(150, 100, 200))
    assertEquals(4, shrinkBy(1080, 2400, 200))
    assertEquals(32, shrinkBy(9_000, 11_000, 200))
  }

  @Test
  fun `what its card says`() {
    fun card(isGoing: Boolean = false, isTooBig: Boolean = false, isHere: Boolean = true, takes: Boolean = true) = pictureCard(isGoing, isTooBig, isHere, takes)
    assertEquals(PictureCard.Waiting, card())
    assertEquals(PictureCard.Going, card(isGoing = true))
    assertEquals(PictureCard.TooBig, card(isTooBig = true))
    assertEquals("Both", PictureCard.TooBig, card(isTooBig = true, takes = false))
    assertEquals(PictureCard.NotTaken, card(takes = false))
    assertEquals("Away, or not said yet", PictureCard.Waiting, card(isHere = false, takes = false))
  }
}
