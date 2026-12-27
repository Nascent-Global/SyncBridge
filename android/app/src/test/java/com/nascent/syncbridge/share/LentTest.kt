package com.nascent.syncbridge.share

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Which addresses from other apps are opened at all. */
class LentTest {
  private val storage = "com.android.externalstorage.documents"
  private val tree = listOf("tree", "primary:Pictures/Screenshots", "document", "primary:Pictures/Screenshots/a.png")
  private fun can(authority: String?, vararg path: String, scheme: String? = "content") = canBeLent(scheme, authority, path.toList(), "com.nascent.syncbridge")

  @Test
  fun `what apps share in earnest is fine`() {
    assertTrue(can("media", "external", "images", "media", "42"))
    assertTrue("From another profile", can("10@media", "external", "images", "media", "42"))
    assertTrue(can("com.example.files.provider", "shared", "a.pdf"))
    assertTrue("One file from Android's picker", can(storage, "document", "primary:Download/a.pdf"))
    assertTrue(can("com.example.tree", "a", "tree"))
  }

  @Test
  fun `nothing leads through a chosen folder, however it's spelled`() {
    for (authority in listOf(storage, "0@$storage", "10@$storage", "0@0@$storage", "@$storage", "com.example.files"))
      assertFalse(authority, can(authority, *tree.toTypedArray()))
    assertFalse(can(storage, "TREE", "primary:Pictures"))
  }

  @Test
  fun `nothing leads to this app's own providers, however they're spelled`() {
    for (name in listOf("com.nascent.syncbridge.pictures", "com.nascent.syncbridge.androidx-startup", "com.nascent.syncbridge", "COM.Nascent.SyncBridge.pictures"))
      for (user in listOf("", "0@", "10@", "0@0@", "@")) assertFalse(user + name, can(user + name, "clipboard", "picture-1.png"))
    assertTrue("Another app that begins like it", can("com.nascent.syncbridgeplus.files", "a"))
  }

  @Test
  fun `only addresses that Android lends`() {
    for (scheme in listOf("file", "http", "android.resource", null)) assertFalse("$scheme", can("media", "a", scheme = scheme))
    for (nobody in listOf(null, "", "0@")) assertFalse("$nobody", can(nobody, "a"))
  }
}
