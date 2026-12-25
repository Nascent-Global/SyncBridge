package com.nascent.syncbridge.connect

import java.awt.image.BufferedImage
import javax.imageio.ImageIO
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The desktop draws its code with round dots and a logo in the middle. The phone must read that. */
class CodeReaderTest {
  /** An example code. Its address is made up and its secret opens nothing. */
  private val code =
    "syncbridge://192.168.1.20:48370/y3oETBmnAnWpXfbIWjAjUe0SEsZ8zR8TBFFFKPumIWI/EvolMW6UXYv-ZmHW2s6myw"

  private fun read(name: String): String? {
    val picture = ImageIO.read(javaClass.getResourceAsStream("/$name"))
    val grey = BufferedImage(picture.width, picture.height, BufferedImage.TYPE_BYTE_GRAY)
    grey.graphics.drawImage(picture, 0, 0, null)
    val bytes = ByteArray(picture.width * picture.height)
    grey.raster.getDataElements(0, 0, picture.width, picture.height, bytes)
    return CodeReader().read(bytes, picture.width, picture.width, picture.height)
  }

  @Test
  fun readsTheDesktopsCode() = assertEquals(code, read("desktop-code.png"))

  @Test
  fun readsItFromTheSideSmallAndNoisy() = assertEquals(code, read("desktop-code-photo.jpg"))

  @Test
  fun rowsMayBeLongerThanThePicture() {
    // Cameras pad each row. The padding must be skipped, not read.
    val picture = ImageIO.read(javaClass.getResourceAsStream("/desktop-code.png"))
    val stride = picture.width + 24
    val bytes = ByteArray(stride * picture.height)
    for (y in 0 until picture.height) for (x in 0 until picture.width) {
      val colour = picture.getRGB(x, y)
      val grey = ((colour shr 16 and 255) * 299 + (colour shr 8 and 255) * 587 + (colour and 255) * 114) / 1000
      bytes[y * stride + x] = grey.toByte()
    }
    assertEquals(code, CodeReader().read(bytes, stride, picture.width, picture.height))
  }

  @Test
  fun findsNothingInAnEmptyPicture() = assertNull(CodeReader().read(ByteArray(640 * 480) { 120 }, 640, 640, 480))

  @Test
  fun onlyTakesSyncBridgesOwnCodes() {
    assertEquals(code, pairingCode(" $code\n"))
    assertNull(pairingCode("https://example.com/syncbridge://"))
  }
}
