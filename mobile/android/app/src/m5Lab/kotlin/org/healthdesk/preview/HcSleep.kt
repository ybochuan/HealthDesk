package org.healthdesk.preview

import org.healthdesk.contract.SleepAssessment
import org.healthdesk.contract.SleepMoment
import org.healthdesk.contract.SleepRules
import org.healthdesk.contract.SleepStage
import java.time.Instant
import java.time.temporal.ChronoUnit
import org.json.JSONArray

/** Raw synthetic values (possibly malformed); only SleepRules may accept a stage interval. */
internal data class HcSleep(override val origin:String, override val id:String, override val version:Long?,
    val start:SleepMoment,val end:SleepMoment,val stages:List<SleepStage>?,override val deleted:Boolean=false,
    val kind:HcKind=HcKind.SLEEP,private val windowGap:Boolean=false):HcFact {
    private fun SleepMoment.fields()=listOf(instant.toString(),offsetMinutes,zoneId)
    override fun raw()=JSONArray(listOf(kind.name,origin,id,version,start.fields(),end.fields(),
        stages?.map { listOf(it.kind,it.start.toString(),it.end.toString()) },deleted,windowGap)).toString()
    override fun prepare(start:Instant,end:Instant):HcPrepared {
        val issue=identityIssue(start,end)
        if(issue!=null || deleted) return HcPrepared(this,raw(),issue)
        return when(val view=SleepRules.evaluate(this.start,this.end,stages)) {
            is SleepAssessment.Review -> HcPrepared(this,raw(),view.reason)
            is SleepAssessment.Valid -> if(view.wakeDate==null) HcPrepared(this,raw(),"wake-date")
                else HcPrepared(this,raw(),null,view)
        }
    }
    override fun issue(start:Instant,end:Instant):String?=prepare(start,end).issue
    private fun identityIssue(start:Instant,end:Instant):String? {
        if(windowGap || !within(start,end)) return "window"
        if(kind!=HcKind.SLEEP || origin.isBlank() || id.isBlank()) return "identity"
        if(version==null || version !in 1..9007199254740991L) return "revision"
        return null
    }
    // Do not release even ancillary or malformed out-of-window stage timestamps.
    fun within(from:Instant,until:Instant)=start.instant>=from && start.instant<until &&
        end.instant>=from && end.instant<=until && stages.orEmpty().all {
            it.start>=from && it.start<until && it.end>=from && it.end<=until
        }
    companion object {
        fun gap(index:Int,at:Instant):HcSleep {
            val t=SleepMoment(at,null,null)
            return HcSleep("gap","gap-$index",null,t,t,null,windowGap=true)
        }
    }
}

