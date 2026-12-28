package com.nascent.syncbridge.connect

import com.nascent.syncbridge.Scene
import com.nascent.syncbridge.ui.Form
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** How the computer stands on Material's connecting screens: which shape says what, and where it goes. */
class MaterialConnectTest {
  @Test
  fun `the shape turns only while the phone is looking`() {
    for (scene in Scene.entries) assertEquals("$scene", scene == Scene.Looking, scene.stand().turns)
  }

  @Test
  fun `looking is the turning scallop with an outline, and nothing found comes to rest as a square`() {
    assertEquals(Stand(Form.Cookie6, turns = true, Drawn.Outline, Room.Big), Scene.Looking.stand())
    for (scene in listOf(Scene.NothingHere, Scene.Failed, Scene.Left)) {
      assertEquals("$scene", Form.Square, scene.stand().form)
      assertEquals("$scene", Drawn.Outline, scene.stand().drawn)
    }
  }

  @Test
  fun `a computer that's found is filled in on its own colour, and only a connected one is lit`() {
    for (scene in listOf(Scene.Found, Scene.SameNumber, Scene.Connected)) {
      assertEquals("$scene", Form.Cookie9, scene.stand().form)
      assertTrue("$scene", scene.stand().isFound)
    }
    for (scene in Scene.entries) assertEquals("$scene", scene == Scene.Connected, scene.stand().drawn == Drawn.Lit)
  }

  @Test
  fun `nothing is filled in before a computer is found`() {
    for (scene in listOf(Scene.MayLook, Scene.CannotLook, Scene.Looking, Scene.Choose, Scene.NothingHere, Scene.Failed, Scene.Left)) {
      assertFalse("$scene", scene.stand().isFound)
    }
  }

  @Test
  fun `the big shape is 232 on a usual phone, the one above a list 132, and the one that shows the number 200`() {
    assertEquals(232f, Room.Big.place(height = 780f, top = 24f).size, 0f)
    assertEquals(132f, Room.Small.place(height = 780f, top = 24f).size, 0f)
    assertEquals(200f, Room.WithNumber.place(height = 780f, top = 24f).size, 0f)
  }

  @Test
  fun `while it shows the number the computer is found, at rest, and has a room of its own`() {
    assertEquals(Stand(Form.Cookie9, turns = false, Drawn.Dark, Room.WithNumber), Scene.SameNumber.stand())
  }

  @Test
  fun `the dots, the number, the words and the way out fit under the computer that shows the number`() {
    // From 640 high on it's 200. Lower, it's smaller, down to 112, and then the words scroll.
    for (height in 560..1100 step 20) {
      val place = Room.WithNumber.place(height.toFloat(), 24f)
      // What's under it starts 12 below the shape, and that's counted in what it takes.
      assertTrue("$height", place.under - 12f + UNDER_NUMBER + WAY_OUT_AND_BAR <= height)
      assertEquals("$height", height >= 640, place.size == 200f)
    }
    assertEquals(112f, Room.WithNumber.place(height = 480f, top = 24f).size, 0f)
  }

  @Test
  fun `the number is written in two halves that stay on one line`() {
    assertEquals("482\u00A0913", inTwo("482913"))
  }

  @Test
  fun `on every screen the shape is clear of the app's name, and the words start under it`() {
    for (room in Room.entries) {
      for (height in 480..1100 step 20) {
        for (top in listOf(0f, 24f, 48f)) {
          val place = room.place(height.toFloat(), top)
          val what = "$room on $height with $top"
          assertTrue(what, place.middle - place.size / 2 >= top + 48f)
          // The dots under the computer that shows the number are 12 below it, as drawn. Words are 16 or more.
          val gap = if (room == Room.WithNumber) 12f else 16f
          assertTrue(what, place.under >= place.middle + place.size / 2 + gap)
        }
      }
    }
  }

  @Test
  fun `a low screen gets a smaller shape, never a larger one`() {
    for (room in Room.entries) {
      var before = 0f
      for (height in 480..1100 step 20) {
        val size = room.place(height.toFloat(), 24f).size
        assertTrue("$room on $height", size >= before)
        before = size
      }
    }
  }

  @Test
  fun `a name, a sentence and a button fit between the big shape and the scan button`() {
    // From 640 high on. The scan button and what's around it take 184 at the bottom.
    for (height in 640..1100 step 20) {
      val place = Room.Big.place(height.toFloat(), 24f)
      assertTrue("$height", place.under + 150f <= height - 184f)
    }
  }
}
