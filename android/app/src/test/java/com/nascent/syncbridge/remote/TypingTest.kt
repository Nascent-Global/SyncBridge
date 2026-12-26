package com.nascent.syncbridge.remote

import java.text.BreakIterator
import kotlin.random.Random
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** What the computer gets when the phone's field changes. */
class TypingTest {
  private val family = "\uD83D\uDC68\u200D\uD83D\uDC69\u200D\uD83D\uDC67"
  private val thumb = "\uD83D\uDC4D"
  private val brownThumb = "$thumb\uD83C\uDFFD"

  /** The text on the computer. It counts letters like the phone does. */
  private var there = ""
  private var works = true
  private val typist = Typist(
    type = { text -> works.also { if (it) there += text } },
    erase = { times ->
      works.also {
        if (it) repeat(times) {
          val letters = BreakIterator.getCharacterInstance().apply { setText(there) }
          letters.last()
          there = there.take(letters.previous().coerceAtLeast(0))
        }
      }
    },
  )

  @Test
  fun `typing on sends only what's new`() {
    assertEquals(Change(0, "h"), change("", "h"))
    assertEquals(Change(0, " "), change("hello", "hello "))
    assertEquals(Change(0, " there"), change("hello", "hello there"))
    assertEquals(Change(0, ""), change("same", "same"))
  }

  @Test
  fun `a replaced word is replaced from where it differs`() {
    assertEquals(Change(1, "lo "), change("helo", "hello "))
    assertEquals(Change(2, "he "), change("teh", "the "))
    assertEquals("In the middle", Change(9, "bright sky"), change("the light sky", "the bright sky"))
  }

  @Test
  fun `an emoji is one Backspace`() {
    for (emoji in listOf(thumb, brownThumb, family, "\uD83C\uDDF3\uD83C\uDDF5", "e\u0301")) {
      assertEquals(emoji, Change(1, ""), change("a$emoji", "a"))
      assertEquals(emoji, Change(0, emoji), change("a", "a$emoji"))
    }
    assertEquals("Another member", Change(1, family.dropLast(1) + "\uDC66"), change(family, family.dropLast(1) + "\uDC66"))
    assertEquals("Its skin follows it", Change(0, brownThumb.drop(2)), change(thumb, brownThumb))
    assertEquals("And goes with it", Change(1, thumb), change(brownThumb, thumb))
  }

  @Test
  fun `deleting across a correction`() = runBlocking {
    for (held in listOf("i", "it", "its", "it's ", "it's fien", "it's fine ", "it's fine", "it's f", "it", "")) {
      assertTrue(typist.become(held))
      assertEquals(held, there)
    }
  }

  @Test
  fun `whatever the field goes through, the computer ends up with it`() = runBlocking {
    val pieces = listOf("a", "b", " ", "word", family, thumb, brownThumb, "é", "नमस्ते", "\u0007")
    val chance = Random(7)
    var held = ""
    repeat(2_000) {
      val from = chance.nextInt(held.length + 1)
      val to = chance.nextInt(from, held.length + 1)
      held = (held.take(from) + (if (chance.nextInt(3) > 0) pieces.random(chance) else "") + held.drop(to)).takeLast(60)
      typist.become(held)
      assertEquals(typed(held), there)
    }
  }

  @Test
  fun `Enter finishes the line, and nothing before it is erased`() = runBlocking {
    typist.become("hello")
    typist.enter("hello")
    typist.become("x")
    typist.become("")
    assertEquals("hello\n", there)
    // Unless someone erases on, in the empty field.
    typist.eraseBefore()
    typist.eraseBefore()
    assertEquals("hell", there)
  }

  @Test
  fun `after a click nothing from before is corrected`() = runBlocking {
    typist.become("helo")
    typist.startOver()
    typist.become("x")
    assertEquals("helox", there)
  }

  @Test
  fun `what didn't go isn't counted`() = runBlocking {
    typist.become("hello")
    works = false
    assertFalse(typist.become("hello there"))
    assertFalse(typist.become("he"))
    assertFalse(typist.enter("hello"))
    assertEquals("hello", typist.sent)
    works = true
    assertTrue(typist.become("help"))
    assertEquals("help", there)
  }

  @Test
  fun `the Backspaces went, but not the text after them`() = runBlocking {
    var erased = 0
    val half = Typist(type = { erased == 0 }, erase = { erased = it; true })
    half.become("teh")
    assertFalse(half.become("the"))
    assertEquals("t", half.sent)
  }

  @Test
  fun `keys that hide in text aren't typed, and aren't counted`() = runBlocking {
    assertEquals("ab", typed("a\u001B\t\u0003\uF700b\uD83D"))
    assertEquals("a\nb\nc", typed("a\r\nb\rc"))
    typist.become("a\u001Bb")
    typist.become("")
    assertEquals("", there)
  }

  @Test
  fun `lines end where Enter was`() {
    assertEquals(null to "abc", lines("abc"))
    assertEquals("abc" to "", lines("abc\n"))
    assertEquals("" to "", lines("\n"))
    assertEquals("a\nb" to "c", lines("a\nb\nc"))
    assertEquals("a" to "b", lines("a\r\nb"))
  }
}
