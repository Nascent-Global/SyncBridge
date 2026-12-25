package com.nascent.syncbridge.connect

import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

/** Finds a QR code in a picture. One reader belongs to one thread. */
class CodeReader {
  private val reader = QRCodeReader()
  private val hints = mapOf(
    DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE),
    // The desktop draws its code with round dots and a logo in the middle, which needs a closer look.
    DecodeHintType.TRY_HARDER to true,
  )

  /**
   * [grey] holds the picture's brightness, one byte for each dot. A row of it is [stride] bytes
   * long, of which the first [width] count. Returns what the code says, or null if there's none.
   */
  fun read(grey: ByteArray, stride: Int, width: Int, height: Int): String? {
    val picture = PlanarYUVLuminanceSource(grey, stride, height, 0, 0, width, height, false)
    return try {
      reader.decode(BinaryBitmap(HybridBinarizer(picture)), hints).text
    } catch (_: ReaderException) {
      null
    } finally {
      reader.reset()
    }
  }
}

/** The text of a QR code, if it's one of SyncBridge's. Other codes are none of our business. */
fun pairingCode(text: String): String? = text.trim().takeIf { it.startsWith("syncbridge://") }
