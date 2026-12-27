package org.healthdesk.ble

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class ProcessBleOwnerTest {
    private val lease = SpaceLease("fixture-person-a", "A", 1, Mode.SELF)
    private val scale = SyntheticPeripheral(Profile.WEIGHT, ReadScope(lease, Capture.SYSTEM, "fixture.scale"))
    private val heart = SyntheticPeripheral(Profile.HEART, ReadScope(lease, Capture.SYSTEM, "fixture.heart"))
    private val renewed = SyntheticPeripheral(Profile.WEIGHT, scale.registration.copy(lease = lease.copy(epoch = 3)))
    private val registered = listOf(scale, heart, renewed)
    private val proof = ForegroundProof(true,true,true,true)
    private var clock = 0L
    private val stamp = Instant.parse("2026-12-27T00:00:00Z")
    private val frame = hex("00 b132")
    private fun update(serial:Long, peer:SyntheticPeripheral=scale, p:ForegroundProof=proof) =
        BleObservation(serial, Signals(peer.registration, peer.registration.lease.space, ble=true,
            enabled=true, scan=true, connect=true, foreground=true, adapterEnabled=true), p)

    private class ProbePort: FixtureBlePort {
        val opened = mutableListOf<SyntheticPeripheral>()
        val released = mutableListOf<Pair<SyntheticPeripheral,Stage>>()
        var failRelease = false
        override fun acquire(device:SyntheticPeripheral, initial:Signals, elapsed:()->Long):SyntheticBle {
            opened += device
            return SyntheticBle(device,initial,elapsed)
        }
        override fun release(device:SyntheticPeripheral, reason:Stage) {
            released += device to reason
            if (failRelease) error("synthetic cleanup failed")
        }
    }
    private val port = ProbePort()
    private fun owner(initial:BleObservation=update(1), adapter:FixtureBlePort=port) =
        ProcessBleOwner(registered,initial,{clock},adapter)

    private fun subscribe(o:ProcessBleOwner, peer:SyntheticPeripheral=scale):ProcessBleOwner.Handle {
        val handle = requireNotNull(o.discoverByUser(peer))
        assertTrue(o.selectByUser(handle,peer))
        assertTrue(o.pairByUser(handle))
        assertTrue(o.systemBond(handle,peer,true))
        assertTrue(o.bindSelfByUser(handle,peer.registration))
        assertTrue(o.authorizeOnceByUser(handle))
        assertTrue(o.services(handle,peer,true,peer.profile.service,peer.profile.characteristic,peer.profile.notify))
        return handle
    }
    private fun receive(o:ProcessBleOwner, handle:ProcessBleOwner.Handle, peer:SyntheticPeripheral=scale,
                        data:ByteArray=frame) =
        o.receive(handle,peer,peer.profile.characteristic,1,data,stamp)

    @Test fun exactlyOneSessionAcrossSourcesAndLateCallbacksCannotAffectNewOwner() {
        owner().use { o ->
            val old = subscribe(o)
            assertEquals(Delivery.REVIEW,receive(o,old))
            assertNotNull(o.preview(old))
            assertNull(o.discoverByUser(heart))
            assertTrue(o.publish(update(2,heart)))
            assertNull(o.preview(old));assertNull(o.rawCopy(old))
            assertEquals(listOf(scale to Stage.REVOKED),port.released)
            val current = subscribe(o,heart)
            o.cancel(old)
            assertFalse(o.encryptionChanged(old,false))
            assertEquals(Delivery.IGNORED,receive(o,old))
            assertEquals(Delivery.REVIEW,receive(o,current,heart,hex("00 48")))
            assertEquals(2,port.opened.size)
        }
        assertEquals(listOf(scale to Stage.REVOKED,heart to Stage.REVOKED),port.released)
    }

    @Test fun allFourTrustedForegroundSignalsAreRequiredAndLossClearsReview() {
        val absent = listOf(proof.copy(lifecycleResumed=false),proof.copy(topResumed=false),
            proof.copy(focusCallback=false),proof.copy(windowFocused=false))
        for(p in absent){
            val local = ProbePort()
            owner(update(1,p=p),local).use { o -> assertNull(o.discoverByUser(scale));assertTrue(local.opened.isEmpty()) }
            val live = ProbePort()
            owner(adapter=live).use { o ->
                val h=subscribe(o)
                assertEquals(Delivery.REVIEW,receive(o,h))
                assertTrue(o.publish(update(2,p=p)))
                assertNull(o.rawCopy(h));assertNull(o.preview(h));assertNull(o.discoverByUser(scale))
                assertTrue(o.publish(update(3)))
                assertNull(o.preview(h))
                assertNotNull(o.discoverByUser(scale)) // fresh explicit gesture only
            }
            assertEquals(2,live.released.size)
        }
    }

    @Test fun sameSerialIsIdempotentOnlyForExactObservationGapAndRollbackFailClosed() {
        owner().use { o ->
            val h=subscribe(o)
            assertTrue(o.publish(update(1)))
            assertEquals(Delivery.REVIEW,receive(o,h))
            assertFalse(o.publish(update(1,p=proof.copy(topResumed=false))))
            assertNull(o.preview(h));assertFalse(o.publish(update(2)))
            assertNull(o.discoverByUser(scale))
        }
        val local=ProbePort()
        owner(adapter=local).use { o ->
            val h=subscribe(o)
            assertFalse(o.publish(update(3))) // event 2 could have contained revocation
            assertNull(o.rawCopy(h));assertFalse(o.publish(update(2)))
            assertNull(o.discoverByUser(scale));assertEquals(1,local.released.size)
        }
    }

    @Test fun newNativeLeaseDoesNotAllowRetiredEpochToReturn() {
        owner().use { o ->
            val old=subscribe(o)
            val gone=update(2).let { it.copy(signals=it.signals.copy(scope=null,ownerSpace=null)) }
            assertTrue(o.publish(gone));assertNull(o.preview(old))
            assertTrue(o.publish(update(3,renewed)))
            val current=subscribe(o,renewed)
            assertEquals(Delivery.IGNORED,receive(o,old))
            assertEquals(Delivery.REVIEW,receive(o,current,renewed))
            assertFalse(o.publish(update(4,scale))) // stale old epoch cannot be reused
            assertNull(o.rawCopy(current));assertNull(o.discoverByUser(scale))
        }
    }

    @Test fun counterfeitUnregisteredAndOtherOwnerTicketsNeverAcquire() {
        val fake=SyntheticPeripheral(Profile.WEIGHT,scale.registration)
        owner().use { o ->
            assertNull(o.discoverByUser(fake));assertTrue(port.opened.isEmpty())
            val h=subscribe(o)
            val otherPort=ProbePort()
            owner(adapter=otherPort).use { second ->
                val other=subscribe(second)
                assertEquals(Delivery.IGNORED,receive(o,other))
                assertFalse(o.selectByUser(other,scale))
                assertEquals(Delivery.IGNORED,receive(second,h))
                assertEquals(Delivery.REVIEW,receive(o,h))
            }
        }
        assertTrue(runCatching {ProcessBleOwner(listOf(scale,fake),update(1),{clock})}.isFailure)
    }

    @Test fun noProviderPortAcquireForPermissionOrSourceOwnerMismatch() {
        val obs=update(1)
        for(signals in listOf(obs.signals.copy(scan=false),obs.signals.copy(connect=false),
             obs.signals.copy(hcPathSelected=true),obs.signals.copy(ownerSpace="other"),
             obs.signals.copy(scope=scale.registration.copy(capture=Capture.MANUAL)))){
            val adapter=ProbePort()
            owner(obs.copy(signals=signals),adapter).use { o ->
                assertNull(o.discoverByUser(scale));assertTrue(adapter.opened.isEmpty())
            }
        }
    }

    @Test fun timeoutAndReleaseFailureBlockReusedHandleAndNeverAutoreconnect() {
        owner().use { o ->
            val first=subscribe(o)
            assertEquals(Delivery.REVIEW,receive(o,first))
            clock=90_000
            assertNull(o.preview(first));assertNull(o.rawCopy(first))
            assertEquals(listOf(scale to Stage.TIMED_OUT),port.released)
            val second=subscribe(o)
            port.failRelease=true
            o.cancel(second)
            assertEquals(2,port.released.size)
            assertNull(o.discoverByUser(scale))
            assertFalse(o.publish(update(2)))
        }
    }

    @Test fun concurrentGesturesChooseOneHandleAndReleaseExactlyOnce() {
        owner().use { o ->
            val pool=Executors.newFixedThreadPool(2)
            try {
                val ready=CountDownLatch(2);val start=CountDownLatch(1)
                val tasks=(1..2).map {pool.submit<ProcessBleOwner.Handle?> {
                    ready.countDown();check(start.await(3,TimeUnit.SECONDS))
                    o.discoverByUser(scale)
                }}
                assertTrue(ready.await(3,TimeUnit.SECONDS));start.countDown()
                val result=tasks.map {it.get(3,TimeUnit.SECONDS)}
                assertEquals(1,result.count{it!=null});assertEquals(1,port.opened.size)
                val h=result.filterNotNull().single()
                o.cancel(h);o.cancel(h);o.close()
                assertEquals(1,port.released.size)
            } finally {pool.shutdownNow()}
        }
    }
    @Test fun processClockRollbackBetweenExplicitOperationsCannotAcquireAgain() {
        clock=1000
        owner().use { o ->
            val first=subscribe(o)
            o.cancel(first)
            assertEquals(1,port.opened.size)
            clock=999
            assertNull(o.discoverByUser(scale))
            assertEquals(1,port.opened.size)
            clock=1001
            assertNull(o.discoverByUser(scale)) // a broken monotonic source needs a fresh authority
        }
        val local=ProbePort()
        clock=-1
        owner(adapter=local).use { o ->
            assertNull(o.discoverByUser(scale))
            assertTrue(local.opened.isEmpty())
        }
    }

}
