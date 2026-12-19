package io.github.dansm5.lockbox

import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

class BarsTest {
  @Test
  fun barSizesAreJsonWithDotDecimals() {
    val saved = Locale.getDefault()
    try {
      // A Spanish phone writes 24,5; the page needs 24.5.
      Locale.setDefault(Locale.forLanguageTag("es-ES"))
      assertEquals(
        "{\"top\":24.5,\"right\":0.0,\"bottom\":48.0,\"left\":0.0}",
        barsJson(24.5f, 0f, 48f, 0f),
      )
    } finally {
      Locale.setDefault(saved)
    }
  }
}
