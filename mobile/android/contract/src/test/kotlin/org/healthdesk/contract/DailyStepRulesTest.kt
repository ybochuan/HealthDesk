package org.healthdesk.contract

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.json.JsonMapper
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.junit.Assert.*
import org.junit.Test

class DailyStepRulesTest {
    private val day=LocalDate.parse("2026-12-25")
    private val zone="Asia/Shanghai"
    private val end=Instant.parse("2026-12-27T03:00:00Z")
    private val phone=StepOrigin("fixture.android",null,StepOriginKind.NATIVE_PHONE,1,zone)
    private val vendor=StepOrigin("fixture.vendor","fixture-spn",StepOriginKind.VENDOR_APP,2,zone)
    private fun sample(d:LocalDate=day,z:String=zone,count:Long?=1234L):StepSample {
        val w=requireNotNull(DailyStepRules.window(d,z))
        return StepSample(d,w.start,w.end,count,StepPresence.VALUE,"count",DailyStepRules.RULE,true,
            listOf(phone.copy(zone=z),vendor.copy(zone=z)))
    }

    @Test fun platformDayIdentityNeverAliasesFixtureOrInventsPriority() {
        val w=requireNotNull(DailyStepRules.window(day,zone))
        val rule=DailyStepRules.PLATFORM_RULE
        assertNotEquals(w.id,w.identity(rule))
        assertEquals("2026-12-25|Asia/Shanghai|hc-aggregate-v1",w.identity(rule))
        val request=sample(count=0).copy(rule=rule,completeSources=false)
        assertEquals(DailyStepAssessment.Review("source-incomplete"),DailyStepRules.evaluate(request,end))
        val unknown=phone.copy(priority=0,zone=null)
        assertEquals(DailyStepAssessment.Review("source-proof"),
            DailyStepRules.evaluate(request.copy(completeSources=true,sources=listOf(unknown)),end))
        assertEquals(DailyStepAssessment.Review("aggregate-scope"),
            DailyStepRules.evaluate(request.copy(rule="unknown"),end))
    }
    @Test fun selectsEarliestRealMidnightAndActualDstElapsed() {
        for((date,z,hours) in listOf(Triple("2026-03-08","America/New_York",23),
            Triple("2026-11-01","America/New_York",25),Triple("2025-11-02","America/Havana",25))) {
            val d=LocalDate.parse(date)
            val w=requireNotNull(DailyStepRules.window(d,z))
            assertEquals(hours*3600000L,w.elapsedMillis)
            assertEquals(w.start.instant,w.start.instant.atZone(ZoneId.of(z)).toLocalDateTime()
                .toInstant(ZoneId.of(z).rules.getValidOffsets(d.atStartOfDay()).first()))
            assertTrue(DailyStepRules.evaluate(sample(d,z),end) is DailyStepAssessment.Fact)
        }
        val repeated=sample(LocalDate.parse("2025-11-02"),"America/Havana")
        assertTrue(DailyStepRules.evaluate(repeated.copy(start=repeated.start.copy(
            instant=repeated.start.instant.plusSeconds(3600),offsetMinutes=-300)),end) is DailyStepAssessment.Review)
        assertNull(DailyStepRules.window(LocalDate.parse("2011-12-30"),"Pacific/Apia"))
        assertNull(DailyStepRules.window(LocalDate.parse("2018-11-04"),"America/Sao_Paulo"))
    }

    @Test fun matchesThreeActualDesktopR0StepGoldenCases() {
        val root=requireNotNull(javaClass.getResourceAsStream("/golden.json")).use {
            JsonMapper.builder().build().readTree(it)
        }.filter { it["id"].asText().startsWith("steps") }
        assertEquals(3,root.size)
        fun moment(n:JsonNode)=SleepMoment(Instant.parse(n["utc"].asText()),n["offset_min"].asInt(),n["zone"].asText())
        for(case in root) {
            val raw=case["batch"]["events"].single()["payload"]
            val d=LocalDate.parse(raw["date"].asText())
            val value=raw["value"].takeUnless { it.isNull }?.asLong()
            val input=sample(d,raw["start"]["zone"].asText(),value).copy(
                start=moment(raw["start"]),end=moment(raw["end"]),
                presence=if(value==null) StepPresence.EXPLICIT_MISSING else StepPresence.VALUE)
            val v=DailyStepRules.evaluate(input,end) as DailyStepAssessment.Fact
            assertEquals(case["projection"]["date"].asText(),v.window.date.toString())
            assertEquals(case["projection"]["elapsed_minutes"].asLong()*60000L,v.window.elapsedMillis)
            assertEquals(value,v.count)
        }
    }

    @Test fun doesNotCombineDifferentZonesOrGuessMissingOffsetsAndBoundaries() {
        val r=sample()
        val wrong=listOf(r.copy(start=r.start.copy(zoneId=null)),r.copy(end=r.end.copy(zoneId="Asia/Tokyo")),
            r.copy(start=r.start.copy(offsetMinutes=null)),r.copy(end=r.end.copy(instant=r.end.instant.minusSeconds(1))),
            r.copy(date=day.plusDays(1)),r.copy(start=r.start.copy(instant=r.start.instant.plusNanos(1))),
            r.copy(sources=listOf(phone.copy(zone="UTC"))),r.copy(sources=listOf(phone.copy(zone=null))))
        wrong.forEach { assertTrue(DailyStepRules.evaluate(it,end) is DailyStepAssessment.Review) }
        assertNull(DailyStepRules.window(day,"+08:00"))
        assertNull(DailyStepRules.window(day,"asia/shanghai"))
    }

    @Test fun zeroExplicitMissingAndNoRecordAreDistinct() {
        val r=sample(count=0)
        assertEquals(0L,(DailyStepRules.evaluate(r,end) as DailyStepAssessment.Fact).count)
        val missing=r.copy(value=null,presence=StepPresence.EXPLICIT_MISSING)
        assertNull((DailyStepRules.evaluate(missing,end) as DailyStepAssessment.Fact).count)
        val absent=missing.copy(presence=StepPresence.NO_RECORD,sources=emptyList())
        assertTrue(DailyStepRules.evaluate(absent,end) is DailyStepAssessment.NoRecord)
        assertTrue(DailyStepRules.evaluate(absent.copy(value=0),end) is DailyStepAssessment.Review)
        assertTrue(DailyStepRules.evaluate(absent.copy(sources=listOf(phone)),end) is DailyStepAssessment.Review)
        assertTrue(DailyStepRules.evaluate(r.copy(value=null),end) is DailyStepAssessment.Review)
    }

    @Test fun todayIsOnlyAnInMemoryProvisionalObservation() {
        val date=LocalDate.parse("2026-12-27")
        val complete=sample(date)
        val w=requireNotNull(DailyStepRules.window(date,zone))
        val partial=complete.copy(end=SleepMoment(end,480,zone),presence=StepPresence.PROVISIONAL)
        val provisional=DailyStepRules.evaluate(partial,end) as DailyStepAssessment.Provisional
        assertEquals(1234L,provisional.count)
        assertTrue(DailyStepRules.evaluate(complete,end) is DailyStepAssessment.Review)
        assertTrue(DailyStepRules.evaluate(partial.copy(presence=StepPresence.VALUE),end) is DailyStepAssessment.Review)
        assertTrue(DailyStepRules.evaluate(partial,w.end.instant) is DailyStepAssessment.Review)
        assertTrue(DailyStepRules.evaluate(partial.copy(end=partial.end.copy(instant=end.plusSeconds(1))),end) is DailyStepAssessment.Review)
    }

    @Test fun acceptsOnlyProvenAggregateAndNoDuplicateOrUnknownSources() {
        val r=sample(count=999)
        assertEquals(999L,(DailyStepRules.evaluate(r,end) as DailyStepAssessment.Fact).count) // one aggregate, no app sums
        assertEquals("source-incomplete",(DailyStepRules.evaluate(r.copy(completeSources=false),end) as DailyStepAssessment.Review).reason)
        assertEquals("source-proof",(DailyStepRules.evaluate(r.copy(sources=listOf(phone,phone)),end) as DailyStepAssessment.Review).reason)
        for(bad in listOf(r.copy(rule="sum-of-app-steps"),r.copy(completeSources=false),
            r.copy(sources=emptyList()),r.copy(sources=listOf(phone,phone)),
            r.copy(sources=listOf(phone,vendor.copy(priority=1))),
            r.copy(sources=listOf(phone.copy(dataOrigin=""))),
            r.copy(sources=listOf(phone.copy(kind=StepOriginKind.UNKNOWN))),
            r.copy(sources=listOf(phone.copy(kind=StepOriginKind.DEVICE_SPN))),
            r.copy(sources=listOf(vendor.copy(priority=1),vendor.copy(dataOrigin="other",priority=2))),
            r.copy(sources=listOf(phone.copy(priority=99))),r.copy(unit="m"),
            r.copy(value=-1),r.copy(value=9007199254740992L))) {
            assertTrue(DailyStepRules.evaluate(bad,end) is DailyStepAssessment.Review)
        }
        assertTrue(DailyStepRules.evaluate(r.copy(value=9007199254740991L),end) is DailyStepAssessment.Fact)
    }

    @Test fun stableDayIdentitySeparatesZoneDateAndFrozenAggregateRule() {
        val w=requireNotNull(DailyStepRules.window(day,zone))
        assertEquals("2026-12-25|Asia/Shanghai|"+DailyStepRules.RULE,w.id)
        assertNotEquals(w.id,DailyStepRules.window(day,"America/New_York")!!.id)
        assertNotEquals(w.id,DailyStepRules.window(day.plusDays(1),zone)!!.id)
    }
}
