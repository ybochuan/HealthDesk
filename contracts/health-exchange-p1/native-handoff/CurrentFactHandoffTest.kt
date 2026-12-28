package org.healthdesk.preview

import exchange.evaluate
import exchange.fixtureGrant
import org.healthdesk.contract.*
import org.healthdesk.source.*
import org.json.JSONArray
import kotlinx.coroutines.runBlocking
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset
import java.io.File
import org.junit.Test
import org.junit.Assert.*

/** Pure synthetic composition of frozen real app mapping/fence and existing contract implementations.
 * A display fact is not an adapter reply, exchange binding, business record or tombstone. */
class CurrentFactHandoffTest {
    private val at=Instant.parse("2026-12-27T12:00:00Z")
    private val from=Instant.parse("2026-12-26T00:00:00Z")
    private val until=Instant.parse("2026-12-28T12:00:00Z")
    private val root=File(System.getProperty("frozen.root"))
    private fun table(path:String):Map<String,Map<String,String>> {
        val all=File(root,path).readLines()
        val keys=all.first().split('\t')
        return all.drop(1).filter { it.isNotBlank() }.map { line ->
            val fields=line.split('\t'); require(keys.size==fields.size);keys.zip(fields).toMap()
        }.associateBy { it.getValue("case") }
    }
    private val rows=table("contract/golden.tsv")
    private fun weight(grams:String="62001.0",version:Long?=1,client:String?="c1",offset:Int=480,
                       id:String="row-1",origin:String="synthetic.writer", time:Instant=at):HcLocalFact {
        val raw=JSONArray(listOf(origin,id,version,grams,"g",grams.substringAfter('.',"").length,time.toString(),offset,null,false,"WEIGHT"))
        val evidence=JSONArray(listOf(raw.toString(),listOf(id,origin,client,version?:0L,time.toString(),0,null),
            listOf(grams.toDouble().toRawBits().toString(),offset*60))).toString()
        return decodeSdkHead(HcLocalKey.Record(HcKind.WEIGHT,origin,id),HcCurrentSdkHead(evidence,version,client),from,until)
    }
    private fun sleep():HcLocalFact.Sleep {
        val end=at.plusSeconds(28800)
        val row=JSONArray(listOf("SLEEP","synthetic.writer","night",1,
            listOf(at.toString(),480,null),listOf(end.toString(),480,null),
            listOf(listOf("light",at.toString(),end.toString())),false,false))
        val raw=JSONArray(listOf(row.toString(),listOf("night","synthetic.writer","c1",1,at.toString(),0,null),
            listOf(28800,28800,listOf(4)))).toString()
        return decodeSdkHead(HcLocalKey.Record(HcKind.SLEEP,"synthetic.writer","night"),
            HcCurrentSdkHead(raw,1,"c1"),from,until) as HcLocalFact.Sleep
    }
    // Explicit synthetic-only P1 identity binding from the fixture table.
    // Not an app mapper: no native account/instance binding or production grant exists.
    private fun fixtureRow(f:HcLocalFact.Weight):Map<String,String> {
        return rows.getValue("weight-offset-only")+mapOf(
            "issuer" to f.identity.origin,"id" to f.identity.recordId,"client" to (f.identity.clientId?:"-"),
            "rev" to (f.identity.revision?.toString()?:"-"),"raw" to f.grams,"unit" to "g",
            "start" to f.time.instant.toString(),"offset" to (f.time.offsetMinutes?.times(60)?.toString()?:"-"),
            "zone" to (f.time.zoneId?:"-"))
    }
    private fun fixtureDecision(r:Map<String,String>,p:Map<String,String>?=null,name:String="allow") =
        evaluate(r,p,fixtureGrant(name))
    private fun permit(metric:Metric)=Permit(Source("hc","fixture","phone-A",Transport.SDK),
        ReadScope(SpaceLease("member-A","A",1,Mode.SELF),Capture.SYSTEM,"phone-A"),
        "account-A",1,Capability(metric,changes=true,deletes=true),from,until,until)

    @Test fun provenOffsetOnlyWeightIsP1ShapeButNotProductionSend() {
        val f=weight() as HcLocalFact.Weight
        val r=fixtureRow(f); val d=fixtureDecision(r)
        assertEquals("62001.0",f.grams); assertEquals("62001.0",r["raw"]);assertEquals("g",r["unit"])
        assertEquals("28800",r["offset"]);assertEquals("-",r["zone"]);assertEquals("62.0010",d.normalized)
        assertEquals("ACCEPT",d.local);assertTrue(d.candidate);assertEquals("false",d.result().split('|')[3])
        assertFalse(fixtureDecision(r,name="read_only").candidate)
    }
    @Test fun actualNativeNamespaceIsNotTheFixtureGrant() {
        val r=fixtureRow(weight() as HcLocalFact.Weight)+("source" to "android.hc.v1")
        val poisoned=object:Map<String,String> by emptyMap<String,String>() {
            override fun get(key:String):String=throw AssertionError("unauthorized history read")
        }
        assertEquals("DENIED|false|false|false|-|REDACTED",fixtureDecision(r,poisoned).result())
        val f=fixtureRow(weight() as HcLocalFact.Weight)
        assertEquals("DENIED",fixtureDecision(f,poisoned,"wrong_member").local)
        assertEquals("DENIED",fixtureDecision(f,poisoned,"wrong_epoch").local)
        assertEquals("DENIED",fixtureDecision(f,poisoned,"revoked").local)
    }
    @Test fun admittedLocalFactDoesNotProveTransportPrecisionOrVersion() {
        val absent=fixtureDecision(fixtureRow(weight(version=null,client=null) as HcLocalFact.Weight))
        assertEquals("REVIEW",absent.local);assertFalse(absent.candidate)
        val over=fixtureDecision(fixtureRow(weight(offset=900) as HcLocalFact.Weight))
        assertEquals("REVIEW",over.local);assertFalse(over.wire);assertFalse(over.candidate)
        val zero=fixtureDecision(fixtureRow(weight(grams="0.0") as HcLocalFact.Weight))
        assertEquals("REVIEW",zero.local);assertFalse(zero.candidate)
        val id="x".repeat(97)
        val raw=fixtureRow(weight(id=id) as HcLocalFact.Weight)
        assertEquals(id,raw["id"]);assertFalse(fixtureDecision(raw).wire)
    }
    @Test fun sameOriginClientAndVersionControlP1Relationship() {
        val v1=fixtureRow(weight() as HcLocalFact.Weight)
        val v2=fixtureRow(weight("63001.0",2) as HcLocalFact.Weight)
        assertEquals("REPLAY",fixtureDecision(v1,v1).relation)
        assertEquals("SKIP",fixtureDecision(v1,v2).local)
        assertEquals("ADVANCE",fixtureDecision(v2,v1).relation)
        val other=v2+("client" to "another")
        assertEquals("REVIEW",fixtureDecision(other,v1).local)
        val different=v1+("issuer" to "synthetic.other")
        assertEquals("DISTINCT",fixtureDecision(different,v1).relation)
    }
    @Test fun sdkDeletionNoticeAndNotCurrentDoNotProvePortableTombstone() {
        assertSame(HcLocalFact.NotCurrent,decodeSdkHead(HcLocalKey.Record(HcKind.WEIGHT,"synthetic.writer","row-1"),
            null,from,until))
        assertSame(HcLocalFact.NotCurrent,weight(time=until))
        val v1=fixtureRow(weight() as HcLocalFact.Weight)
        val sdkDelete=v1+mapOf("op" to "delete","rev" to "-","client" to "-")
        val denied=fixtureDecision(sdkDelete,v1)
        assertEquals("REVIEW",denied.local);assertFalse(denied.candidate)
        val fixtureDelete=v1+mapOf("op" to "delete","rev" to "3")
        assertEquals("TOMBSTONE",fixtureDecision(fixtureDelete,v1).local)
        assertFalse(fixtureDecision(fixtureDelete,v1).candidate) // no R0 v1 deletes
        assertEquals("CONFLICT",fixtureDecision(v1+("rev" to "4"),fixtureDelete).relation)
    }
    @Test fun unifiedWeightCannotRepresentUnknownZoneWithoutInventingOne() {
        val f=weight() as HcLocalFact.Weight;val p=permit(Metric.WEIGHT)
        assertNull(f.time.zoneId)
        val honest=Change(f.identity.origin,f.identity.recordId,f.identity.clientId,f.identity.revision,
            Point(f.grams,"g",f.time.instant,"",ZoneOffset.ofTotalSeconds(f.time.offsetMinutes!!*60).id))
        assertNull(p.normalize(honest))
        // This would be valid only if independently proved, not inferred from +08:00.
        val manufactured=honest.copy(body=(honest.body as Point).copy(zone="Asia/Shanghai"))
        assertNotNull(p.normalize(manufactured))
        val registry=Registry(listOf(p.source to p.rights))
        val reader=Reader(registry,p,Owner.disabled){p}
        assertEquals(Status.UNAVAILABLE,reader.sdk(Sdk { throw AssertionError("native storage not bound") }))
        assertNull(reader.view())
    }
    @Test fun unifiedSleepRequiresKnownZoneAndCurrentFactWithholdsRealStages() {
        val f=sleep()
        assertNull(f.start.zoneId);assertNull(f.end.zoneId)
        assertEquals(28800000L,java.time.Duration.between(f.start.instant,f.end.instant).toMillis())
        val p=permit(Metric.SLEEP)
        // null here is only a hypothetical summary, NOT proof that original stages were absent.
        val row=Change(f.identity.origin,f.identity.recordId,f.identity.clientId,f.identity.revision,
            SleepInterval(f.start,f.end,null))
        assertNull(p.normalize(row))
        assertFalse(HcLocalFact.Sleep::class.java.declaredFields.any { it.name=="stages" })
    }
    @Test fun stepStatusNeverBecomesCountOrTombstone() {
        assertSame(HcLocalFact.NoRecord,classifyClosedSdkDay(true,false,null))
        assertSame(HcLocalFact.AggregateGap,classifyClosedSdkDay(true,true,null))
        assertSame(HcLocalFact.SourcesIncomplete,classifyClosedSdkDay(false,false,"source-incomplete"))
        val day=DailyStepRules.window(LocalDate.parse("2026-12-27"),"Asia/Shanghai")!!
        val sources=listOf(StepOrigin("synthetic.writer",null,StepOriginKind.VENDOR_APP,0,null))
        for (count in listOf(0L,1234L,null)) {
            val a=StepSample(day.date,day.start,day.end,count,
                if(count==null) StepPresence.EXPLICIT_MISSING else StepPresence.VALUE,
                "count",DailyStepRules.PLATFORM_RULE,false,sources)
            assertEquals(DailyStepAssessment.Review("source-incomplete"),DailyStepRules.evaluate(a,until))
            assertNull(permit(Metric.DAILY_STEPS).normalize(Change("synthetic.writer","day",null,null,DaySteps(a))))
        }
    }
    @Test fun actualFenceBlocksContractCallbackOnEpochRevocation() {
        val authority=LeaseArbiter<String>{0L};val ticket=authority.begin("member-A",false)
        assertTrue(authority.approve(ticket));assertTrue(authority.deliver(ticket))
        val lease=object:MemberGate.ExperimentLease() {
            override fun live()=authority.active(ticket)
            override fun <T> commit(work:()->T)=authority.commit(ticket,{true},work)
        }
        var selected=0;var consumed=0
        val rejected=runCatching {
            runBlocking {
                withVerifiedSdkFact(lease,{check(lease.live())},{check(lease.live())},
                    {selected++;weight().also { authority.revoke(ticket) }},
                    {consumed++;fixtureDecision(fixtureRow(it as HcLocalFact.Weight))})
            }
        }
        assertTrue(rejected.isFailure);assertEquals(1,selected);assertEquals(0,consumed)
    }
    @Test fun p2aThreeTypesNeverInheritM5SourceProof() {
        val a=table("contract/typed-golden.tsv")
        for (name in listOf("bp-valid-group","spo2-valid-point","fat-valid")) {
            val r=a.getValue(name);val g=p2.fixtureGrant("allow")
            assertEquals("ACCEPT",p2.evaluate(p2.parseFixture(r),g).code)
            val denied=p2.evaluate(p2.parseFixture(r+("source" to "android.hc.v1")),g)
            assertEquals("DENIED",denied.code);assertFalse(denied.retain)
            val review=p2.evaluate(p2.parseFixture(r+("source_proof" to "false")),g)
            assertNotEquals("ACCEPT",review.code);assertEquals(listOf("false","false"),review.result().split('|').takeLast(2))
        }
    }
    @Test fun p2bThreeTypesNeverInheritM5SourceProof() {
        val a=table("contract/next-golden.tsv")
        for(name in listOf("temp-c","hrs-point","capillary")) {
            val r=a.getValue(name)
            assertTrue(p2b.checkRow(r).startsWith("ACCEPT|"))
            val denied=p2b.checkRow(r+("source" to "android.hc.v1"))
            assertTrue(denied.startsWith("DENIED|"));assertEquals(listOf("false","false","false"),denied.split('|').takeLast(3))
            val review=p2b.checkRow(r+("source_proof" to "false"))
            assertFalse(review.startsWith("ACCEPT|"));assertEquals(listOf("false","false"),review.split('|').takeLast(2))
        }
    }
}
