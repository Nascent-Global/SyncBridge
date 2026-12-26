package com.nascent.syncbridge.remote

import com.nascent.syncbridge.link.Press
import com.nascent.syncbridge.link.Reach
import com.nascent.syncbridge.link.Remote
import com.nascent.syncbridge.link.Wire
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** What fingers become on the computer, and that nothing stays held there. */
class PadTest {
  /** Writes down what arrives, and what's held at the end of it. */
  private class Computer : Wire {
    var x = 0f
    var y = 0f
    var scrolled = 0f to 0f
    val presses = mutableListOf<String>()
    val held = mutableSetOf<Press>()
    var stillDown = 0

    override fun movePointer(dx: Float, dy: Float) {
      x += dx
      y += dy
    }

    override fun scroll(dx: Float, dy: Float) {
      scrolled = scrolled.first + dx to scrolled.second + dy
    }

    override fun press(what: Press, isDown: Boolean) {
      presses += "$what ${if (isDown) "down" else "up"}"
      if (isDown) held += what else held -= what
    }

    override fun stillDown() {
      stillDown++
    }
  }

  private val computer = Computer()
  private val hand = Hand(computer)
  private val pad = Pad(hand)
  private var time = 0L

  private fun touch(vararg fingers: Triple<Long, Float, Float>, after: Long = 8) {
    time += after
    pad.touch(fingers.map { (id, x, y) -> Finger(id, x, y) }, time)
  }

  private fun one(x: Float, y: Float = 100f, id: Long = 1) = Triple(id, x, y)

  private val click = listOf("Click down", "Click up")
  private val rightClick = listOf("RightClick down", "RightClick up")

  @Test
  fun `a tap is a click, also when the finger isn't quite still`() {
    touch(one(100f))
    touch(one(104f))
    touch(after = 80)
    assertEquals(click, computer.presses)
    assertEquals(0f, computer.x)
  }

  @Test
  fun `two taps are two clicks`() {
    repeat(2) {
      touch(one(100f))
      touch(after = 60)
    }
    assertEquals(click + click, computer.presses)
  }

  @Test
  fun `resting a finger isn't a click`() {
    touch(one(100f))
    touch(after = 400)
    assertEquals(emptyList<String>(), computer.presses)
  }

  @Test
  fun `one finger moves the pointer and doesn't click`() {
    for (x in 100..200 step 4) touch(one(x.toFloat()))
    touch()
    assertTrue(computer.x > 0)
    assertEquals(0f, computer.y)
    assertEquals(emptyList<String>(), computer.presses)
  }

  @Test
  fun `a slow finger is precise and a quick one crosses the screen`() {
    // 1 dp every 50 ms, which is 20 dp a second.
    for (x in 0..60) touch(one(x.toFloat()), after = 50)
    touch()
    assertTrue("${computer.x}", computer.x in 30f..60f)
    computer.x = 0f
    // 250 dp in about 100 ms.
    for (x in 0..250 step 20) touch(one(x.toFloat()))
    touch()
    assertTrue("${computer.x}", computer.x > 800f)
  }

  @Test
  fun `the pointer never speeds up in a step`() {
    val gains = (0..3_000 step 10).map { gain(it.toFloat()) }
    gains.zipWithNext().forEach { (one, next) -> assertTrue(next >= one && next - one < .05f) }
    assertTrue(gains.first() < 1f)
    assertTrue(gains.last() * 250 >= 1_500f)
  }

  @Test
  fun `two fingers scroll, and the pointer stays`() {
    touch(one(100f), one(160f, id = 2))
    for (y in 100..200 step 5) touch(one(100f, y.toFloat()), one(160f, y.toFloat(), id = 2))
    touch(one(100f, 200f))
    touch()
    assertTrue(computer.scrolled.second > 80f)
    assertEquals(0f, computer.scrolled.first)
    assertEquals(0f to 0f, computer.x to computer.y)
    assertEquals(emptyList<String>(), computer.presses)
  }

  @Test
  fun `a tap with two fingers is a right click, even if they don't come and go together`() {
    touch(one(100f))
    touch(one(100f), one(160f, id = 2), after = 30)
    touch(one(160f, id = 2), after = 60)
    touch(after = 20)
    assertEquals(rightClick, computer.presses)
  }

  @Test
  fun `a second finger that comes and goes makes nothing jump`() {
    for (x in 100..140 step 4) touch(one(x.toFloat()))
    val before = computer.x
    touch(one(140f), one(300f, 400f, id = 2))
    touch(one(300f, 400f, id = 2))
    touch(one(310f, 420f, id = 2))
    touch()
    assertEquals(before, computer.x)
    assertEquals(0f to 0f, computer.scrolled)
    assertEquals(emptyList<String>(), computer.presses)
  }

  @Test
  fun `three fingers do nothing`() {
    touch(one(100f), one(150f, id = 2), one(200f, id = 3))
    touch(one(100f, 160f), one(150f, 160f, id = 2), one(200f, 160f, id = 3))
    touch()
    assertEquals(emptyList<String>(), computer.presses)
    assertEquals(0f to 0f, computer.scrolled)
  }

  @Test
  fun `holding Click while moving drags, and a tap on the pad doesn't let go of it`() {
    hand.press(Press.Click)
    for (x in 100..200 step 4) touch(one(x.toFloat()))
    touch()
    touch(one(100f))
    touch(after = 50)
    assertEquals(setOf(Press.Click), computer.held)
    hand.release(Press.Click)
    assertEquals(click, computer.presses)
    assertTrue(computer.x > 0)
  }

  @Test
  fun `a finger that's lost in the middle of a drag isn't a click, and the button is let go`() {
    hand.press(Press.Click)
    touch(one(100f))
    touch(one(130f))
    pad.lost()
    hand.release(Press.Click)
    // The next finger starts anew, wherever it is.
    val before = computer.x
    touch(one(300f))
    assertEquals(before, computer.x)
    assertEquals(click, computer.presses)
    assertEquals(emptySet<Press>(), computer.held)
  }

  @Test
  fun `a tap that the phone took away isn't a click`() {
    touch(one(100f))
    pad.lost()
    touch(after = 20)
    assertEquals(emptyList<String>(), computer.presses)
  }

  @Test
  fun `leaving the screen lets go of everything, once`() {
    hand.press(Press.Click)
    hand.press(Press.RightClick)
    hand.press(Press.RightClick)
    pad.lost()
    hand.letGo()
    hand.letGo()
    // The finger comes up after the screen has gone.
    hand.release(Press.Click)
    assertEquals(listOf("Click down", "RightClick down", "Click up", "RightClick up"), computer.presses)
    assertEquals(emptySet<Press>(), computer.held)
  }

  @Test
  fun `a slide is turned by one press and one release`() {
    hand.tap(Press.Next)
    hand.tap(Press.Back)
    assertEquals(listOf("Next down", "Next up", "Back down", "Back up"), computer.presses)
  }

  /** Lets half seconds pass, one for each step, which is what happens during it. Returns how often it was said. */
  private fun saidDuring(vararg steps: () -> Unit): List<Int> {
    val said = mutableListOf<Int>()
    val waits = mutableListOf<Long>()
    val left = steps.toMutableList()
    runCatching {
      runBlocking {
        hand.keepHolding { wait ->
          waits += wait
          if (said.size < steps.size - left.size) said += computer.stillDown
          if (left.isEmpty()) error("The screen is gone")
          left.removeAt(0)()
        }
      }
    }
    assertTrue(waits.all { it == 500L })
    return said
  }

  @Test
  fun `while something is held it's said every half second, and not after`() {
    val said = saidDuring({}, { hand.press(Press.Click) }, {}, { hand.release(Press.Click) }, {})
    assertEquals(listOf(0, 1, 2, 2, 2), said)
  }

  @Test
  fun `a drag and a held key count, and what's let go on leaving doesn't`() {
    val drag = { for (x in 100..200 step 4) touch(one(x.toFloat())) }
    val said = saidDuring({ hand.press(Press.Click) }, drag, { hand.press(Press.Next) }, { hand.release(Press.Click) }, { hand.letGo() }, {})
    assertEquals(listOf(1, 2, 3, 4, 4, 4), said)
  }

  @Test
  fun `moving and tapping hold nothing`() {
    val said = saidDuring({ hand.tap(Press.Next) }, { touch(one(100f)) }, { touch(one(180f)) }, { touch() })
    assertEquals(listOf(0, 0, 0, 0), said)
  }

  @Test
  fun `each answer to the question has its words`() {
    assertEquals(Shown.Asked, shown(Shown.NotAllowed, Remote.Asked, Reach.Here, isLong = true))
    assertEquals(Shown.SaidNo, shown(Shown.Asked, Remote.SaidNo, Reach.Here, isLong = false))
    assertEquals(Shown.Unanswered, shown(Shown.Asked, Remote.Unanswered, Reach.Here, isLong = false))
    assertEquals(Shown.Away, shown(Shown.Asked, Remote.Asked, Reach.Away, isLong = false))
  }

  @Test
  fun `the controls only show once they work`() {
    // Opening the tab, and what the computer says to it.
    assertEquals(Shown.Nothing, shown(Shown.Nothing, Remote.Off, Reach.Here, isLong = false))
    assertEquals(Shown.Nothing, shown(Shown.Nothing, Remote.Asking, Reach.Here, isLong = false))
    assertEquals(Shown.Controls, shown(Shown.Nothing, Remote.On, Reach.Here, isLong = false))
    assertEquals(Shown.NotAllowed, shown(Shown.Nothing, Remote.NotAllowed, Reach.Here, isLong = false))
    // Coming back to the app: it may have been stopped meanwhile.
    assertEquals(Shown.Nothing, shown(Shown.Controls, Remote.Off, Reach.Here, isLong = true))
    assertEquals(Shown.Nothing, shown(Shown.Controls, Remote.Asking, Reach.Here, isLong = false))
  }

  @Test
  fun `a short wait changes no words, and a long one is said`() {
    assertEquals(Shown.Asked, shown(Shown.Asked, Remote.Asking, Reach.Here, isLong = false))
    assertEquals(Shown.Waiting, shown(Shown.Nothing, Remote.Asking, Reach.Here, isLong = true))
    assertEquals(Shown.Waiting, shown(Shown.Nothing, Remote.Off, Reach.Reconnecting, isLong = true))
  }

  @Test
  fun `every other state has its words`() {
    assertEquals(Shown.Away, shown(Shown.Controls, Remote.Lost, Reach.Away, isLong = true))
    assertEquals(Shown.Away, shown(Shown.NotAllowed, Remote.NotAllowed, Reach.Away, isLong = false))
    assertEquals(Shown.NoAnswer, shown(Shown.Nothing, Remote.NoAnswer, Reach.Here, isLong = false))
    assertEquals(Shown.TooOld, shown(Shown.Nothing, Remote.TooOld, Reach.Here, isLong = false))
    assertEquals(Shown.Ended, shown(Shown.Controls, Remote.Ended, Reach.Here, isLong = false))
  }
}
