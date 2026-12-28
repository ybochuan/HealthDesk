package org.healthdesk.preview
import kotlinx.coroutines.runBlocking
import org.healthdesk.contract.LeaseArbiter
import org.junit.Test
import org.junit.Assert.*

class HcFactFenceTest {
    private var time=0L
    private val authority = LeaseArbiter<String> { time }
    private val ticket = authority.begin("A",false).also { check(authority.approve(it) && authority.deliver(it)) }
    private val lease = object:MemberGate.ExperimentLease() {
        override fun live()=authority.active(ticket)
        override fun <T> commit(work:()->T)=authority.commit(ticket,{true},work)
    }
    private var allowed=true
    private var probes=0; private var reads=0; private var deliveries=0
    private fun select(onProbe:(Int)->Unit={},onRead:()->Unit={}) = runBlocking {
        withVerifiedSdkFact(lease,{onProbe(++probes);check(allowed)},{check(allowed && lease.live())},
            { reads++;onRead();HcLocalFact.NotCurrent },{ deliveries++ })
    }
    @Test fun deniedBeforeReadCannotTouchLedger() {
        allowed=false;assertTrue(runCatching { select() }.isFailure)
        assertEquals(0,reads);assertEquals(0,deliveries)
    }
    @Test fun revokedAfterReadCannotReleaseHistoricalFact() {
        assertTrue(runCatching { select(onRead={authority.revoke(ticket)}) }.isFailure)
        assertEquals(1,reads);assertEquals(0,deliveries)
    }
    @Test fun osPermissionLostBetweenChecksDoesNotPublish() {
        assertTrue(runCatching { select(onProbe={if(it==2) allowed=false}) }.isFailure)
        assertEquals(1,reads);assertEquals(0,deliveries)
    }
    @Test fun expiredLeaseDoesNotRead() {
        time=900_000;assertTrue(runCatching { select() }.isFailure)
        assertEquals(0,reads);assertEquals(0,deliveries)
    }
    @Test fun validOnlyDeliversOnce() {
        select();assertEquals(2,probes);assertEquals(1,reads);assertEquals(1,deliveries)
    }
}
