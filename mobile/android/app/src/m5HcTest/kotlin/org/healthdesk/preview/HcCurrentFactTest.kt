package org.healthdesk.preview
import java.time.Instant
import org.json.JSONArray
import org.junit.Test
import org.junit.Assert.*

class HcCurrentFactTest {
    private val at = Instant.parse("2026-11-01T01:23:45.000Z")
    private val from = at.minusSeconds(10000); private val until = at.plusSeconds(10000)
    private val k = HcLocalKey.Record(HcKind.WEIGHT,"writer","sdk-id")
    private val s = HcLocalKey.Record(HcKind.SLEEP,"writer","sdk-id")
    private fun head(row: List<Any?>, sdk: List<Any?>, rev: Long? = 2, client: String? = "c", metadataClient: String? = client) =
        HcCurrentSdkHead(JSONArray(listOf(JSONArray(row).toString(),listOf("sdk-id","writer",metadataClient,rev ?: 99L,
            at.toString(),0,null),sdk)).toString(),rev,client)
    private fun weight(grams: String = "61000.0", evidence: Double = 61000.0, stamp: Instant = at, rev: Long? = 2,
                       client: String? = "c", metadataClient: String? = client, zone: String? = null, off: Int = 480) =
        head(listOf("writer","sdk-id",rev,grams,"g",1,stamp.toString(),off,zone,false,"WEIGHT"),
            listOf(evidence.toRawBits().toString(),28800),rev,client,metadataClient)
    private fun sleep(startOffset: Int? = -240, ending: Instant = at.plusSeconds(3600)) =
        head(listOf("SLEEP","writer","sdk-id",2,listOf(at.toString(),startOffset,null),
            listOf(ending.toString(),-300,null),null,false,false),listOf(startOffset?.times(60),-18000,emptyList<Int>()))
    @Test fun weightRawAndOffsetOnly() {
        val x=decodeSdkHead(k,weight(),from,until) as HcLocalFact.Weight
        assertEquals("61000.0",x.grams);assertEquals(at,x.time.instant);assertEquals(480,x.time.offsetMinutes)
        assertNull(x.time.zoneId);assertEquals("sdk-id",x.identity.recordId);assertEquals("writer",x.identity.origin)
        assertEquals("c",x.identity.clientId);assertEquals(2L,x.identity.revision)
    }
    @Test fun unversionedDoesNotBecomeVersion99() {
        val x=decodeSdkHead(k,weight(rev=null,client=null),from,until) as HcLocalFact.Weight
        assertNull(x.identity.revision);assertNull(x.identity.clientId)
    }
    @Test fun neverRelabelOrInventGramsOrZone() {
        for (bad in listOf(weight("61.0"),weight(zone="Asia/Shanghai"),weight(off=0),weight(metadataClient="other")))
            assertSame(HcLocalFact.NeedsReview,decodeSdkHead(k,bad,from,until))
    }
    @Test fun absentOrExpiredIsNotCurrent() {
        assertSame(HcLocalFact.NotCurrent,decodeSdkHead(k,null,from,until))
        assertSame(HcLocalFact.NotCurrent,decodeSdkHead(k,weight(stamp=until),from,until))
        assertSame(HcLocalFact.NotCurrent,decodeSdkHead(k,weight(stamp=from.minusMillis(1)),from,until))
    }
    @Test fun bothSleepOffsetsAndUnknownZones() {
        val x=decodeSdkHead(s,sleep(),from,until) as HcLocalFact.Sleep
        assertEquals(-240,x.start.offsetMinutes);assertEquals(-300,x.end.offsetMinutes)
        assertNull(x.start.zoneId);assertNull(x.end.zoneId);assertEquals(at,x.start.instant)
        assertEquals(at.plusSeconds(3600),x.end.instant)
    }
    @Test fun unavailableStartOffsetIsNotInferred() {
        val x=decodeSdkHead(s,sleep(null),from,until) as HcLocalFact.Sleep
        assertNull(x.start.offsetMinutes);assertNull(x.start.zoneId)
    }
    @Test fun sleepOutsideWindowCannotLeak() {
        assertSame(HcLocalFact.NotCurrent,decodeSdkHead(s,sleep(ending=until.plusMillis(1)),from,until))
    }
    @Test fun wrongTypeOrOriginOrLegacyRawIsNotEvidence() {
        assertSame(HcLocalFact.NeedsReview,decodeSdkHead(k,sleep(),from,until))
        assertSame(HcLocalFact.NeedsReview,decodeSdkHead(HcLocalKey.Record(k.kind,"other",k.id),weight(),from,until))
        assertSame(HcLocalFact.NeedsReview,decodeSdkHead(k,HcCurrentSdkHead("[]",null,null),from,until))
    }
    @Test fun closedDayGapVsNoRecordVsIncomplete() {
        assertSame(HcLocalFact.AggregateGap,classifyClosedSdkDay(true,true,null))
        assertSame(HcLocalFact.NoRecord,classifyClosedSdkDay(true,false,null))
        assertSame(HcLocalFact.SourcesIncomplete,classifyClosedSdkDay(false,false,"source-incomplete"))
        assertSame(HcLocalFact.NeedsReview,classifyClosedSdkDay(false,false,null))
        assertSame(HcLocalFact.NeedsReview,classifyClosedSdkDay(true,true,"source-proof"))
    }
}
