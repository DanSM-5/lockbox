package io.github.dansm5.lockbox

import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class QrDecodeTest {
    /** A QR code drawn into a bigger grey picture, [px] pixels per module. */
    private fun picture(text: String, px: Int, invert: Boolean = false): Triple<Int, Int, IntArray> {
        val hints = mapOf(EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.L, EncodeHintType.MARGIN to 4)
        val m = QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 0, 0, hints)
        val (w, h) = m.width * px + 300 to m.height * px + 200
        val dark = if (invert) 0xFFFFFFFF.toInt() else 0xFF000000.toInt()
        val light = if (invert) 0xFF000000.toInt() else 0xFFFFFFFF.toInt()
        val pixels = IntArray(w * h) { 0xFF888888.toInt() }
        for (y in 0 until m.height * px) for (x in 0 until m.width * px) {
            pixels[(y + 100) * w + x + 150] = if (m.get(x / px, y / px)) dark else light
        }
        return Triple(w, h, pixels)
    }

    // A post-quantum public key's size in capitals (D-036): 1,959 alphanumeric characters.
    private val bigKey = "AGE1PQ1" + "QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L".repeat(61).take(1952)

    @Test fun readsADensePublicKey() {
        val (w, h, p) = picture(bigKey, 4)
        assertEquals(bigKey, QrDecode.fromPixels(w, h, p))
    }

    @Test fun readsALightCodeOnDark() {
        val (w, h, p) = picture("AGE-SECRET-KEY-PQ-1EXAMPLE", 6, invert = true)
        assertEquals("AGE-SECRET-KEY-PQ-1EXAMPLE", QrDecode.fromPixels(w, h, p))
    }

    @Test fun returnsNullWithoutACode() {
        assertNull(QrDecode.fromPixels(50, 50, IntArray(2500) { 0xFFFFFFFF.toInt() }))
    }
}
