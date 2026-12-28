package org.healthdesk.preview

import java.time.Instant
import java.time.temporal.ChronoUnit
import org.junit.Assert.*
import org.junit.Test

class HcAuthorityTest {
    private val a=HcOwner("12345678-abcd-4321-8abc-abcdef123456",Slot.A,9)
    private val b=HcOwner("12345678-abcd-4321-8abc-abcdef123457",Slot.B,10)
    private var elapsed=1000L
    private var now=Instant.parse("2026-12-27T00:00:00Z")
    private var live=true
    private fun provider(device:HcDevice=HcDevice(36,0,HcAvailability.AVAILABLE,HcKind.entries.toSet())) =
        SyntheticHcProvider(device)
    private fun open(p:SyntheticHcProvider,who:HcOwner=a) =
        HcAuthority(who,p,{elapsed},{now},{live})
    private fun reject(work:()->Any?)=assertTrue(runCatching(work).isFailure)

    @Test fun unavailableUpdateRequiredAndPartialFeatureAlwaysExplicit() {
        for((status,expected) in listOf(HcAvailability.UNAVAILABLE to HcAccess.UNAVAILABLE,
            HcAvailability.UPDATE_REQUIRED to HcAccess.UPDATE_REQUIRED)) {
            val p=provider(HcDevice(36,10,status,HcKind.entries.toSet()))
            val h=open(p)
            assertTrue(h.inspect(a).types.values.all { it==expected })
            reject { h.begin(a,HcKind.WEIGHT) }
            assertEquals(0,p.decisions)
        }
        val limited=provider(HcDevice(36,3,HcAvailability.AVAILABLE,setOf(HcKind.WEIGHT)))
        val h=open(limited)
        val info=h.inspect(a)
        assertEquals(3,info.extension)
        assertEquals(HcAccess.NEEDS_PERMISSION,info.types[HcKind.WEIGHT])
        assertEquals(HcAccess.UNSUPPORTED,info.types[HcKind.SLEEP])
        assertEquals(HcAccess.UNSUPPORTED,info.types[HcKind.STEPS])
        reject { h.begin(a,HcKind.SLEEP) }
        assertEquals(0,limited.decisions)
        val old=provider(HcDevice(35,10,HcAvailability.AVAILABLE,HcKind.entries.toSet()))
        assertTrue(open(old).inspect(a).types.values.all { it==HcAccess.UNAVAILABLE })
    }

    @Test fun caregiverNeverProbesOrMakesPermissionDecision() {
        val p=provider()
        val h=open(p,b)
        assertTrue(h.inspect(b).types.values.all { it==HcAccess.FORBIDDEN })
        reject { h.begin(b,HcKind.WEIGHT) }
        reject { h.revoke(b,HcKind.SLEEP) }
        assertEquals(0,p.probes)
        assertEquals(0,p.decisions)
        val aProvider=provider()
        val aSession=open(aProvider)
        val requestA=aSession.begin(a,HcKind.WEIGHT)
        reject { h.cancel(b,requestA) }
        reject { h.resolve(b,requestA,true) }
        val permitA=checkNotNull(aSession.resolve(a,requestA,true))
        reject { h.window(b,permitA,now.minusSeconds(1),now) }
        assertEquals(0,p.permissionChecks)
        assertEquals(0,p.revocations)
        assertEquals(0,p.capabilityChanges)
    }

    @Test fun perTypeGrantCancellationDenialAndRequestExpiry() {
        val p=provider(); val h=open(p)
        val cancel=h.begin(a,HcKind.WEIGHT)
        h.cancel(a,cancel)
        reject { h.resolve(a,cancel,true) }
        assertEquals(0,p.decisions)
        val denied=h.begin(a,HcKind.SLEEP)
        assertNull(h.resolve(a,denied,false))
        assertEquals(HcAccess.DENIED,h.inspect(a).types[HcKind.SLEEP])
        assertEquals(HcAccess.NEEDS_PERMISSION,h.inspect(a).types[HcKind.WEIGHT])
        val grant=h.begin(a,HcKind.WEIGHT)
        val permit=checkNotNull(h.resolve(a,grant,true))
        reject { h.resolve(a,grant,true) }
        val view=h.inspect(a)
        assertEquals(HcAccess.READY,view.types[HcKind.WEIGHT])
        assertEquals(HcAccess.DENIED,view.types[HcKind.SLEEP])
        assertEquals(HcAccess.NEEDS_PERMISSION,view.types[HcKind.STEPS])
        assertEquals(HcKind.WEIGHT,permit.kind)
        val expired=h.begin(a,HcKind.STEPS)
        elapsed+=60000
        reject { h.resolve(a,expired,true) }
        assertEquals(HcAccess.NEEDS_PERMISSION,h.inspect(a).types[HcKind.STEPS])
    }

    @Test fun permissionRevocationAndProviderGenerationCannotTransferOldPermit() {
        val p=provider(); val h=open(p)
        val permit=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        val from=now.minus(1,ChronoUnit.DAYS)
        assertEquals(from,h.window(a,permit,from,now).effectiveFrom)
        reject { h.window(b,permit,from,now) }
        p.revoke(HcKind.WEIGHT) // external provider generation changed in the synthetic adapter
        assertEquals(HcAccess.REVOKED,h.inspect(a).types[HcKind.WEIGHT])
        reject { h.window(a,permit,from,now) }
        val fresh=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        reject { h.window(a,permit,from,now) }
        assertEquals(from,h.window(a,fresh,from,now).effectiveFrom)
        h.revoke(a,HcKind.WEIGHT)
        reject { h.window(a,fresh,from,now) }
        live=false
        reject { h.inspect(a) }
        reject { h.begin(a,HcKind.WEIGHT) }
    }

    @Test fun changedOwnerSessionAndCloseNeverAdoptStoredProviderPermission() {
        val p=provider(); val h=open(p)
        val old=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        h.close()
        reject { h.inspect(a) }
        val renewed=a.copy(epoch=11)
        val next=open(p,renewed)
        assertEquals(HcAccess.NEEDS_PERMISSION,next.inspect(renewed).types[HcKind.WEIGHT])
        reject { next.window(renewed,old,now.minusSeconds(1),now) }
        val fresh=checkNotNull(next.resolve(renewed,next.begin(renewed,HcKind.WEIGHT),true))
        assertEquals(HcAccess.READY,next.inspect(renewed).types[HcKind.WEIGHT])
        reject { next.window(a,fresh,now.minusSeconds(1),now) }
    }

    @Test fun providerRevokedDuringClockCannotReturnOldWindow() {
        val p=provider()
        var interrupt=false
        val h=HcAuthority(a,p,{elapsed},{
            if(interrupt) p.revoke(HcKind.WEIGHT)
            now
        },{live})
        val permit=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        interrupt=true
        reject { h.window(a,permit,now.minusSeconds(1),now) }
        assertEquals(HcAccess.REVOKED,h.inspect(a).types[HcKind.WEIGHT])
    }

    @Test fun providerChangedBeforeDecisionCannotReauthorizeStaleRequest() {
        val p=provider()
        val h=HcAuthority(a,p,{elapsed},{ p.revoke(HcKind.WEIGHT);now },{live})
        reject { h.resolve(a,h.begin(a,HcKind.WEIGHT),true) }
        assertEquals(0,p.decisions)
        assertEquals(HcAccess.REVOKED,h.inspect(a).types[HcKind.WEIGHT])
    }

    @Test fun providerRevokedImmediatelyAfterDecisionCannotPublishPermit() {
        val p=provider()
        val racing=object:HcProvider by p {
            override fun decide(kind:HcKind,approved:Boolean,now:Instant,
                expectedDevice:HcDevice,expectedGeneration:Long):HcPermission {
                val original=p.decide(kind,approved,now,expectedDevice,expectedGeneration)
                p.revoke(kind)
                return original
            }
        }
        val h=HcAuthority(a,racing,{elapsed},{now},{live})
        reject { h.resolve(a,h.begin(a,HcKind.WEIGHT),true) }
        assertEquals(HcAccess.REVOKED,h.inspect(a).types[HcKind.WEIGHT])
    }

    @Test fun providerRevokedAtDeliveryFenceCannotPublishOldReadyProjection() {
        val p=provider()
        var interrupt=false
        var fences=0
        val h=HcAuthority(a,p,{elapsed},{now},{
            if(interrupt && ++fences==2) p.revoke(HcKind.WEIGHT)
            live
        })
        checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        interrupt=true
        reject { h.inspect(a) }
        interrupt=false
        assertEquals(HcAccess.REVOKED,h.inspect(a).types[HcKind.WEIGHT])
    }

    @Test fun regrantKeepsFirstAuthorizationHistoryFloorAndOtherTypeOwnFloor() {
        val p=provider()
        val h=open(p)
        val first=now
        checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        now=now.plus(5,ChronoUnit.DAYS)
        h.revoke(a,HcKind.WEIGHT)
        val regranted=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        val steps=checkNotNull(h.resolve(a,h.begin(a,HcKind.STEPS),true))
        val early=first.minus(40,ChronoUnit.DAYS)
        assertEquals(first.minus(30,ChronoUnit.DAYS),h.window(a,regranted,early,now).effectiveFrom)
        assertEquals(now.minus(30,ChronoUnit.DAYS),h.window(a,steps,early,now).effectiveFrom)
    }
    @Test fun requestedWindowReportsMissingHistoryWithoutImplicitExpansion() {
        val p=provider(); val h=open(p)
        val permit=checkNotNull(h.resolve(a,h.begin(a,HcKind.WEIGHT),true))
        val first=now
        now=now.plus(5,ChronoUnit.DAYS)
        val early=first.minus(45,ChronoUnit.DAYS)
        val plan=h.window(a,permit,early,now)
        assertEquals(early,plan.requestedFrom)
        assertEquals(first.minus(30,ChronoUnit.DAYS),plan.effectiveFrom)
        assertEquals(now,plan.until)
        assertTrue(plan.historyGap)
        val allMissing=h.window(a,permit,early,first.minus(31,ChronoUnit.DAYS))
        assertNull(allMissing.effectiveFrom)
        assertTrue(allMissing.historyGap)
        reject { h.window(a,permit,now,now) }
        reject { h.window(a,permit,now.minusSeconds(1),now.plusSeconds(1)) }
    }
}
