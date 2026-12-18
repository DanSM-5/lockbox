package io.github.dansm5.lockbox

import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.LuminanceSource
import com.google.zxing.NotFoundException
import com.google.zxing.ReaderException
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.common.GlobalHistogramBinarizer
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

/** Reads QR codes with ZXing (D-037), from pixels: no Android classes, so JVM tests cover it. */
object QrDecode {
    private val hints = mapOf(
        DecodeHintType.TRY_HARDER to true,
        DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE),
        DecodeHintType.CHARACTER_SET to "UTF-8",
    )

    /** The text of a QR code in ARGB [pixels] (row by row), or null if there isn't one. */
    fun fromPixels(width: Int, height: Int, pixels: IntArray): String? =
        fromLuminance(RGBLuminanceSource(width, height, pixels))

    /** Tries both binarizers, then the inverted picture (light code on a dark screen). */
    fun fromLuminance(source: LuminanceSource): String? {
        for (s in listOf(source, source.invert())) {
            for (bitmap in listOf(BinaryBitmap(HybridBinarizer(s)), BinaryBitmap(GlobalHistogramBinarizer(s)))) {
                try {
                    return QRCodeReader().decode(bitmap, hints).text
                } catch (_: NotFoundException) {
                } catch (_: ReaderException) {
                }
            }
        }
        return null
    }
}
