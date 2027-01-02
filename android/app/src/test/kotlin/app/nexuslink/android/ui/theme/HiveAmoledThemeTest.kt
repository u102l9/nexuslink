// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui.theme

import androidx.compose.ui.graphics.Color
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pure black for Hive: its own blue-black ramp in dark, nothing in Wax, and the other looks as before. */
class HiveAmoledThemeTest {

    @Test
    fun `Hive dark with Pure black picks the blue-black ramp`() {
        val p = hivePalette(dark = true, amoled = true)
        assertSame(Tokens.hiveCombBlack, p)
        assertEquals(Color(0xFF000000), p.surface)
        assertEquals(Color(0xFF050A14), p.surfaceContainerLow)
        assertEquals(Color(0xFF0B1220), p.surfaceContainer)
        assertEquals(Color(0xFF111A2C), p.surfaceContainerHigh)
        assertEquals(Color(0xFF18243A), p.surfaceContainerHighest)
        assertEquals(Color(0xFF22334C), p.outlineVariant)
        assertEquals(Color(0xFF0C1B2E), p.secondaryContainer)
        // The cyan and ice stay Hive's.
        assertEquals(Tokens.hiveComb.primary, p.primary)
        assertEquals(Tokens.hiveComb.onSurface, p.onSurface)
        assertEquals(Tokens.hiveComb.primaryContainer, p.primaryContainer)
        // Blue-black ramp, not the generic AMOLED: blue above red on every lifted surface.
        for (c in listOf(p.surfaceContainerLow, p.surfaceContainer, p.surfaceContainerHigh, p.surfaceContainerHighest)) {
            assertTrue("$c is blue", c.blue > c.red)
        }
    }

    @Test
    fun `Hive dark without Pure black and Wax are unchanged`() {
        assertSame(Tokens.hiveComb, hivePalette(dark = true, amoled = false))
        assertSame(Tokens.hiveWax, hivePalette(dark = false, amoled = false))
        assertSame(Tokens.hiveWax, hivePalette(dark = false, amoled = true))
    }

    @Test
    fun `Pure black goes to Hive's ramp for Hive and the generic one elsewhere`() {
        // Hive dark: its own ramp, never the cool override.
        assertEquals(false to true, pureBlack("hive", dark = true, amoled = true, isBlackSwatch = false))
        assertEquals(false to true, pureBlack("hive", dark = true, amoled = true, isBlackSwatch = true))
        // Off, or in light: nothing.
        assertEquals(false to false, pureBlack("hive", dark = true, amoled = false, isBlackSwatch = false))
        assertEquals(false to false, pureBlack("hive", dark = false, amoled = true, isBlackSwatch = false))
        // Graphite and the Black colour keep the generic override, as before.
        assertEquals(true to false, pureBlack("graphite", dark = true, amoled = true, isBlackSwatch = false))
        assertEquals(true to false, pureBlack("bloom", dark = true, amoled = true, isBlackSwatch = true))
        assertEquals(true to false, pureBlack("glass", dark = true, amoled = true, isBlackSwatch = true))
        assertEquals(false to false, pureBlack("bloom", dark = true, amoled = true, isBlackSwatch = false))
        assertEquals(false to false, pureBlack("graphite", dark = false, amoled = true, isBlackSwatch = false))
    }

    @Test
    fun `the comb is lighter on pure black`() {
        assertEquals(0.16f, Tokens.COMB_LINE_ALPHA_AMOLED, 0.0001f)
        assertEquals(0.45f, Tokens.COMB_GLOW_ALPHA_AMOLED, 0.0001f)
        assertFalse(Tokens.COMB_LINE_ALPHA_AMOLED >= Tokens.COMB_LINE_ALPHA_DARK)
        assertFalse(Tokens.COMB_GLOW_ALPHA_AMOLED >= Tokens.COMB_GLOW_ALPHA_DARK)
    }

    @Test
    fun theCombRestsOnlyWhereAPulseEnded() {
        assertNull(combRest(1f, 1.03f))
        val rest = combRest(4.48f, 4.51f)!!
        assertEquals(4.49f, rest, 0.001f)
        // It goes on from there, without stopping at the same pulse again.
        assertNull(combRest(rest, rest + 0.005f))
    }
}
