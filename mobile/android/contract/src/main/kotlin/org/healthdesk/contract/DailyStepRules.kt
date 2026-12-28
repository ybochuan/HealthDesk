package org.healthdesk.contract

import java.time.Duration
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId

/** Synthetic aggregate provenance, never inference of a real SPN or vendor. */
enum class StepOriginKind { NATIVE_PHONE, DEVICE_SPN, VENDOR_APP, UNKNOWN }
data class StepOrigin(val dataOrigin:String,val deviceSpn:String?,val kind:StepOriginKind,val priority:Int,val zone:String?)
enum class StepPresence { VALUE, EXPLICIT_MISSING, NO_RECORD, PROVISIONAL }
data class StepSample(val date:LocalDate,val start:SleepMoment,val end:SleepMoment,
    val value:Long?,val presence:StepPresence,val unit:String,val rule:String,
    val completeSources:Boolean,val sources:List<StepOrigin>)

data class StepDayWindow(val date:LocalDate,val zone:String,val start:SleepMoment,val end:SleepMoment) {
    val id get()=identity(DailyStepRules.RULE)
    fun identity(rule:String)="$date|$zone|$rule"
    val elapsedMillis get()=Duration.between(start.instant,end.instant).toMillis()
}

sealed class DailyStepAssessment {
    data class Fact(val window:StepDayWindow,val count:Long?):DailyStepAssessment()
    data class NoRecord(val window:StepDayWindow):DailyStepAssessment()
    data class Provisional(val window:StepDayWindow,val count:Long):DailyStepAssessment()
    data class Review(val reason:String):DailyStepAssessment()
}

/** One synthetic provider Aggregate result, not raw App intervals. Preserve
 * provider provenance; never sum or invent a count, timezone or source. */
object DailyStepRules {
    const val RULE="fixture-hc-aggregate-v1"
    const val PLATFORM_RULE="hc-aggregate-v1"
    const val MAX_COUNT=9007199254740991L
    private val zones=ZoneId.getAvailableZoneIds()

    fun window(day:LocalDate,zone:String):StepDayWindow? {
        if(day.year !in 1..9999 || day==LocalDate.of(9999,12,31) ||
            zone !in zones || zone=="localtime" || zone.startsWith("posix/") || zone.startsWith("right/")) return null
        val rules=ZoneId.of(zone).rules
        fun first(date:LocalDate):SleepMoment? {
            val local=date.atStartOfDay()
            // atStartOfDay(zone) silently adjusts gaps. R0 requires a real zero hour.
            val offset=rules.getValidOffsets(local).minByOrNull { local.toInstant(it) } ?: return null
            if(offset.totalSeconds%60!=0) return null
            return SleepMoment(local.toInstant(offset),offset.totalSeconds/60,zone)
        }
        val a=first(day) ?: return null
        val b=first(day.plusDays(1)) ?: return null
        return StepDayWindow(day,zone,a,b).takeIf { SleepRules.evaluate(a,b,null) is SleepAssessment.Valid }
    }

    private fun sourceText(s:String)=s.isNotBlank() && s.length<=256 && s.none { it.isISOControl() }
    private fun provenSources(r:StepSample,zone:String):Boolean {
        if(r.sources.size !in 1..32 || !r.completeSources) return false
        if(r.sources.any { !sourceText(it.dataOrigin) || it.kind==StepOriginKind.UNKNOWN ||
            it.zone!=zone || (it.deviceSpn!=null && !sourceText(it.deviceSpn)) ||
            (it.kind==StepOriginKind.DEVICE_SPN && it.deviceSpn==null) }) return false
        if(r.sources.map { it.priority }.toSet()!=(1..r.sources.size).toSet()) return false
        if(r.sources.map { it.dataOrigin to it.deviceSpn }.toSet().size!=r.sources.size) return false
        val spns=r.sources.mapNotNull { it.deviceSpn }
        return spns.distinct().size==spns.size
    }

    fun evaluate(r:StepSample,asOf:Instant):DailyStepAssessment {
        val day=window(r.date,r.start.zoneId ?: return DailyStepAssessment.Review("day-zone"))
            ?: return DailyStepAssessment.Review("day-window")
        fun review(reason:String)=DailyStepAssessment.Review(reason)
        if(r.start!=day.start || r.end.zoneId!=day.zone ||
            SleepRules.evaluate(r.start,r.end,null) !is SleepAssessment.Valid) return review("day-window")
        if(r.rule !in setOf(RULE,PLATFORM_RULE) || r.unit!="count") return review("aggregate-scope")
        if(!r.completeSources) return review("source-incomplete")
        if(r.value!=null && r.value !in 0..MAX_COUNT) return review("count")
        if(r.presence==StepPresence.PROVISIONAL) {
            // Only today in the *declared* zone and a real observed prefix. Nothing durable.
            if(asOf>=day.end.instant || r.end.instant>asOf || r.end.instant>=day.end.instant ||
                r.value==null || !provenSources(r,day.zone)) return review("provisional")
            return DailyStepAssessment.Provisional(day,r.value)
        }
        if(r.end!=day.end || r.end.instant>asOf) return review("incomplete-day")
        if(r.presence==StepPresence.NO_RECORD) {
            return if(r.sources.isEmpty() && r.value==null) DailyStepAssessment.NoRecord(day)
                else review("absence-conflict")
        }
        if(!provenSources(r,day.zone)) return review("source-proof")
        val valid=(r.presence==StepPresence.VALUE && r.value!=null) ||
            (r.presence==StepPresence.EXPLICIT_MISSING && r.value==null)
        return if(valid) DailyStepAssessment.Fact(day,r.value) else review("presence")
    }
}
