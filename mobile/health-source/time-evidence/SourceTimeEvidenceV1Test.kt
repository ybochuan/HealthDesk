package org.healthdesk.preview

import org.healthdesk.contract.SleepMoment
import org.healthdesk.source.*
import org.json.JSONArray
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

/** Synthetic composition with real frozen decodeSdkHead. No adapter, store, grant or network. */
class SourceTimeEvidenceV1Test {
    private val at=Instant.parse("2026-11-01T06:00:00Z")
    private val from=at.minusSeconds(86400);private val until=at.plusSeconds(86400)

    @Test fun offsetOnlyPreservesOriginalOffsetWithoutInventingRegion() {
        val e=SourceMomentV1.of(at,20700,null)!!
        assertEquals(1,e.schemaVersion)
        assertEquals(at,e.utc);assertEquals(20700,e.originalOffsetSeconds)
        assertNull(e.originalZoneId);assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,e.kind)
        assertFalse((e as Any) is Body) // evidence is not a Reader/Change payload
    }
    @Test fun evidenceHasValueIdentityAndNoPublicUncheckedDataCopy() {
        val x=SourceMomentV1.of(at,28800,null)!!
        assertEquals(x,SourceMomentV1.of(at,28800,null))
        assertEquals(x.hashCode(),SourceMomentV1.of(at,28800,null)!!.hashCode())
        assertNotEquals(x,SourceMomentV1.of(at,28800,"Asia/Shanghai"))
        assertFalse(SourceMomentV1::class.java.methods.any { it.name=="copy" })
        assertFalse(SourceIntervalTimeV1::class.java.methods.any { it.name=="copy" })
        assertFalse(x.toString().contains(at.toString()))
    }
    @Test fun utcOnlyExplicitlyRetainsUnknownOffsetAndZone() {
        val x=SourceMomentV1.fromMoment(SleepMoment(at,null,null))!!
        assertEquals(TimeEvidenceKindV1.UTC_ONLY,x.kind)
        assertEquals(at,x.utc);assertNull(x.originalOffsetSeconds);assertNull(x.originalZoneId)
    }
    @Test fun zoneOnlyOrContradictoryEvidenceNeverInfersOffset() {
        assertNull(SourceMomentV1.of(at,null,"America/New_York"))
        assertNull(SourceMomentV1.of(at,28800,"America/New_York"))
        assertNull(SourceMomentV1.of(at,28800,"+08:00"))
        assertNull(SourceMomentV1.of(at,0,"localtime"))
        assertNull(SourceMomentV1.of(at,0,"not/a/zone"))
    }
    @Test fun repeatedHourTwoOriginalOffsetsArePreservedWhenSourceProvesZone() {
        val a=SourceMomentV1.of(Instant.parse("2026-11-01T05:30:00Z"),-14400,"America/New_York")!!
        val b=SourceMomentV1.of(Instant.parse("2026-11-01T06:30:00Z"),-18000,"America/New_York")!!
        assertEquals(TimeEvidenceKindV1.IANA_AND_OFFSET,a.kind)
        assertEquals("America/New_York",a.originalZoneId)
        assertEquals(-14400,a.originalOffsetSeconds);assertEquals(-18000,b.originalOffsetSeconds)
        assertNotEquals(a.utc,b.utc);assertNotEquals(a,b)
    }
    @Test fun rejectsUnrepresentableClockWithoutRoundingOrClipping() {
        assertNull(SourceMomentV1.of(at.plusNanos(1),0,null))
        assertNull(SourceMomentV1.of(at,60*841,null))
        assertNull(SourceMomentV1.of(at,-60*841,null))
        assertNull(SourceMomentV1.of(at,20701,null))
        assertNull(SourceMomentV1.of(Instant.parse("0001-01-01T00:00:00Z"),-60,null))
        assertNull(SourceMomentV1.of(Instant.parse("9999-12-31T23:59:59.999Z"),60,null))
        assertNull(SourceMomentV1.of(Instant.parse("+10000-01-01T00:00:00Z"),0,null))
        assertNull(SourceMomentV1.fromMoment(SleepMoment(at,Int.MAX_VALUE,null)))
        assertNotNull(SourceMomentV1.of(at,50400,null))
        assertNotNull(SourceMomentV1.of(at,-50400,null))
    }
    @Test fun intervalTimePreservesUnknownStartOffsetAndNeverCreatesStages() {
        val start=SleepMoment(at,null,null)
        val end=SleepMoment(at.plusSeconds(3600),-300,null)
        val r=SourceIntervalTimeV1.fromMoments(start,end)!!
        assertEquals(1,r.schemaVersion);assertEquals(TimeEvidenceKindV1.UTC_ONLY,r.start.kind)
        assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,r.end.kind)
        assertEquals(at,r.start.utc);assertEquals(at.plusSeconds(3600),r.end.utc)
        assertNull(r.start.originalOffsetSeconds);assertEquals(-18000,r.end.originalOffsetSeconds)
        assertNull(r.start.originalZoneId);assertNull(r.end.originalZoneId)
        assertFalse(SourceIntervalTimeV1::class.java.declaredFields.any { it.name.contains("stage") })
        assertFalse((r as Any) is Body)
    }
    @Test fun reversedOrUnprovedEndpointRefusesRange() {
        val a=SleepMoment(at,480,null)
        val b=SleepMoment(at.plusSeconds(3600),480,null)
        assertNull(SourceIntervalTimeV1.fromMoments(b,a))
        assertNull(SourceIntervalTimeV1.fromMoments(a,a))
        assertNull(SourceIntervalTimeV1.fromMoments(a,b.copy(zoneId="America/New_York")))
        assertNull(SourceIntervalTimeV1.fromMoments(a,b.copy(instant=b.instant.plusNanos(1))))
    }

    private fun weight(offset:Int=480):HcLocalFact {
        val row=JSONArray(listOf("writer","sdk-id",2,"61000.0","g",1,at.toString(),offset,null,false,"WEIGHT"))
        val head=HcCurrentSdkHead(JSONArray(listOf(row.toString(),listOf("sdk-id","writer","c",2,
            at.toString(),0,null),listOf(61000.0.toRawBits().toString(),offset*60))).toString(),2,"c")
        return decodeSdkHead(HcLocalKey.Record(HcKind.WEIGHT,"writer","sdk-id"),head,from,until)
    }
    @Test fun actualM5WeightEvidenceMapsOnlyClockAndDoesNotInventWireShape() {
        val f=weight() as HcLocalFact.Weight
        val time=SourceMomentV1.fromMoment(f.time)!!
        assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,time.kind)
        assertEquals(f.time.instant,time.utc);assertEquals(28800,time.originalOffsetSeconds)
        assertNull(time.originalZoneId)
        assertEquals("61000.0",f.grams)
        assertEquals("sdk-id",f.identity.recordId);assertEquals("writer",f.identity.origin)
        assertEquals("c",f.identity.clientId);assertEquals(2L,f.identity.revision)
    }
    @Test fun realM5LocalAcceptanceDoesNotBroadenEvidenceV1Bounds() {
        val f=weight(900) as HcLocalFact.Weight
        assertEquals(900,f.time.offsetMinutes)
        assertNull(SourceMomentV1.fromMoment(f.time))
    }
    @Test fun actualM5SleepEvidenceMapsOffsetOnlyAndUtcOnlyEndpoints() {
        val end=at.plusSeconds(3600)
        val row=JSONArray(listOf("SLEEP","writer","night",2,listOf(at.toString(),null,null),
            listOf(end.toString(),480,null),listOf(listOf("light",at.toString(),end.toString())),false,false))
        val head=HcCurrentSdkHead(JSONArray(listOf(row.toString(),listOf("night","writer","c",2,at.toString(),0,null),
            listOf(null,28800,listOf(4)))).toString(),2,"c")
        val f=decodeSdkHead(HcLocalKey.Record(HcKind.SLEEP,"writer","night"),head,from,until) as HcLocalFact.Sleep
        val result=SourceIntervalTimeV1.fromMoments(f.start,f.end)!!
        assertEquals(TimeEvidenceKindV1.UTC_ONLY,result.start.kind)
        assertEquals(TimeEvidenceKindV1.OFFSET_ONLY,result.end.kind)
        assertNull(result.start.originalOffsetSeconds);assertEquals(28800,result.end.originalOffsetSeconds)
        assertNull(result.start.originalZoneId);assertNull(result.end.originalZoneId)
    }
    @Test fun runtimeStatusCannotBeConvertedIntoTimestampOrCount() {
        assertSame(HcLocalFact.AggregateGap,classifyClosedSdkDay(true,true,null))
        assertSame(HcLocalFact.NoRecord,classifyClosedSdkDay(true,false,null))
        assertSame(HcLocalFact.SourcesIncomplete,classifyClosedSdkDay(false,false,"source-incomplete"))
        // These remain status markers without a source time or quantity payload.
        for(f in listOf(HcLocalFact.AggregateGap,HcLocalFact.NoRecord,HcLocalFact.SourcesIncomplete,HcLocalFact.NeedsReview,HcLocalFact.NotCurrent))
            assertFalse(f is HcLocalFact.Weight || f is HcLocalFact.Sleep)
    }
}
