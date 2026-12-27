package com.nascent.syncbridge.ui.theme

import org.junit.Assert.assertEquals
import org.junit.Test

/** Which theme a phone has when the app starts, and that it never changes by itself. */
class FirstThemeTest {
  @Test
  fun `a phone that never had SyncBridge starts in Material, in soft violet`() {
    assertEquals(Theme.Material, themeToStartWith(null, hasSettings = false, hasEngine = false))
    assertEquals(Colours.SoftViolet, coloursToStartWith(null))
  }

  @Test
  fun `a phone that had SyncBridge before stays classic`() {
    // Something was saved in its settings.
    assertEquals(Theme.Classic, themeToStartWith(null, hasSettings = true, hasEngine = false))
    // The engine has been here, which is where a pairing is kept.
    assertEquals(Theme.Classic, themeToStartWith(null, hasSettings = false, hasEngine = true))
    assertEquals(Theme.Classic, themeToStartWith(null, hasSettings = true, hasEngine = true))
  }

  @Test
  fun `what was written down holds, whatever the phone has by now`() {
    for (hasSettings in listOf(false, true)) {
      for (hasEngine in listOf(false, true)) {
        assertEquals(Theme.Material, themeToStartWith("Material", hasSettings, hasEngine))
        assertEquals(Theme.Classic, themeToStartWith("Classic", hasSettings, hasEngine))
      }
    }
  }

  @Test
  fun `something unknown that was written down counts as nothing`() {
    assertEquals(Theme.Material, themeToStartWith("Glass", hasSettings = false, hasEngine = false))
    assertEquals(Theme.Classic, themeToStartWith("Glass", hasSettings = true, hasEngine = false))
    assertEquals(Colours.SoftViolet, coloursToStartWith("Teal"))
  }

  @Test
  fun `the chosen colours are kept by their names`() {
    for (colours in Colours.entries) assertEquals(colours, coloursToStartWith(colours.name))
  }
}
