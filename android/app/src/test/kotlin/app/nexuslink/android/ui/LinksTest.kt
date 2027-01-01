// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui

import app.nexuslink.android.BuildConfig
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LinksTest {
    @Test
    fun the_links_are_pinned() {
        // Every build says it, as text; Play's opens nothing there.
        assertEquals("github.com/u102l9/nexuslink", SOURCE_ADDRESS)
        if (BuildConfig.PLAY) {
            // Play: no link to the code and its APKs.
            listOf(Link.REPO, Link.RELEASES, Link.PRIVACY).forEach { assertEquals(it.name, "", it.url) }
        } else {
            // GitHub and F-Droid.
            assertEquals("https://$SOURCE_ADDRESS", Link.REPO.url)
            assertEquals("https://github.com/u102l9/nexuslink/releases", Link.RELEASES.url)
            assertEquals("", Link.PRIVACY.url)
        }
    }

    @Test
    fun only_https_on_known_hosts() {
        Link.entries.filter { it.url.isNotEmpty() }.forEach { assertTrue(it.name, Link.allowed(it.url)) }
        assertFalse("an empty link isn't opened", Link.allowed(""))
        assertFalse(Link.allowed("http://example.org/discord"))
        assertFalse(Link.allowed("https://discord.gg.evil.example/x"))
        assertFalse(Link.allowed("https://evil.example/?discord.gg"))
        assertFalse(Link.allowed("intent://x#Intent;end"))
    }

    /** Translations come in as pull requests: none may carry a link. */
    @Test
    fun no_string_resource_has_a_link() {
        val files = File("src/main/res").listFiles { f -> f.name.startsWith("values") }.orEmpty()
            .map { File(it, "strings.xml") }.filter { it.exists() }
        assertTrue("found the strings", files.size >= 10)
        for (file in files) {
            val text = file.readText()
            for (word in listOf("://", "www.", "href", "discord.gg")) {
                assertFalse("${file.path} has \"$word\"", text.contains(word))
            }
        }
    }
}
