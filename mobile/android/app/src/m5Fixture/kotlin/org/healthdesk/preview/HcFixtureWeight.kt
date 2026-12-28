package org.healthdesk.preview
import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.json.JSONArray

internal class WeightFeed(baseline:List<List<HcWeight>>,changes:List<List<HcWeight>>,
    instance:String="synthetic-local",token:String="fixture-1"):PageFeed<HcWeight>(HcKind.WEIGHT,baseline,changes,instance,token) {
    override fun scoped(row:HcWeight,index:Int,from:Instant,until:Instant)=
        if(row.at>=from && row.at<until) row else HcWeight("gap","gap-$index",null,"","",null,until,null,null)
}

internal fun syntheticWeightFeed(end:Instant):WeightFeed {
    val day=end.truncatedTo(ChronoUnit.DAYS)
    val row=HcWeight("fixture.scale","sample-$day",1,"61.200","kg",3,day.minusSeconds(3600),0,"UTC")
    return WeightFeed(listOf(listOf(row),listOf(row.copy(origin="fixture.phone"))),
        listOf(listOf(row.copy(version=2,value="61.300"),row.copy(id="uncertain-$day",precision=null))),
        token=day.toString())
}

internal fun collectWeight(member:OpenMember,lease:MemberGate.ExperimentLease,owner:HcOwner,auth:HcAuthority,
    permit:HcAuthority.Permit,feed:WeightFeed,from:Instant,until:Instant,reset:Boolean=false,
    beforeCommit:()->Unit={}):HcProgress =
    collectSource(member,lease,owner,auth,permit,feed,from,until,reset,beforeCommit)
