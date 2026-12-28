package org.healthdesk.preview

import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.healthdesk.contract.*
import org.json.JSONArray
import org.json.JSONObject

/** Synthetic Aggregate only. Its record identity is the frozen day and policy,
 * never an individual raw segment or an inferred device. */
internal data class HcSteps(override val origin:String,override val id:String,override val version:Long?,
    val sample:StepSample,override val deleted:Boolean=false,val kind:HcKind=HcKind.STEPS,
    private val windowGap:Boolean=false):HcFact {
    private fun SleepMoment.fields()=listOf(instant.toString(),offsetMinutes,zoneId)
    override fun raw()=encode(false)
    private fun encode(redactedCount:Boolean)=JSONArray(listOf(kind.name,origin,id,version,sample.date.toString(),
        sample.start.fields(),sample.end.fields(),sample.value.takeUnless { redactedCount },sample.presence.name,sample.unit,sample.rule,
        sample.completeSources,sample.sources.map { listOf(it.dataOrigin,it.deviceSpn,it.kind.name,it.priority,it.zone) },
        deleted,windowGap,redactedCount)).toString()
    // A new revision with byte-equivalent observation except the revision itself
    // may advance the version. Count, scope, priority or provenance changes are review.
    fun sameObservation(raw:String)=runCatching {
        JSONArray(raw).put(3,JSONObject.NULL).toString()==JSONArray(this.raw()).put(3,JSONObject.NULL).toString()
    }.getOrDefault(false)
    override fun issue(start:Instant,end:Instant)=prepare(start,end).issue
    fun within(from:Instant,until:Instant)=sample.start.instant>=from && sample.start.instant<until &&
        sample.end.instant>=from && sample.end.instant<=until
    override fun prepare(start:Instant,end:Instant):HcPrepared {
        // Bad or ambiguous provisional observations never retain their count in
        // the event history: an unfinished day is not an admitted source fact.
        val declaredWindow=sample.start.zoneId?.let { DailyStepRules.window(sample.date,it) }
        val temporary=!windowGap && (sample.presence==StepPresence.PROVISIONAL ||
            declaredWindow?.end?.instant?.let { it>end }==true)
        val provedClosedDay=declaredWindow?.let { it.start==sample.start && it.end==sample.end && it.end.instant<=end }==true
        // Unknown/mixed zone, false historical dates and truncated boundaries
        // cannot prove a completed day. Keep only redacted review metadata, not
        // the unverified amount; the explicit flag is not a missing-count fact.
        fun rejected(reason:String)=HcPrepared(this,if(temporary) "" else encode(!provedClosedDay),reason,volatileStepReview=temporary)
        if(windowGap || !within(start,end)) return rejected("window")
        if(kind!=HcKind.STEPS || origin!=AGGREGATOR && origin!=PLATFORM) return rejected("identity")
        if(sample.rule!=(if(origin==PLATFORM) DailyStepRules.PLATFORM_RULE else DailyStepRules.RULE)) return rejected("aggregate-scope")
        if(version!=null && version !in 1..DailyStepRules.MAX_COUNT) return rejected("revision")
        val view=DailyStepRules.evaluate(sample,end)
        val day=when(view) {
            is DailyStepAssessment.Fact -> view.window
            is DailyStepAssessment.NoRecord -> view.window
            is DailyStepAssessment.Provisional -> view.window
            is DailyStepAssessment.Review -> return rejected(view.reason)
        }
        if(id!=day.identity(sample.rule)) return rejected("day-identity")
        if(view is DailyStepAssessment.Fact) {
            if(version==null) return rejected("revision")
            return HcPrepared(this,raw(),null,steps=view)
        }
        if(deleted) return rejected("delete-observation")
        return HcPrepared(this,"",null,steps=view)
    }
    companion object {
        const val PLATFORM="android.hc.steps"
        const val AGGREGATOR="fixture.aggregate"
        fun gap(index:Int,until:Instant):HcSteps {
            val t=SleepMoment(until,null,null)
            return HcSteps("gap","gap-$index",null,StepSample(LocalDate.of(2000,1,1),t,t,null,
                StepPresence.EXPLICIT_MISSING,"","",false,emptyList()),windowGap=true)
        }
    }
}

