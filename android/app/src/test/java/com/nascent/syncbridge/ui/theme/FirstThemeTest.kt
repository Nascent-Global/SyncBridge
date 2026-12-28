package com.nascent.syncbridge.ui.theme

import org.junit.Assert.assertEquals
import org.junit.Test

/** Which theme is kept for a phone when the app starts, that it never changes by itself, and which one is drawn. */
class FirstThemeTest {
  @Test
  fun `a phone that never had SyncBridge starts in Material, in soft violet`() {
    assertEquals(Theme.Material, themeToStartWith(null, hasSettings = false, hasEngine = false))
    assertEquals(Colours.SoftViolet, coloursToStartWith(null))
  }

  @Test
  fun `while classic isn't offered, every phone is drawn in Material, whatever was saved`() {
    for (kept in Theme.entries) assertEquals(Theme.Material, drawn(kept, classicIsOffered = false))
    // That's how it stands now: a saved Classic is drawn in Material, and is still read as Classic.
    val saved = themeToStartWith("Classic", hasSettings = true, hasEngine = true)
    assertEquals(Theme.Classic, saved)
    assertEquals(Theme.Material, drawn(saved, CLASSIC_IS_OFFERED))
    // Offered again, what was chosen is back.
    for (kept in Theme.entries) assertEquals(kept, drawn(kept, classicIsOffered = true))
  }

  @Test
  fun `a phone where nobody chose has Material written down, also one that had SyncBridge before`() {
    for (hasSettings in listOf(false, true)) {
      for (hasEngine in listOf(false, true)) {
        assertEquals(Theme.Material, drawn(themeToStartWith(null, hasSettings, hasEngine), CLASSIC_IS_OFFERED))
      }
    }
  }

  @Test
  fun `Settings has no theme to choose while there's only one`() {
    assertEquals(listOf(Theme.Material), themesOffered(classicIsOffered = false))
    assertEquals(listOf(Theme.Material), themesOffered(CLASSIC_IS_OFFERED))
    assertEquals(listOf(Theme.Classic, Theme.Material), themesOffered(classicIsOffered = true))
  }

  @Test
  fun `where classic is offered, a phone that had SyncBridge before starts in it`() {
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
