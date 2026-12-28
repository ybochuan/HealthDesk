package org.healthdesk.preview
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.healthdesk.contract.*
import org.json.JSONArray
import org.json.JSONObject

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
