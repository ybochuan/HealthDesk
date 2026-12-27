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

internal class StepsFeed(baseline:List<List<HcSteps>>,changes:List<List<HcSteps>>,
    instance:String="synthetic-local",token:String="fixture-steps-1"):PageFeed<HcSteps>(HcKind.STEPS,baseline,changes,instance,token) {
    override fun scoped(row:HcSteps,index:Int,from:Instant,until:Instant)=
        if(row.within(from,until)) row else HcSteps.gap(index,until)
}

internal fun syntheticStepsFeed(until:Instant):StepsFeed {
    val zone="Asia/Shanghai"
    val today=until.atZone(ZoneId.of(zone)).toLocalDate()
    val sources=listOf(StepOrigin("fixture.android",null,StepOriginKind.NATIVE_PHONE,1,zone),
        StepOrigin("fixture.vendor","fixture-watch-spn",StepOriginKind.VENDOR_APP,2,zone))
    fun row(offset:Long,value:Long?,presence:StepPresence=StepPresence.VALUE,version:Long?=1):HcSteps {
        val day=checkNotNull(DailyStepRules.window(today.minusDays(offset),zone))
        val end=if(presence==StepPresence.PROVISIONAL) SleepMoment(until.truncatedTo(ChronoUnit.MILLIS),
            ZoneId.of(zone).rules.getOffset(until).totalSeconds/60,zone) else day.end
        val sample=StepSample(day.date,day.start,end,value,presence,"count",DailyStepRules.RULE,true,
            if(presence==StepPresence.NO_RECORD) emptyList() else sources)
        return HcSteps(HcSteps.AGGREGATOR,day.id,version,sample)
    }
    val zero=row(1,0)
    val missing=row(2,null,StepPresence.EXPLICIT_MISSING)
    val total=row(3,550)
    val old=row(4,350)
    val absence=row(5,null,StepPresence.NO_RECORD,null)
    val incomplete=row(6,420).let { it.copy(sample=it.sample.copy(completeSources=false)) }
    val provisional=row(0,237,StepPresence.PROVISIONAL,null).takeIf { it.sample.start.instant<it.sample.end.instant }
    return StepsFeed(listOf(listOf(zero,zero,missing),listOf(total,old,absence,incomplete)+listOfNotNull(provisional)),
        listOf(listOf(total.copy(version=2,sample=total.sample.copy(value=600)),old.copy(version=2,deleted=true))),
        token=today.toString())
}

internal fun collectSteps(member:OpenMember,lease:MemberGate.ExperimentLease,owner:HcOwner,auth:HcAuthority,
    permit:HcAuthority.Permit,feed:StepsFeed,from:Instant,until:Instant,reset:Boolean=false,
    beforeCommit:()->Unit={}):HcProgress =
    collectSource(member,lease,owner,auth,permit,feed,from,until,reset,beforeCommit)
