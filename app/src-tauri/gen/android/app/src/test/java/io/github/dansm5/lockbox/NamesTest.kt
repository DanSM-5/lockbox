package io.github.dansm5.lockbox

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NamesTest {
    @Test
    fun safeKeepsOrdinaryNames() {
        assertEquals("Fotos 2024.zip", Names.safe("Fotos 2024.zip", "file"))
        assertEquals("año.txt", Names.safe("año.txt", "file"))
    }

    @Test
    fun safeRemovesSeparatorsAndControlCharacters() {
        assertEquals("a_b_c", Names.safe("a/b\\c", "file"))
        assertEquals("ab", Names.safe("a\u0000b\n", "file"))
    }

    @Test
    fun safeFallsBackForUnusableNames() {
        assertEquals("file", Names.safe(null, "file"))
        assertEquals("file", Names.safe("   ", "file"))
        assertEquals("file", Names.safe(".", "file"))
        assertEquals("file", Names.safe("..", "file"))
    }

    @Test
    fun uniqueNumbersClashesBeforeTheExtension() {
        val taken = mutableSetOf<String>()
        assertEquals("photos.tar.gz.age", Names.unique("photos.tar.gz.age", taken))
        assertEquals("photos (2).tar.gz.age", Names.unique("photos.tar.gz.age", taken))
        assertEquals("photos (3).tar.gz.age", Names.unique("photos.tar.gz.age", taken))
    }

    @Test
    fun uniqueIgnoresCase() {
        val taken = mutableSetOf("report.pdf")
        assertEquals("Report (2).PDF", Names.unique("Report.PDF", taken))
    }

    @Test
    fun uniqueHandlesNamesWithoutExtensionAndDotFiles() {
        val taken = mutableSetOf("notes", ".hidden")
        assertEquals("notes (2)", Names.unique("notes", taken))
        assertEquals(".hidden (2)", Names.unique(".hidden", taken))
    }

    @Test
    fun fitsKeepsAMargin() {
        val mb = 1024L * 1024
        assertTrue(Names.fits(10 * mb, 100 * mb))
        assertFalse(Names.fits(90 * mb, 100 * mb))
    }
}
