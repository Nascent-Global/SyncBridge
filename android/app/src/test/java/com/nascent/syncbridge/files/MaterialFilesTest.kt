package com.nascent.syncbridge.files

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Files in the Material theme: how far the paper is out of the slot, and that no paper's lower end shows under the send button. */
class MaterialFilesTest {
  @Test
  fun `no paper is in the slot while the computer says nothing`() {
    assertEquals(0f, paperOut(isBusy = false, share = 0f), 0f)
    assertEquals(0f, paperOut(isBusy = false, share = .7f), 0f)
  }

  @Test
  fun `the paper comes further out with every share of the file`() {
    val asking = paperOut(isBusy = true, share = 0f)
    assertTrue(asking > 0f)
    var before = asking
    for (step in 1..10) {
      val now = paperOut(isBusy = true, share = step / 10f)
      assertTrue(now > before)
      before = now
    }
  }

  @Test
  fun `the paper never needs more room than the slot has`() {
    // The slot is 44 high, and the paper starts 8 below its top.
    for (share in listOf(-1f, 0f, .5f, 1f, 3f)) assertTrue(paperOut(isBusy = true, share) <= 44f - 8f)
  }

  /** Whether a point is behind the send button at its smallest. With large text it only grows, downward and to the sides. */
  private fun isBehindButton(point: Pair<Float, Float>): Boolean {
    val left = (DECK_WIDTH - BUTTON_WIDTH) / 2
    return point.first in left..left + BUTTON_WIDTH && point.second in BUTTON_FROM..BUTTON_FROM + BUTTON_HEIGHT
  }

  @Test
  fun `at rest the papers at the sides are tucked behind the button`() {
    for (paper in SIDE_PAPERS) {
      for (corner in paper.lowerCorners(0f)) assertTrue("$paper ends at $corner", isBehindButton(corner))
    }
  }

  @Test
  fun `however far a paper is lifted, none shows under the button or beside it`() {
    // A lower corner is behind the button, or it has come out above it, where the whole paper shows.
    for (paper in SIDE_PAPERS + FRONT_PAPER) {
      for (lift in 0..FARTHEST.value.toInt()) {
        for (corner in paper.lowerCorners(lift.toFloat())) {
          assertTrue("$paper lifted by $lift ends at $corner", isBehindButton(corner) || corner.second <= BUTTON_FROM)
        }
      }
    }
  }

  @Test
  fun `the front paper ends behind the button, or is whole above it`() {
    for (lift in 0..FARTHEST.value.toInt()) {
      val corners = FRONT_PAPER.lowerCorners(lift.toFloat())
      val isWholeAbove = corners.all { it.second <= BUTTON_FROM }
      assertTrue("lifted by $lift it ends at $corners", isWholeAbove || corners.all(::isBehindButton))
    }
    // At rest it's tucked in, and as far up as it goes it's free.
    assertTrue(FRONT_PAPER.lowerCorners(0f).all(::isBehindButton))
    assertTrue(FRONT_PAPER.lowerCorners(FARTHEST.value).all { it.second < BUTTON_FROM })
  }

  @Test
  fun `the papers fit between the edges of the narrowest phone`() {
    // Their room is 220 wide, in the middle of a screen that's 360 wide or more.
    for (paper in SIDE_PAPERS + FRONT_PAPER) {
      assertTrue(paper.left >= 0f && paper.left + paper.width <= DECK_WIDTH)
    }
  }
}
