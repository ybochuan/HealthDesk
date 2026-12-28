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

