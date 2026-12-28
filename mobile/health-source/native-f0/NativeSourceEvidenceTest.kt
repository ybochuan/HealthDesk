package org.healthdesk.preview

import kotlinx.coroutines.runBlocking
import org.healthdesk.contract.LeaseArbiter
import org.healthdesk.contract.SleepMoment
import org.healthdesk.source.Body
import org.healthdesk.source.SourceMomentV1
import org.healthdesk.source.TimeEvidenceKindV1
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import java.io.File
import java.time.Instant
import java.time.LocalDate

/** F0's contract uses synthesized SELECT output and actual frozen decoder/fence. No authorization is created. */
class NativeSourceEvidenceTest {
    private val at=Instant.parse("2026-11-01T06:00:00Z")
    private val fixtureRows by lazy {
        File(System.getProperty("f0.sql.witness")).readLines().map(::JSONObject).associateBy { it.getString("case") }
    }
    private fun JSONObject.nullableText(k:String)=if(isNull(k)) null else getString(k)
    private fun JSONObject.nullableVersion(k:String)=if(isNull(k)) null else getLong(k)

    private class SyntheticLease {
        val authority=LeaseArbiter<String>{0L}
        val ticket=authority.begin("fixture-space",false).also { check(authority.approve(it) && authority.deliver(it)) }
        val lease=object:MemberGate.ExperimentLease() {
            override fun live()=authority.active(ticket)
            override fun <T> commit(work:()->T)=authority.commit(ticket,{true},work)
        }
        fun capture(key:HcLocalKey, read:()->HcLocalFact):CurrentSourceEvidence {
            var result:CurrentSourceEvidence?=null
            runBlocking {
                withCurrentSourceEvidence(lease,{}, { check(lease.live()) },key,read) {
                    check(result==null);result=it
                }
            }
            return checkNotNull(result)
        }
    }
    private fun key(row:JSONObject)=HcLocalKey.Record(
        HcKind.valueOf(row.getString("kind")),row.getString("origin"),row.getString("record"))
    private fun native(row:JSONObject, key:HcLocalKey.Record):HcLocalFact {
        val head=if(row.isNull("head")) null else row.getJSONObject("head").let {
            HcCurrentSdkHead(it.getString("raw"),it.nullableVersion("revision"),it.nullableText("client"))
        }
        return decodeSdkHead(key,head,Instant.parse(row.getString("from")),Instant.parse(row.getString("until")))
    }
    private fun mapped(name:String):CurrentSourceEvidence {
        val row=fixtureRows.getValue(name)
        val key=key(row)
        return SyntheticLease().capture(key){native(row,key)}
    }

    private inline fun <reified T:CurrentSourceEvidence> expected(name:String):T {
        val result=mapped(name)
        assertTrue(name+" expected "+T::class.java.simpleName,result is T)
        return result as T
    }
    @Test fun exactCurrentWeightFromRealSelectKeepsRawUnitIdentityAndTime() {
        val f=expected<CurrentSourceEvidence.Weight>("active")
        assertEquals("61000.0",f.rawGrams)
        assertEquals("g",f.unit)
        assertEquals("o",f.identity.origin);assertEquals("id",f.identity.recordId)
        assertEquals("client",f.identity.clientId);assertEquals(2L,f.identity.revision)
        assertEquals(at,f.time.utc);assertEquals(28800,f.time.originalOffsetSeconds)
        assertNull(f.time.originalZoneId);assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,f.time.kind)
        assertFalse((f as Any) is Body)
        assertFalse(f.toString().contains("61000.0"))
        assertFalse(f.toString().contains(at.toString()))
    }
    @Test fun actualNativeComparableRevisionIsNotReinventedOrClampedForWire() {
        val nullVersion=expected<CurrentSourceEvidence.Weight>("native-unknown-revision")
        assertEquals("client",nullVersion.identity.clientId);assertNull(nullVersion.identity.revision)
        val noClient=expected<CurrentSourceEvidence.Weight>("native-no-client")
        assertNull(noClient.identity.clientId);assertNull(noClient.identity.revision)
        val large=expected<CurrentSourceEvidence.Weight>("native-long-version")
        assertEquals(9007199254740992L,large.identity.revision)
        val id=expected<CurrentSourceEvidence.Weight>("native-long-id")
        assertEquals("x".repeat(97),id.identity.recordId)
    }
    @Test fun retainedHistoryTombstoneAndInvalidCurrentSelectionCannotBecomeEvidence() {
        for (name in listOf("retained-not-current","review-only","same-source-tombstone","partial-baseline",
            "stale-cursor","wrong-source","wrong-origin","wrong-record","deleted-head")) {
            assertSame(name,CurrentSourceEvidence.NotCurrent,mapped(name))
            assertTrue(fixtureRows.getValue(name).isNull("head"))
        }
    }
    @Test fun unrelatedTombstoneAndHigherReviewCannotReplaceAdmittedHead() {
        for(name in listOf("other-source-tombstone","higher-review-does-not-replace-head")) {
            val a=expected<CurrentSourceEvidence.Weight>(name)
            assertEquals("61000.0",a.rawGrams)
            assertEquals(2L,a.identity.revision)
        }
    }
    @Test fun decodeScopeClippingStillWinsEvenWhenNativeSqlSelectedAHead() {
        for(name in listOf("point-at-exclusive-until","sleep-end-crosses-until")) {
            assertFalse(fixtureRows.getValue(name).isNull("head"))
            assertSame(name,CurrentSourceEvidence.NotCurrent,mapped(name))
        }
    }
    @Test fun unrepresentableNativeClockOrMalformedRawRemainNonValueReview() {
        for(name in listOf("raw-metadata-invalid","native-offset-outside-v1","native-subms-outside-v1","sleep-empty-interval")) {
            assertFalse(fixtureRows.getValue(name).isNull("head"))
            assertSame(name,CurrentSourceEvidence.NeedsReview,mapped(name))
        }
    }
    @Test fun sleepSelectedByNativeSqlPreservesEndpointsOnlyAndNoInventedStageOrZone() {
        val s=expected<CurrentSourceEvidence.Sleep>("sleep-end-equals-until")
        assertEquals("o",s.identity.origin);assertEquals("id",s.identity.recordId);assertEquals(2L,s.identity.revision)
        assertEquals(TimeEvidenceKindV1.UTC_ONLY,s.interval.start.kind)
        assertEquals(at,s.interval.start.utc);assertNull(s.interval.start.originalOffsetSeconds)
        assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,s.interval.end.kind)
        assertEquals(Instant.parse("2026-11-01T07:00:00Z"),s.interval.end.utc)
        assertEquals(28800,s.interval.end.originalOffsetSeconds)
        assertNull(s.interval.end.originalZoneId)
        assertFalse(s.javaClass.declaredFields.any{it.name.contains("stage",true)})
        assertFalse((s as Any) is Body)
    }
    @Test fun mismatchedCurrentKeyNeverReleasesValues() {
        val row=fixtureRows.getValue("active")
        val k=key(row)
        val f=native(row,k)
        val s=SyntheticLease()
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(HcLocalKey.Record(HcKind.WEIGHT,"wrong",k.id)){f})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(HcLocalKey.Record(HcKind.WEIGHT,k.origin,"wrong")){f})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(HcLocalKey.Record(HcKind.SLEEP,k.origin,k.id)){f})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(HcLocalKey.Day(LocalDate.parse("2026-11-01"))){f})
    }
    @Test fun actualHcSummaryCannotClaimFabricatedIanaOrUnboundComparableRevision() {
        val k=HcLocalKey.Record(HcKind.WEIGHT,"o","id")
        val s=SyntheticLease()
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(k) {
            HcLocalFact.Weight(HcLocalFact.Identity("o","id","client",2),"61000.0",SleepMoment(at,480,"Asia/Shanghai"))
        })
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(k) {
            HcLocalFact.Weight(HcLocalFact.Identity("o","id",null,2),"61000.0",SleepMoment(at,480,null))
        })
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(k) {
            HcLocalFact.Weight(HcLocalFact.Identity("o","id","client",2),"61000.0",SleepMoment(at,null,null))
        })
    }
    @Test fun stepsRemainDistinctStatusesWithoutCountsOrTombstones() {
        val k=HcLocalKey.Day(LocalDate.parse("2026-11-01"))
        val s=SyntheticLease()
        assertSame(CurrentSourceEvidence.NoRecord,s.capture(k){classifyClosedSdkDay(true,false,null)})
        assertSame(CurrentSourceEvidence.AggregateGap,s.capture(k){classifyClosedSdkDay(true,true,null)})
        assertSame(CurrentSourceEvidence.SourcesIncomplete,s.capture(k){classifyClosedSdkDay(false,false,"source-incomplete")})
        assertSame(CurrentSourceEvidence.SourcesIncomplete,s.capture(k){classifyClosedSdkDay(false,false,"source-proof")})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(k){classifyClosedSdkDay(false,false,null)})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(k){classifyClosedSdkDay(true,true,"source-incomplete")})
        val clipped=sdkStepIndex(at.minusSeconds(3600),at.plusSeconds(1800),at,at.plusSeconds(3600),at.plusSeconds(3600))!!
        assertFalse(clipped.keepRaw)
        assertSame(CurrentSourceEvidence.AggregateGap,s.capture(k){classifyClosedSdkDay(true,clipped.start<clipped.end,null)})
        assertSame(CurrentSourceEvidence.NeedsReview,s.capture(HcLocalKey.Record(HcKind.WEIGHT,"o","id")){HcLocalFact.NoRecord})
    }
    @Test fun realLeaseFenceRejectsLossAfterReadAndSecondPermissionProbe() {
        for(point in listOf("before","after-read","second-probe","scope-changed")) {
            val fixture=SyntheticLease();val row=fixtureRows.getValue("active");val k=key(row)
            var probe=0;var reads=0;var delivered=0;var live=point!="before";var scope=true
            val result=runCatching { runBlocking {
                withCurrentSourceEvidence(fixture.lease,{
                    probe++
                    if(point=="second-probe"&&probe==2)live=false
                    if(point=="scope-changed"&&probe==2)scope=false
                    check(live)
                },{check(scope&&fixture.lease.live())},k,{
                    reads++
                    native(row,k).also{ if(point=="after-read")fixture.authority.revoke(fixture.ticket) }
                }){delivered++}
            } }
            assertTrue(point,result.isFailure);assertEquals(point,0,delivered)
            assertEquals(point,if(point=="before")0 else 1,reads)
        }
    }
    @Test fun scopeIsRecheckedAfterMappingBeforeConsumer() {
        val fixture=SyntheticLease();val row=fixtureRows.getValue("active");val k=key(row)
        var checks=0;var reads=0;var delivered=0
        val result=runCatching {
            runBlocking {
                withCurrentSourceEvidence(fixture.lease,{},{
                    checks++
                    check(checks<4)
                },k,{reads++;native(row,k)}){delivered++}
            }
        }
        assertTrue("final synchronous scope fence must reject publication",result.isFailure)
        assertEquals(4,checks);assertEquals(1,reads);assertEquals(0,delivered)
    }
    @Test fun actualFenceConsumesOneNativeObservationOnlyDuringAuthorizedCallback() {
        val fixture=SyntheticLease();val row=fixtureRows.getValue("active");val k=key(row)
        var probe=0;var reads=0;var delivered=0
        runBlocking {
            withCurrentSourceEvidence(fixture.lease,{probe++},{check(fixture.lease.live())},k,{
                reads++;native(row,k)
            }) { f ->
                assertTrue(f is CurrentSourceEvidence.Weight)
                assertTrue(fixture.lease.live());delivered++
            }
        }
        assertEquals(2,probe);assertEquals(1,reads);assertEquals(1,delivered)
    }
}
