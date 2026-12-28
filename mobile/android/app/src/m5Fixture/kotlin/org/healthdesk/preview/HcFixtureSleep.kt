package org.healthdesk.preview
import org.healthdesk.contract.SleepAssessment
import org.healthdesk.contract.SleepMoment
import org.healthdesk.contract.SleepRules
import org.healthdesk.contract.SleepStage
import java.time.Instant
import java.time.temporal.ChronoUnit
import org.json.JSONArray

internal class SleepFeed(baseline:List<List<HcSleep>>,changes:List<List<HcSleep>>,
    instance:String="synthetic-local",token:String="fixture-sleep-1"):PageFeed<HcSleep>(HcKind.SLEEP,baseline,changes,instance,token) {
    override fun scoped(row:HcSleep,index:Int,from:Instant,until:Instant)=
        if(row.within(from,until)) row else HcSleep.gap(index,until)
}

internal fun syntheticSleepFeed(until:Instant):SleepFeed {
    val end=until.truncatedTo(ChronoUnit.DAYS).minusSeconds(3600)
    val a=SleepMoment(end.minusSeconds(8*3600L),480,"Asia/Shanghai")
    val b=SleepMoment(end,480,"Asia/Shanghai")
    val r=HcSleep("fixture.watch","night-$end",1,a,b,listOf(SleepStage("light",a.instant,a.instant.plusSeconds(60)),
        SleepStage("unknown",b.instant.minusSeconds(120),b.instant)))
    val second=r.copy(origin="fixture.phone",start=b,end=b.copy(instant=end.plusSeconds(60)),stages=null)
    return SleepFeed(listOf(listOf(r,r),listOf(second)),
        listOf(listOf(r.copy(version=2,stages=null),second.copy(version=2,deleted=true),
            r.copy(id="review-$end",stages=listOf(SleepStage("unmapped",a.instant,b.instant))))),token=end.toString())
}

internal fun collectSleep(member:OpenMember,lease:MemberGate.ExperimentLease,owner:HcOwner,auth:HcAuthority,
    permit:HcAuthority.Permit,feed:SleepFeed,from:Instant,until:Instant,reset:Boolean=false,
    beforeCommit:()->Unit={}):HcProgress =
    collectSource(member,lease,owner,auth,permit,feed,from,until,reset,beforeCommit)
