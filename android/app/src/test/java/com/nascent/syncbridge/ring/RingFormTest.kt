package com.nascent.syncbridge.ring

import com.nascent.syncbridge.ui.Form
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

/** The shape around the phone on Material's ring screen. */
class RingFormTest {
  @Test
  fun `it goes from one scalloped shape to the other and back, beat by beat`() {
    assertEquals(Form.Cookie9, ringForm(0))
    assertEquals(Form.Cookie12, ringForm(1))
    for (beat in 0..20) {
      assertNotEquals(ringForm(beat), ringForm(beat + 1))
      assertEquals(ringForm(beat), ringForm(beat + 2))
    }
  }
}
