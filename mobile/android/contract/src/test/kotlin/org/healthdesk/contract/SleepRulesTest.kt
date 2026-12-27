package org.healthdesk.contract

import java.time.Instant
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

class SleepRulesTest {
    private fun utc(s:String)=Instant.parse(s)
    private val a=SleepMoment(utc("2026-12-26T15:59:59Z"),480,"Asia/Shanghai")
    private val b=SleepMoment(a.instant.plusSeconds(4),480,"Asia/Shanghai")
    private fun part(k:String,i:Int,j:Int)=SleepStage(k,a.instant.plusSeconds(i.toLong()),a.instant.plusSeconds(j.toLong()))
    private fun result(stages:List<SleepStage>?)=SleepRules.evaluate(a,b,stages)
    @Test fun distinguishesSpanStagedKnownAndNet() {
        val valid=result(listOf(part("awake",0,1),part("deep",1,2),part("rem",2,3),part("light",3,4))) as SleepAssessment.Valid
        assertEquals(4000L,valid.elapsedMillis); assertEquals(4000L,valid.stagedMillis)
        assertEquals(3000L,valid.knownAsleepMillis); assertEquals(3000L,valid.netAsleepMillis)
        assertEquals(LocalDate.parse("2026-12-27"),valid.wakeDate)
        val absent=result(null) as SleepAssessment.Valid
        assertNull(absent.stagedMillis);assertNull(absent.knownAsleepMillis);assertNull(absent.netAsleepMillis)
        for (parts in listOf(listOf(part("rem",1,2)),listOf(part("unknown",0,1),part("rem",1,2)))) {
            val partial=result(parts) as SleepAssessment.Valid
            assertEquals(1000L,partial.knownAsleepMillis); assertNull(partial.netAsleepMillis)
        }
        assertEquals(0L,(result(listOf(part("awake",0,4))) as SleepAssessment.Valid).netAsleepMillis)
    }

    @Test fun preservesOffsetsAndWakingDayOnTravel() {
        val west=b.copy(offsetMinutes=-480,zoneId="America/Los_Angeles")
        assertEquals(LocalDate.parse("2026-12-26"),(SleepRules.evaluate(a,west,null) as SleepAssessment.Valid).wakeDate)
        assertNull((SleepRules.evaluate(a,west.copy(offsetMinutes=null,zoneId=null),null) as SleepAssessment.Valid).wakeDate)
        assertTrue(SleepRules.evaluate(a,west.copy(offsetMinutes=null),null) is SleepAssessment.Review)
        assertTrue(SleepRules.evaluate(a,west.copy(offsetMinutes=0),null) is SleepAssessment.Review)
        assertTrue(SleepRules.evaluate(a,b.copy(zoneId="+08:00"),null) is SleepAssessment.Review)
        assertTrue(SleepRules.evaluate(a,b.copy(zoneId=null,offsetMinutes=841),null) is SleepAssessment.Review)
    }

    @Test fun usesActualDurationForDst() {
        for ((start,hours) in listOf("2026-03-08T05:00:00Z" to 23,"2026-11-01T04:00:00Z" to 25)) {
            val s=utc(start)
            val first=SleepMoment(s,if(hours==23) -300 else -240,"America/New_York")
            val last=SleepMoment(s.plusSeconds(hours*3600L),if(hours==23) -240 else -300,"America/New_York")
            assertEquals(hours*3600000L,(SleepRules.evaluate(first,last,null) as SleepAssessment.Valid).elapsedMillis)
        }
    }

    @Test fun rejectsMalformedSegmentsWithoutRepair() {
        for(parts in listOf(emptyList(),listOf(part("deep",0,2),part("awake",1,3)),listOf(part("light",-1,1)),
            listOf(part("rem",1,5)), listOf(part("light",1,1)),listOf(part("sleeping",0,1)),
            listOf(part("awake",3,4),part("rem",1,2)),listOf(SleepStage("light",a.instant.plusNanos(1),b.instant)))) {
            assertTrue("unexpected: $parts", result(parts) is SleepAssessment.Review)
        }
        assertTrue(SleepRules.evaluate(a,a,null) is SleepAssessment.Review)
        val parts=(0..255).map {SleepStage("light",a.instant.plusMillis(it.toLong()),a.instant.plusMillis(it+1L))}
        assertTrue(result(parts) is SleepAssessment.Valid)
        assertTrue(result(parts+SleepStage("light",a.instant.plusMillis(256),a.instant.plusMillis(257))) is SleepAssessment.Review)
        assertTrue(SleepRules.evaluate(a,b.copy(instant=Instant.MAX),null) is SleepAssessment.Review)
    }
}
