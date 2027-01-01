// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.core

import android.app.Application
import app.nexuslink.core.NexusLinkException
import app.nexuslink.core.NexusLinkNode
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode

/** [CoreMirror]'s requests belong to one run: none without a run, and a stopped run's never reach the next. */
@RunWith(RobolectricTestRunner::class)
@Config(application = Application::class, sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class CoreMirrorTest {

    private val host = FakeCoreHost(RuntimeEnvironment.getApplication())
    private val remoteOps = mutableListOf<suspend (NexusLinkNode) -> Unit>()
    private val captureFailed = MutableStateFlow<String?>(null)
    private val secureScreen = MutableStateFlow<Core.PcMirrorSecureScreenState?>(null)
    private val cleared = mutableListOf<String>()
    private val mirror = CoreMirror(
        host,
        lock = Any(),
        remoteOp = { remoteOps += it },
        captureFailed = captureFailed,
        secureScreen = secureScreen,
        clearVideo = { cleared += it },
    )

    private fun start(id: String = PC, byPerson: Boolean = true): Job? = mirror.startPcMirror(
        id,
        maxSize = 1280,
        fps = 30,
        bitrate = 4_000_000,
        watch = null,
        display = null,
        clearCachedVideo = true,
        sound = false,
        window = null,
        camera = false,
        byPerson = byPerson,
    )

    @Test
    fun onlyAnErrorNoPictureCanFollowIsAFailure() {
        assertFalse(startMayStillCome(NexusLinkException.Denied(), camera = false))
        assertTrue(startMayStillCome(NexusLinkException.Denied(), camera = true))
        assertTrue(startMayStillCome(NexusLinkException.Offline(), camera = false))
        assertFalse(startMayStillCome(NexusLinkException.Offline(), camera = true))
        assertFalse(startMayStillCome(NexusLinkException.Unsupported(), camera = false))
    }

    @Test
    fun onlyAStopThereOrAnotherViewerIsAStop() {
        for (code in listOf("STOPPED", "IN_USE")) assertTrue(saysStopped(NexusLinkException.Internal("$code: another device sees this screen")))
        assertFalse(saysStopped(NexusLinkException.Internal("INTERNAL: STOPPED")))
        assertFalse(saysStopped(NexusLinkException.Denied()))
        assertFalse(saysStopped(NexusLinkException.Offline()))
    }

    @Test
    fun aStopForSomethingElseHoldsNothing() {
        // The PC closed its own window with this phone's screen, which is session 0 too.
        mirror.stoppedThere(PC)
        assertNull(mirror.held.value)
        start()
        mirror.stoppedThere("other")
        assertNull(mirror.held.value)
        mirror.stopPcMirror(PC)
        mirror.stoppedThere(PC)
        assertNull(mirror.held.value)
        assertNull(captureFailed.value)
    }

    @Test
    fun withNoRunUpARequestGoesNowhere() {
        assertNull(start())
        mirror.stopPcMirror(PC)
        host.settle()
        assertEquals(0, host.starts)
    }

    @Test
    fun aStopWithNoRunStillDropsWhatTheViewShows() {
        captureFailed.value = PC
        secureScreen.value = Core.PcMirrorSecureScreenState(PC, locked = false)

        mirror.stopPcMirror(PC)

        assertNull(captureFailed.value)
        assertNull(secureScreen.value)
        assertEquals(listOf(PC), cleared)
    }

    @Test
    fun aStoppedRunsRequestIsCancelledAndTheNextRunsRequestRunsOnItsOwn() {
        // The first run's request waits on a start that never finishes.
        host.startInProgress = CompletableDeferred()
        val firstRun = host.startRun()
        captureFailed.value = PC
        val stale = start()
        assertNotNull(stale)

        // stop(): the run is cancelled, then its requests are forgotten under the lock.
        runBlocking { firstRun.cancelAndJoin() }
        mirror.forgetRequests()
        host.runScope = null
        assertTrue(stale!!.isCancelled)

        // The next run: its start is done, and its first request waits on nothing old.
        host.startInProgress = null
        host.startRun()
        val fresh = start()
        host.settle()

        assertTrue(fresh!!.isCompleted)
        assertFalse(fresh.isCancelled)
        // Neither request reached a node: what the stale one would have cleared is still there.
        assertEquals(PC, captureFailed.value)
        assertEquals(emptyList<String>(), cleared)
        assertEquals(emptyList<String>(), host.messages)
    }

    @Test
    fun keyframesGoThroughTheRemoteInputQueue() {
        mirror.requestPcMirrorKeyframe(PC)
        assertEquals(1, remoteOps.size)
    }

    private companion object {
        const val PC = "pc"
    }
}
