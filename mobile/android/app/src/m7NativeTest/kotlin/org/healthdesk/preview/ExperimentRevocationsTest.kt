package org.healthdesk.preview

import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class ExperimentRevocationsTest {
    @Test fun legacyReplacementAndExplicitClearKeepExistingSemantics() {
        val slot = ExperimentRevocations()
        var called = 0
        assertTrue(slot.legacy { called += 1 })
        assertTrue(slot.legacy { called += 10 })
        assertTrue(slot.cancel())
        assertEquals(10, called)
        assertFalse(slot.cancel())
        assertTrue(slot.legacy { called += 100 })
        assertTrue(slot.legacy(null))
        assertFalse(slot.cancel())
        assertEquals(10, called)
    }

    @Test fun neitherLegacyNorAnotherClaimCanOvertakeTheExclusiveOwner() {
        val slot = ExperimentRevocations()
        var called = 0
        assertTrue(slot.legacy { called += 1 })
        assertNull(slot.claim { called += 100 })
        assertTrue(slot.cancel())
        val claim = requireNotNull(slot.claim { called += 10 })
        assertFalse(slot.legacy(null))
        assertFalse(slot.legacy { called += 100 })
        assertNull(slot.claim { called += 1000 })
        assertTrue(slot.release(claim))
        assertEquals(11, called)
        val fresh = requireNotNull(slot.claim { called += 100 })
        assertFalse(slot.release(claim))
        assertTrue(slot.release(fresh))
        assertEquals(111, called)
    }

    @Test fun concurrentClaimCannotStartWhileCallbackRunsOutsideSlotLock() {
        val slot = ExperimentRevocations()
        val entered = CountDownLatch(1)
        val resume = CountDownLatch(1)
        val workers = Executors.newFixedThreadPool(2)
        try {
            val claim = requireNotNull(slot.claim {
                entered.countDown()
                check(resume.await(4, TimeUnit.SECONDS))
            })
            val release = workers.submit<Boolean> { slot.release(claim) }
            try {
                assertTrue(entered.await(3, TimeUnit.SECONDS))
                workers.submit {
                    assertNull(slot.claim {})
                    assertFalse(slot.legacy {})
                    assertFalse(slot.cancel())
                }.get(3, TimeUnit.SECONDS)
            } finally { resume.countDown() }
            assertTrue(release.get(3, TimeUnit.SECONDS))
            assertNotNull(slot.claim {})
        } finally { resume.countDown(); workers.shutdownNow() }
    }

    @Test fun failingCleanupCannotPreventLockOrAllowAnotherOwner() {
        val slot = ExperimentRevocations()
        val claim = requireNotNull(slot.claim { error("fixture failure") })
        assertTrue(slot.release(claim))
        assertFalse(slot.cancel())
        assertNull(slot.claim {})
        assertFalse(slot.legacy {})
    }
    @Test fun rejectedForegroundRegistrationClosesLocalControllerWithoutReplacingOwner() {
        val slot = ExperimentRevocations()
        var closed = 0
        var retired = 0
        assertNull(slot.claimOrDispose(false) { closed++ })
        val owner = requireNotNull(slot.claimOrDispose(true) { retired++ })
        assertNull(slot.claimOrDispose(true) { closed++ })
        assertEquals(2, closed)
        assertEquals(0, retired)
        assertTrue(slot.release(owner))
        assertEquals(1, retired)
        val fresh = requireNotNull(slot.claimOrDispose(true) { retired += 10 })
        assertFalse(slot.release(owner))
        assertTrue(slot.release(fresh))
        assertEquals(11, retired)
    }

    @Test fun failedCleanupPreventsUnregisteredForegroundWorkAndClosesRejectedController() {
        val slot = ExperimentRevocations()
        val owner = requireNotNull(slot.claimOrDispose(true) { error("fixture cleanup") })
        assertTrue(slot.release(owner))
        var closed = false
        assertNull(slot.claimOrDispose(true) { closed = true })
        assertTrue(closed)
    }

    @Test fun exceptionWhileDisposingNeverStartedControllerKeepsSlotClosed() {
        val slot = ExperimentRevocations()
        assertNull(slot.claimOrDispose(false) { error("fixture cleanup") })
        assertNull(slot.claim {})
    }
}
