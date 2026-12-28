package org.healthdesk.ble

import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class NativeFixtureSessionTest {
    @Test fun oneSelfLeaseMayRunOnlyOneSyntheticScenario() {
        val session = requireNotNull(NativeFixtureSession.open(true, 1, { true }, { 1L }))
        session.use {
            assertEquals(NativeFixtureSession.Result.REVIEWED, it.runOnce())
            assertEquals(NativeFixtureSession.Result.REJECTED, it.runOnce())
        }
        assertEquals(NativeFixtureSession.Result.REJECTED, session.runOnce())
    }

    @Test fun delegateInvalidEpochOrAbsentAuthorityCannotStart() {
        assertNull(NativeFixtureSession.open(false, 1, { true }, { 1L }))
        assertNull(NativeFixtureSession.open(true, 0, { true }, { 1L }))
        assertNull(NativeFixtureSession.open(true, 1, { false }, { 1L }))
        assertNull(NativeFixtureSession.open(true, 1, { error("unavailable") }, { 1L }))
    }

    @Test fun leaseLossOrClockFailureCannotDeliverReview() {
        var checks = 0
        val session = requireNotNull(NativeFixtureSession.open(true, 1, { ++checks < 7 }, { 1L }))
        session.use { assertEquals(NativeFixtureSession.Result.REJECTED, it.runOnce()) }
        val expired = requireNotNull(NativeFixtureSession.open(true, 1, { true }, { error("clock") }))
        expired.use { assertEquals(NativeFixtureSession.Result.REJECTED, it.runOnce()) }
    }

    @Test fun closeWhileAuthorityCheckIsPendingCannotReturnReview() {
        val entered = CountDownLatch(1)
        val resume = CountDownLatch(1)
        val workers = Executors.newSingleThreadExecutor()
        var checks = 0
        val session = requireNotNull(NativeFixtureSession.open(true, 1, {
            if (++checks == 3) {
                entered.countDown()
                check(resume.await(4, TimeUnit.SECONDS))
            }
            true
        }, { 1L }))
        try {
            val result = workers.submit<NativeFixtureSession.Result> { session.runOnce() }
            try {
                assertTrue(entered.await(3, TimeUnit.SECONDS))
                session.close()
            } finally { resume.countDown() }
            assertEquals(NativeFixtureSession.Result.REJECTED, result.get(3, TimeUnit.SECONDS))
        } finally { resume.countDown(); session.close(); workers.shutdownNow() }
    }
}
