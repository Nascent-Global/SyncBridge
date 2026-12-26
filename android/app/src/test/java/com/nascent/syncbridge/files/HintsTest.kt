package com.nascent.syncbridge.files

import com.nascent.syncbridge.link.Direction
import com.nascent.syncbridge.link.Status
import com.nascent.syncbridge.link.Transfer
import com.nascent.syncbridge.link.Way
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** When a line under a file explains something, and which. */
class HintsTest {
  private fun file(id: Long, way: Way?, status: Status = Status.Finished) =
    Transfer(id, "a.pdf", 1, if (way == Way.Picked) Direction.ToComputer else Direction.ToPhone, status, way = way)

  private fun due(vararg files: Transfer, seen: Set<Hint> = emptySet(), takesAll: Boolean = false, asksOver: Boolean = false) =
    hint(files.toList(), seen, takesAll, asksOver)

  @Test
  fun `each kind has its own`() {
    assertEquals(HintAt(1, Hint.Share), due(file(1, Way.Picked)))
    assertEquals(HintAt(1, Hint.Take), due(file(1, Way.Answered)))
    assertEquals(HintAt(1, Hint.Over), due(file(1, Way.AnsweredLater)))
  }

  @Test
  fun `nothing under a file that was shared, or taken without a question`() {
    assertNull(due(file(1, null)))
    assertNull(due(file(1, null).copy(direction = Direction.ToComputer)))
  }

  @Test
  fun `only once the file has arrived`() {
    for (status in listOf(Status.Waiting, Status.Moving(1), Status.Stopped("")))
      for (way in Way.entries) assertNull(due(file(1, way, status)))
  }

  @Test
  fun `never twice`() {
    for (way in Way.entries) assertNull(due(file(1, way), seen = Hint.entries.toSet()))
    assertNull(due(file(1, Way.Picked), seen = setOf(Hint.Share)))
  }

  @Test
  fun `one at a time, the newest file's first`() {
    val files = arrayOf(file(3, Way.Answered), file(2, Way.Picked))
    assertEquals(HintAt(3, Hint.Take), due(*files))
    assertEquals(HintAt(2, Hint.Share), due(*files, seen = setOf(Hint.Take)))
  }

  @Test
  fun `one that waited had to be answered too`() {
    assertEquals(HintAt(1, Hint.Take), due(file(1, Way.AnsweredLater), seen = setOf(Hint.Over)))
  }

  @Test
  fun `nothing that's switched on already`() {
    assertNull(due(file(1, Way.Answered), takesAll = true))
    assertEquals(HintAt(1, Hint.Take), due(file(1, Way.AnsweredLater), asksOver = true))
    assertNull(due(file(1, Way.AnsweredLater), takesAll = true, asksOver = true))
  }
}
