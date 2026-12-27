package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.CountDownLatch
import kotlin.concurrent.thread

class LeaseTest {
    private var now = 10L
    private val arbiter = LeaseArbiter<String> { now }

    @Test fun staleAndReplay() {
        val a = arbiter.begin("A", false)
        assertThrows(IllegalStateException::class.java) { arbiter.begin("B", false) }
        arbiter.revoke(a)
        val b = arbiter.begin("B", false)
        arbiter.revoke(b)
        val next = arbiter.begin("A", false)
        arbiter.revoke(a)
        assertFalse(arbiter.approve(a))
        assertFalse(arbiter.approve(LeaseArbiter.Request("A", false, next.epoch)))
        assertTrue(arbiter.approve(next))
        assertFalse(arbiter.approve(next))
        assertTrue(arbiter.deliver(next))
        assertFalse(arbiter.deliver(next))
        now += 899999
        assertTrue(arbiter.live(next))
        now++
        assertFalse(arbiter.touch(next))
    }

    @Test fun promptTimeoutAndClockRollback() {
        val a = arbiter.begin("A", false)
        now += 90000
        assertFalse(arbiter.approve(a))
        val b = arbiter.begin("B", true)
        now--
        assertFalse(arbiter.approve(b))
        now++
        assertFalse(arbiter.approve(b))
    }

    @Test fun commitAndRevokeAreOrdered() {
        val a = arbiter.begin("A", true)
        arbiter.approve(a)
        assertFalse(arbiter.deliver(a))
        val entered = CountDownLatch(1)
        val attempted = CountDownLatch(1)
        val revoker = thread { entered.await(); attempted.countDown(); arbiter.revoke(a) }
        var count = 0
        arbiter.publish(a, { true }) { entered.countDown(); attempted.await(); count++ }
        revoker.join()
        assertFalse(arbiter.deliver(a))
        val b = arbiter.begin("B", true)
        arbiter.approve(b)
        arbiter.revoke(b)
        assertThrows(IllegalStateException::class.java) { arbiter.publish(b, { true }) { count++ } }
        assertEquals(1, count)
    }
}
