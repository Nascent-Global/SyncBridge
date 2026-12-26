package com.nascent.syncbridge.settings

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** "Let it start by itself" only shows on phones whose maker has a page for it. */
class AutostartTest {
  @Test
  fun `known makers have a page`() {
    for ((maker, brand) in listOf("vivo" to "vivo", "Xiaomi" to "Redmi", "OPPO" to "OPPO", "realme" to "realme", "OnePlus" to "OnePlus", "HUAWEI" to "HUAWEI")) {
      assertTrue(maker, autostartPages(maker, brand).isNotEmpty())
    }
  }

  @Test
  fun `others have none`() {
    for (maker in listOf("Google", "samsung", "motorola", "Fairphone", "")) assertEquals(maker, 0, autostartPages(maker, maker).size)
  }
}
