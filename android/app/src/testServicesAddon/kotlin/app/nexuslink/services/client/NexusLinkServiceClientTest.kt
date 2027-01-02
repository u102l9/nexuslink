// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.services.client

import app.nexuslink.services.ServiceStatus
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NexusLinkServiceClientTest {
    @Test
    fun pinnedServiceCertificatesAreValidSha256Digests() {
        assertTrue(NexusLinkServiceContract.TRUSTED_SERVICE_CERT_SHA256.isNotEmpty())
        for (digestHex in NexusLinkServiceContract.TRUSTED_SERVICE_CERT_SHA256) {
            val bytes = NexusLinkServiceClient.decodeSha256Hex(digestHex)
            assertNotNull("Expected valid 32-byte SHA-256 hex digest for $digestHex", bytes)
            assertEquals(32, bytes!!.size)
        }
    }

    @Test
    fun decodeSha256HexNormalizesCaseAndColonsAndRejectsInvalid() {
        val raw = "E055B7E6A622168DA36E7B9F730369C8F140E5BA87DF1E16F31FD754434EEA0D"
        val colons = "e0:55:b7:e6:a6:22:16:8d:a3:6e:7b:9f:73:03:69:c8:f1:40:e5:ba:87:df:1e:16:f3:1f:d7:54:43:4e:ea:0d"
        val decodedRaw = NexusLinkServiceClient.decodeSha256Hex(raw)
        val decodedColons = NexusLinkServiceClient.decodeSha256Hex(colons)
        assertNotNull(decodedRaw)
        assertArrayEquals(decodedRaw, decodedColons)
        assertNull(NexusLinkServiceClient.decodeSha256Hex(""))
        assertNull(NexusLinkServiceClient.decodeSha256Hex("abcd"))
        assertNull(NexusLinkServiceClient.decodeSha256Hex("g".repeat(64)))
    }

    @Test
    fun matchesAnyDigestRequiresExactMatch() {
        val allowed = NexusLinkServiceContract.TRUSTED_SERVICE_CERT_SHA256.mapNotNull(NexusLinkServiceClient::decodeSha256Hex)
        val matching = NexusLinkServiceClient.decodeSha256Hex("e055b7e6a622168da36e7b9f730369c8f140e5ba87df1e16f31fd754434eea0d")!!
        val bogus = ByteArray(32) { 0x42 }
        assertTrue(NexusLinkServiceClient.matchesAnyDigest(matching, allowed))
        assertFalse(NexusLinkServiceClient.matchesAnyDigest(bogus, allowed))
        assertFalse(NexusLinkServiceClient.matchesAnyDigest(matching, emptyList()))
    }

    @Test
    fun uninstallPackageLimitsRejectNexusLinkAndMalformedPackages() {
        assertEquals("sn.nexuslink.services", NexusLinkServiceContract.SERVICE_PACKAGE)
        assertEquals("sn.nexuslink.services.ACTION_BIND", NexusLinkServiceContract.ACTION_BIND)
        assertEquals("sn.nexuslink.services.ACTION_SETTINGS", NexusLinkServiceContract.ACTION_SETTINGS)
        assertTrue(NexusLinkServiceContract.isAllowedUninstallPackage("com.example.app", "com.nexus.link"))
        assertTrue(NexusLinkServiceContract.isAllowedUninstallPackage("org.Some_App.v2", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.android.settings"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.google.android.apps.authenticator2"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.nexus.link", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.nexus.link.dev", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.nexus.link.services", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("sn.nexuslink.services", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("sn.nexuslink.services.dev", "com.nexus.link"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.custom.fork", "com.custom.fork"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com.example.app; reboot"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("--user 0 com.example.app"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage("com"))
        assertFalse(NexusLinkServiceContract.isAllowedUninstallPackage(""))
    }

    @Test
    fun backgroundLaunchAndProvisioningRestrictPackageAndActivity() {
        val allowed = setOf("com.nexus.link", "com.nexus.link.dev")
        val pcStart = NexusLinkServiceContract.ALLOWED_BACKGROUND_ACTIVITY
        assertTrue(NexusLinkServiceContract.isAllowedBackgroundLaunch("com.nexus.link", pcStart, allowed))
        assertTrue(NexusLinkServiceContract.isAllowedBackgroundLaunch("com.nexus.link.dev", pcStart, allowed))
        assertFalse(NexusLinkServiceContract.isAllowedBackgroundLaunch("com.nexus.link", "app.nexuslink.android.MainActivity", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedBackgroundLaunch("com.other.app", pcStart, allowed))
        assertFalse(NexusLinkServiceContract.isAllowedBackgroundLaunch("com.nexus.link", "", allowed))

        assertTrue(NexusLinkServiceContract.isAllowedProvisionPackage("com.nexus.link", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedProvisionPackage("com.other.app", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedProvisionPackage("invalid", allowed))
    }

    @Test
    fun displayPointerBrightnessAndShellCommandsEnforceHelperLimits() {
        assertTrue(NexusLinkServiceContract.isAllowedBrightness(0))
        assertTrue(NexusLinkServiceContract.isAllowedBrightness(255))
        assertFalse(NexusLinkServiceContract.isAllowedBrightness(-1))
        assertFalse(NexusLinkServiceContract.isAllowedBrightness(256))

        assertTrue(NexusLinkServiceContract.isAllowedDisplayRequest(1080, 1920, 320, 8_000_000, 60, "h264"))
        assertFalse(NexusLinkServiceContract.isAllowedDisplayRequest(8, 1920, 320, 8_000_000, 60, "h264"))
        assertFalse(NexusLinkServiceContract.isAllowedDisplayRequest(1080, 1920, 50, 8_000_000, 60, "h264"))
        assertFalse(NexusLinkServiceContract.isAllowedDisplayRequest(1080, 1920, 320, 0, 60, "h264"))
        assertFalse(NexusLinkServiceContract.isAllowedDisplayRequest(1080, 1920, 320, 8_000_000, 60, "vp9"))

        assertTrue(NexusLinkServiceContract.isAllowedPointerStart("left", 0.5f))
        assertTrue(NexusLinkServiceContract.isAllowedPointerStart("right", 0.0f))
        assertFalse(NexusLinkServiceContract.isAllowedPointerStart("top", 0.5f))
        assertFalse(NexusLinkServiceContract.isAllowedPointerStart("left", Float.NaN))

        val allowed = setOf("com.nexus.link", "com.nexus.link.dev")
        assertTrue(NexusLinkServiceContract.isAllowedShellCommand("svc wifi enable", allowed))
        assertTrue(NexusLinkServiceContract.isAllowedShellCommand("settings put system screen_brightness 128", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("pm uninstall com.example.app", allowed))
        assertTrue(
            NexusLinkServiceContract.isAllowedShellCommand(
                "am start -n com.nexus.link/${NexusLinkServiceContract.ALLOWED_BACKGROUND_ACTIVITY}",
                allowed,
            ),
        )
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("pm uninstall com.nexus.link", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("pm uninstall com.nexus.link.dev", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("am start -n com.nexus.link/.MainActivity", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("am start -n com.example/.MainActivity", allowed))
        assertFalse(NexusLinkServiceContract.isAllowedShellCommand("reboot", allowed))
    }

    @Test
    fun apiVersionHandshakeRejectsUnknownAndMismatchedVersions() {
        assertTrue(NexusLinkServiceContract.isSupportedApiVersion(NexusLinkServiceContract.API_VERSION))
        assertFalse(NexusLinkServiceContract.isSupportedApiVersion(0))
        assertFalse(NexusLinkServiceContract.isSupportedApiVersion(-1))
        assertFalse(NexusLinkServiceContract.isSupportedApiVersion(NexusLinkServiceContract.API_VERSION + 1))

        fun status(version: Int, enabled: Boolean = true, authorized: Boolean = true) = ServiceStatus(
            apiVersion = version,
            serviceEnabled = enabled,
            callerAuthorized = authorized,
            privilegedApp = true,
            capabilities = 0L,
            callAudioSupported = false,
            uhidAvailable = true,
            virtualDeviceSupported = true,
        )

        assertNull(
            NexusLinkServiceClient.handshakeRejectionReason(
                NexusLinkServiceContract.API_VERSION,
                status(NexusLinkServiceContract.API_VERSION),
            ),
        )
        assertNotNull(NexusLinkServiceClient.handshakeRejectionReason(0, status(1)))
        assertNotNull(NexusLinkServiceClient.handshakeRejectionReason(2, status(2)))
        assertNotNull(NexusLinkServiceClient.handshakeRejectionReason(1, status(2)))
        assertNotNull(NexusLinkServiceClient.handshakeRejectionReason(1, null))
        assertEquals(
            "service disabled",
            NexusLinkServiceClient.handshakeRejectionReason(1, status(1, enabled = false)),
        )
        assertEquals(
            "caller not authorized",
            NexusLinkServiceClient.handshakeRejectionReason(1, status(1, authorized = false)),
        )
    }
}
