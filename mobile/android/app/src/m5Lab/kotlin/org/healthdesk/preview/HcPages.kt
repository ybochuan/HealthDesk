package org.healthdesk.preview

import java.time.Instant
import org.healthdesk.contract.DailyStepAssessment
import org.json.JSONArray

/** A source fact, not a manual measurement or an outbox row. */
internal sealed interface HcFact {
    val origin:String
    val id:String
    val version:Long?
    val deleted:Boolean
    fun raw():String
    fun issue(start:Instant,end:Instant):String?
    fun prepare(start:Instant,end:Instant)=HcPrepared(this,raw(),issue(start,end))
}

internal data class HcSdkIdentity(val clientId:String?)

internal data class HcPrepared(val row:HcFact,val raw:String,val issue:String?,
    val sleep:org.healthdesk.contract.SleepAssessment.Valid?=null,
    val steps:DailyStepAssessment?=null,val volatileStepReview:Boolean=false,
    val sdkIdentity:HcSdkIdentity?=null) {
    val transientStep get()=steps is DailyStepAssessment.NoRecord || steps is DailyStepAssessment.Provisional || volatileStepReview
}

internal data class HcProgress(val active:Int,val deleted:Int,val review:Int,val pages:Int,
    val gap:Boolean,val rebuilt:Boolean,val stepZero:Int=0,val stepMissing:Int=0,
    val stepNoRecord:Int=0,val stepToday:Long?=null,val stepTransientConflict:Boolean=false,
    val stepIncompleteSources:Int=0,val stepAggregateGaps:Int=0)

internal enum class Rebuild { INITIAL, RESCAN, DISCONTINUITY }

internal data class HcCursor(val scope:String,val token:String,val page:Int?,val change:Int,val serial:String=newId(),val reason:Rebuild=Rebuild.INITIAL)

