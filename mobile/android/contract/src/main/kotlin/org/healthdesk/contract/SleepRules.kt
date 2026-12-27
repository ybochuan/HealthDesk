package org.healthdesk.contract

import java.time.Duration
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZoneOffset

/** Raw moments retain UTC, original offset, and optional *known* zone independently. */
data class SleepMoment(val instant:Instant, val offsetMinutes:Int?, val zoneId:String?)
data class SleepStage(val kind:String, val start:Instant, val end:Instant)

sealed class SleepAssessment {
    data class Valid(val wakeDate:LocalDate?, val elapsedMillis:Long,
        val stagedMillis:Long?, val knownAsleepMillis:Long?, val netAsleepMillis:Long?):SleepAssessment()
    data class Review(val reason:String):SleepAssessment()
}

/** Storage-, device- and origin-independent R0 interval semantics. Never fills or sorts segments. */
object SleepRules {
    private val earliest=Instant.parse("0001-01-01T00:00:00Z")
    private val latest=Instant.parse("9999-12-31T23:59:59.999Z")
    private val zones=ZoneId.getAvailableZoneIds()
    private val kinds=setOf("awake","light","deep","rem","unknown")
    private fun exact(t:Instant)=t>=earliest && t<=latest && t.nano%1_000_000==0
    private fun SleepMoment.localDay()=offsetMinutes?.let {
        instant.atOffset(ZoneOffset.ofTotalSeconds(it*60)).toLocalDate()
    }
    private fun check(m:SleepMoment):String? {
        if(!exact(m.instant)) return "precision-or-range"
        if(m.offsetMinutes!=null && m.offsetMinutes !in -840..840) return "offset"
        if(m.zoneId!=null && (m.zoneId !in zones || m.zoneId=="localtime" ||
            m.zoneId.startsWith("posix/") || m.zoneId.startsWith("right/") ||
            m.offsetMinutes==null || ZoneId.of(m.zoneId).rules.getOffset(m.instant).totalSeconds!=m.offsetMinutes*60))
            return "zone"
        return if(m.localDay()?.year?.let { it !in 1..9999 }==true) "local-year" else null
    }

    /** Inputs must be valid non-empty intervals. Adjacent endpoints do not overlap. */
    fun overlaps(start1:Instant,end1:Instant,start2:Instant,end2:Instant):Boolean {
        require(start1<end1 && start2<end2)
        return start1<end2 && start2<end1
    }

    fun evaluate(start:SleepMoment,end:SleepMoment,stages:List<SleepStage>?):SleepAssessment {
        (check(start) ?: check(end))?.let { return SleepAssessment.Review(it) }
        if(start.instant>=end.instant) return SleepAssessment.Review("interval")
        val elapsed=Duration.between(start.instant,end.instant).toMillis()
        if(stages==null) return SleepAssessment.Valid(end.localDay(),elapsed,null,null,null)
        if(stages.size !in 1..256) return SleepAssessment.Review("stage-count")
        var edge=start.instant
        var staged=0L
        var asleep=0L
        var classified=true
        for(s in stages) {
            if(s.kind !in kinds) return SleepAssessment.Review("stage-kind")
            if(!exact(s.start) || !exact(s.end)) return SleepAssessment.Review("stage-precision")
            if(s.start<edge || s.start>=s.end || s.end>end.instant) return SleepAssessment.Review("stage-interval")
            val span=Duration.between(s.start,s.end).toMillis()
            staged+=span
            when(s.kind) {
                "awake" -> Unit
                "unknown" -> classified=false
                else -> asleep+=span
            }
            edge=s.end
        }
        return SleepAssessment.Valid(end.localDay(),elapsed,staged,asleep,asleep.takeIf { staged==elapsed && classified })
    }
}
