package org.healthdesk.ble

import org.junit.Assert.*
import org.junit.Test
import java.util.UUID

class GattIngressTest {
    // Equal by value but never interchangeable registrations.
    private data class Ref(val id: Int = 1)
    private val p = Ref(); private val c = Ref(); private val s = Ref(); private val h = Ref()
    private var active = true
    private val releases = mutableListOf<Ref>()
    private fun fresh(profile: Profile = Profile.WEIGHT, live: () -> Boolean = { active },
        cleanup: (Ref) -> Unit = { releases.add(it) }) =
        GattIngress<Ref, Ref, Ref, Ref>(p, profile, live, cleanup)
    private val weight = byteArrayOf(0, 1, 0)
    private fun GattIngress<Ref, Ref, Ref, Ref>.arm(profile: Profile = Profile.WEIGHT) {
        assertTrue(takeReturnedClient(p, c)); connectedOriginal(p,c); discovered(p,c,true)
        assertTrue(bindAfterVerifiedSubscription(p, c, s, h, sigUuid(profile.service),
            sigUuid(profile.characteristic), profile.notify, !profile.notify))
    }

    @Test fun standardUuidNamespace() { assertEquals(UUID.fromString("0000181d-0000-1000-8000-00805f9b34fb"),sigUuid(0x181d)) }
    @Test fun fourFrozenFinalProfilesUseExistingDecoder() {
        val cases = listOf(Profile.WEIGHT to weight, Profile.PRESSURE to byteArrayOf(0,120,0,80,0,93,0),
            Profile.HEART to byteArrayOf(0,72), Profile.TEMPERATURE to byteArrayOf(0,37,0,0,0))
        for ((profile, bytes) in cases) {
            val g = fresh(profile); g.arm(profile)
            assertEquals(Packet.FORMAT_VALID, g.notification(p,c,s,h,bytes))
            assertEquals(Packet.MALFORMED, g.notification(p,c,s,h,byteArrayOf(0)))
            g.close()
        }
    }
    @Test fun sameValueIsNotTheSamePeerClientServiceOrCharacteristic() {
        val g = fresh(); g.arm()
        for (slot in 0..3) {
            val a = arrayOf(p,c,s,h); a[slot] = Ref()
            assertEquals(Packet.IGNORED, g.notification(a[0],a[1],a[2],a[3],weight))
        }
        assertEquals(Packet.FORMAT_VALID, g.notification(p,c,s,h,weight))
    }
    @Test fun onlyOneChosenClientAndOneImmutableSubscription() {
        val g = fresh()
        assertFalse(g.takeReturnedClient(Ref(), c))
        g.arm()
        assertFalse(g.takeReturnedClient(p,Ref()))
        assertFalse(g.bindAfterVerifiedSubscription(p,c,Ref(),Ref(),sigUuid(0x181d),sigUuid(0x2a9d),false,true))
        assertEquals(Packet.FORMAT_VALID,g.notification(p,c,s,h,weight))
    }
    @Test fun notBoundOrWrongUuidOrPropertyNeverDecodes() {
        val g = fresh(); assertTrue(g.takeReturnedClient(p,c))
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
        g.connectedOriginal(p,c); g.discovered(p,c,true)
        assertFalse(g.bindAfterVerifiedSubscription(p,c,s,h,UUID(0,0),sigUuid(0x2a9d),false,true))
        assertFalse(g.bindAfterVerifiedSubscription(p,c,s,h,sigUuid(0x181d),sigUuid(0x2a9c),false,true))
        assertFalse(g.bindAfterVerifiedSubscription(p,c,s,h,sigUuid(0x181d),sigUuid(0x2a9d),true,false))
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
    }
    @Test fun revocationDisposesOriginalOnlyOnceAndDoesNotAutoRevive() {
        val g = fresh(); g.arm(); active=false
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
        active=true; assertFalse(g.takeReturnedClient(p,Ref()))
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
        g.close(); assertEquals(1,releases.size); assertSame(c,releases.single())
    }
    @Test fun staleCallbacksCannotRetireFreshClientEvenForSamePeer() {
        val old = fresh(); old.arm(); old.close()
        val newer = fresh(); val c2 = Ref(); assertTrue(newer.takeReturnedClient(p,c2))
        newer.invalidateOriginal(p,c); newer.connectedOriginal(p,c2); newer.discovered(p,c2,true)
        assertTrue(newer.bindAfterVerifiedSubscription(p,c2,s,h,sigUuid(0x181d),sigUuid(0x2a9d),false,true))
        assertEquals(Packet.IGNORED,old.notification(p,c2,s,h,weight))
        assertEquals(Packet.FORMAT_VALID,newer.notification(p,c2,s,h,weight))
        newer.invalidateOriginal(p,c2); newer.invalidateOriginal(p,c2)
        assertEquals(2,releases.size); assertSame(c2,releases.last())
    }
    @Test fun failureBeforeGattReturnPoisonsAttemptWithoutDisposingUnknownClient() {
        val g = fresh(); g.invalidateOriginal(Ref(),Ref()); g.invalidateOriginal(p,c)
        assertFalse(g.takeReturnedClient(p,c)); assertTrue(releases.isEmpty())
    }
    @Test fun cleanupFailureIsTerminalAndNotReportedAsSuccess() {
        var count=0; val g = fresh(cleanup={ count++; throw SecurityException() }); g.arm()
        g.close(); g.close(); assertEquals(1,count); assertEquals(Shutdown.FAILED,g.shutdown)
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
    }
    @Test fun revocationDuringValidationDiscardsResult() {
        var reads=0; val g = fresh(live={ ++reads < 4 }); g.arm()
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight)); assertEquals(1,releases.size)
    }
    @Test fun closeDuringCallbackDropsResultWithoutWaitingForCallback() {
        val n = java.util.concurrent.atomic.AtomicInteger()
        val checking = java.util.concurrent.CountDownLatch(1)
        val resume = java.util.concurrent.CountDownLatch(1)
        val result = java.util.concurrent.atomic.AtomicReference<Packet>()
        val g = fresh(live={
            if (n.incrementAndGet() == 4) {
                checking.countDown()
                check(resume.await(3,java.util.concurrent.TimeUnit.SECONDS))
            }
            true
        }); g.arm()
        val worker = kotlin.concurrent.thread { result.set(g.notification(p,c,s,h,weight)) }
        try {
            assertTrue(checking.await(3,java.util.concurrent.TimeUnit.SECONDS))
            g.close()
        } finally { resume.countDown(); worker.join(3500) }
        assertFalse(worker.isAlive); assertEquals(Packet.IGNORED,result.get()); assertSame(c,releases.single())
    }
    @Test fun missingConnectionOrRepeatedDiscoveryPoisonsGrant() {
        val noLink=fresh(); assertTrue(noLink.takeReturnedClient(p,c))
        noLink.discovered(p,c,true); assertEquals(Shutdown.CLOSED,noLink.shutdown)
        val duplicate=fresh(); assertTrue(duplicate.takeReturnedClient(p,c)); duplicate.connectedOriginal(p,c)
        duplicate.discovered(p,c,true); duplicate.discovered(p,c,true); assertEquals(Shutdown.CLOSED,duplicate.shutdown)
    }
    @Test fun noContactBeforePositiveOriginalGrant() {
        active=false; val g=fresh(); assertFalse(g.takeReturnedClient(p,c)); active=true
        assertFalse(g.takeReturnedClient(p,c)); assertEquals(Shutdown.CLOSED,g.shutdown); assertTrue(releases.isEmpty())
    }
    @Test fun losingServicesRequiresNewSelectionAndClient() {
        val g = fresh(); g.arm(); g.discovered(p,c,true)
        assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight))
        assertEquals(1,releases.size)
    }
    @Test fun lookupFailureClosesAndOversizeDoesNotDecode() {
        var fail=false; val g = fresh(live={ if(fail) throw IllegalStateException() else true }); g.arm()
        assertEquals(Packet.MALFORMED,g.notification(p,c,s,h,ByteArray(513)))
        fail=true; assertEquals(Packet.IGNORED,g.notification(p,c,s,h,weight)); assertSame(c,releases.single())
    }
}
