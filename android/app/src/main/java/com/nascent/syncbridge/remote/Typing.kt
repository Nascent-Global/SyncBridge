package com.nascent.syncbridge.remote

import java.text.BreakIterator

/*
 * What's typed in the remote. The phone's keyboard doesn't type letters one by one: it corrects,
 * replaces and swipes whole words. So there's a field here, and after each change the computer gets
 * the difference between what it was sent and what the field holds. None of this knows Android.
 */

/** This many times Backspace on the computer, and then [text]. */
internal data class Change(val backspaces: Int, val text: String)

/**
 * What makes [held] out of [sent] on the computer, where it can only be changed at the end. One
 * Backspace takes away what a person sees as one letter, also when that's several characters, like
 * most emoji. So nothing is kept that ends in the middle of one.
 */
internal fun change(sent: String, held: String): Change {
  val ends = letterEnds(sent)
  val same = sent.commonPrefixWith(held).length
  val kept = ends.lastOrNull { it <= same } ?: 0
  return Change(ends.count { it > kept }, held.substring(kept))
}

/** Where each letter that a person would count ends. */
private fun letterEnds(text: String): List<Int> {
  val letters = BreakIterator.getCharacterInstance().apply { setText(text) }
  return generateSequence { letters.next().takeIf { it != BreakIterator.DONE } }.toList()
}

/**
 * What of [text] the engine types. It leaves the same out, and what isn't typed mustn't be counted
 * as a Backspace later: keys that hide among the letters, and half an emoji.
 */
internal fun typed(text: String) = buildString {
  val plain = text.replace("\r\n", "\n").replace('\r', '\n')
  for ((i, letter) in plain.withIndex()) {
    val isKey = letter != '\n' && letter.isISOControl() || letter in '\uF700'..'\uF8FF'
    val isHalf = letter.isHighSurrogate() && plain.getOrNull(i + 1)?.isLowSurrogate() != true ||
      letter.isLowSurrogate() && plain.getOrNull(i - 1)?.isHighSurrogate() != true
    if (!isKey && !isHalf) append(letter)
  }
}

/** The lines in [text] that are finished with Enter, and what's after them. The first is null when none is. */
internal fun lines(text: String): Pair<String?, String> {
  val end = text.indexOfLast { it == '\n' || it == '\r' }
  if (end < 0) return null to text
  val line = text.substring(0, end)
  return (if (text[end] == '\n') line.removeSuffix("\r") else line) to text.substring(end + 1)
}

/**
 * Keeps the computer at what the field holds. [type] and [erase] say whether it went. What didn't go
 * isn't counted, so [sent] is always what really stands on the computer. It's kept nowhere else.
 */
internal class Typist(private val type: suspend (String) -> Boolean, private val erase: suspend (Int) -> Boolean) {
  /** The line that's on the computer, up to where it's typing. */
  var sent = ""
    private set

  /** The field holds this now. */
  suspend fun become(held: String): Boolean {
    val wanted = typed(held)
    val (backspaces, text) = change(sent, wanted)
    if (backspaces > 0) {
      if (!erase(backspaces)) return false
      sent = wanted.dropLast(text.length)
    }
    if (text.isNotEmpty()) {
      if (!type(text)) return false
      sent = wanted
    }
    return true
  }

  /** The field held this [line], and then came Enter. After it a new line begins, and this one can't be corrected any more. */
  suspend fun enter(line: String) = become(line + "\n").also { if (it) startOver() }

  /** Backspace while the field is empty. It goes for something that was on the computer before. */
  suspend fun eraseBefore() = erase(1)

  /** From here on it's another place on the computer, or another line. Nothing that was typed before may be erased there. */
  fun startOver() {
    sent = ""
  }
}
