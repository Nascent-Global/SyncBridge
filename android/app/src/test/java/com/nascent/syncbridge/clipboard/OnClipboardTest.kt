package com.nascent.syncbridge.clipboard

import org.junit.Assert.assertEquals
import org.junit.Test

/** What "Send what I copied" makes of the clipboard. */
class OnClipboardTest {
  private fun found(isEmpty: Boolean = false, text: String? = "Hi", isPrivate: Boolean = false, isOurs: Boolean = false) =
    sortOut(isEmpty, text, isPrivate, isOurs, copiedAt = 7)

  @Test
  fun `text is sent, with when it was copied`() = assertEquals(OnClipboard.Text("Hi", isPrivate = false, copiedAt = 7), found())

  @Test
  fun `private text is sent too, and stays marked`() = assertEquals(OnClipboard.Text("Hi", isPrivate = true, copiedAt = 7), found(isPrivate = true))

  @Test
  fun `an empty clipboard or blank text is nothing`() {
    assertEquals(OnClipboard.Nothing, found(isEmpty = true, text = null))
    assertEquals(OnClipboard.Nothing, found(text = " \n"))
  }

  @Test
  fun `a picture isn't text`() = assertEquals(OnClipboard.NotText, found(text = null))

  @Test
  fun `what the computer sent doesn't go back`() = assertEquals(OnClipboard.FromComputer, found(isOurs = true))
}
