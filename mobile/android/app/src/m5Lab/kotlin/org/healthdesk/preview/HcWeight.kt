package org.healthdesk.preview

import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.json.JSONArray

/** Exact synthetic SDK representation, never an inferred manual measurement. */
internal data class HcWeight(
    override val origin:String, override val id:String, override val version:Long?, val value:String, val unit:String,
    val precision:Int?, val at:Instant, val offset:Int?, val zone:String?, override val deleted:Boolean=false,
    val kind:HcKind=HcKind.WEIGHT
):HcFact {
    override fun raw()=JSONArray(listOf(origin,id,version,value,unit,precision,at.toString(),offset,zone,deleted,kind.name)).toString()

    override fun issue(start:Instant,end:Instant):String? {
        if(kind!=HcKind.WEIGHT || origin.isBlank() || id.isBlank()) return "identity"
        if(at<start || at>=end) return "window"
        if(version!=null && version !in 1..9007199254740991L) return "revision"
        if(deleted) return null
        val u=WeightUnit.entries.find { it.name==unit } ?: return "unit"
        if(!WeightFields.exactAmount(value,u) || precision!=value.substringAfter('.',"").length) return "precision"
        if(at.nano%1000000!=0) return "precision"
        if(offset==null || offset !in -1080..1080) return "offset"
        if(zone!=null && (zone !in ZoneId.getAvailableZoneIds() ||
                ZoneId.of(zone).rules.getOffset(at).totalSeconds!=offset*60)) return "zone"
        return null
    }
}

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
