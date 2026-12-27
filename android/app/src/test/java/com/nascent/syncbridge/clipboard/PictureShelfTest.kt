package com.nascent.syncbridge.clipboard

import com.nascent.syncbridge.link.Picture
import java.io.File
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A picture from the computer on this phone, and one on its way there. */
class PictureShelfTest {
  @get:Rule
  val place = TemporaryFolder()

  private fun bytes(vararg these: Int) = ByteArray(these.size) { these[it].toByte() }
  private val png = bytes(0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)

  @Test
  fun `only what is what it says, and fits, is taken`() {
    assertTrue(mayTake(png, isPng = true, most = 100))
    assertFalse("Another kind than it was called", mayTake(png, isPng = false, most = 100))
    assertFalse("Too many bytes", mayTake(png, isPng = true, most = 7))
    assertFalse(mayTake("<html>".toByteArray(), isPng = true, most = 100))
    assertFalse(mayTake(ByteArray(0), isPng = true, most = 100))
  }

  @Test
  fun `there's only ever one, under a name made here`() {
    val folder = File(place.root, "clipboard-picture")
    val beside = place.newFile("something else")
    val shelf = PictureShelf(folder)
    val first = shelf.put(bytes(1), isPng = true, number = 7)
    assertEquals("picture-7.png", first.name)
    val second = shelf.put(bytes(2, 3), isPng = false, number = 8)
    assertEquals("picture-8.jpg", second.name)
    assertEquals(listOf(second), folder.listFiles()?.toList())
    assertArrayEquals(bytes(2, 3), second.readBytes())
    shelf.clear()
    assertEquals(0, folder.listFiles()?.size)
    assertTrue("Nothing outside of its folder is touched", beside.exists())
  }

  @Test
  fun `clearing before there was one is fine`() = PictureShelf(File(place.root, "none")).clear()

  private val trip = PictureTrip()
  private val one = Picture(bytes(1), true, null)
  private val other = Picture(bytes(2), true, null)

  @Test
  fun `a picture on its way ends one way or the other`() {
    trip.begins(one)
    assertSame(one, trip.going)
    trip.arrived(one)
    assertNull(trip.going)
    assertNull(trip.failed)

    trip.begins(one)
    assertTrue(trip.ended(one))
    assertNull(trip.going)
    assertSame(one, trip.failed)
    assertFalse("Only once", trip.ended(one))
  }

  @Test
  fun `one that was given up and got there all the same did get there`() {
    trip.begins(one)
    trip.ended(one)
    trip.arrived(one)
    assertNull(trip.failed)
  }

  @Test
  fun `an old one says nothing about the one that's going now`() {
    trip.begins(one)
    trip.begins(other)
    assertFalse(trip.ended(one))
    trip.arrived(one)
    assertSame(other, trip.going)
    trip.forget()
    assertNull(trip.going)
  }
}
