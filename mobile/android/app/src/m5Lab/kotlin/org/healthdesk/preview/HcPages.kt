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

/** Each token freezes a baseline and an ordered catch-up stream. No system APIs. */
internal sealed class PageFeed<T:HcFact>(val kind:HcKind,private val baseline:List<List<T>>,private val changes:List<List<T>>,
    val instance:String="synthetic-local",@Volatile private var token:String="fixture-1") {
    protected abstract fun scoped(row:T,index:Int,from:Instant,until:Instant):T
    val calls=mutableListOf<String>()
    var afterRead:()->Unit={}
    @Synchronized fun expire() { token=newId() }
    @Synchronized fun <T> fence(expected:String,block:()->T):T {
        if(token!=expected) refuse("operation.conflict")
        return block()
    }
    @Synchronized fun start(scope:String,rebuilt:Boolean,gap:Boolean=false):HcCursor {
        calls+="token"
        return HcCursor(scope,token,0,0,reason=when {
            gap -> Rebuild.DISCONTINUITY
            rebuilt -> Rebuild.RESCAN
            else -> Rebuild.INITIAL
        })
    }
    fun next(cursor:HcCursor,start:Instant,end:Instant):Pair<List<T>,HcCursor>? {
        val index=cursor.page
        calls+=if(index==null) "changes" else "read"
        if(cursor.token!=token) return null
        val rows=if(index!=null) baseline.getOrNull(index) else changes.getOrNull(cursor.change)
        val next=if(index!=null) cursor.copy(page=(index+1).takeIf { it<baseline.size },serial=newId())
            else cursor.copy(change=cursor.change+if(rows!=null) 1 else 0,serial=newId())
        afterRead()
        // Simulate a provider signalling an out-of-scope result without disclosing it.
        return rows.orEmpty().mapIndexed { i,r ->
            scoped(r,i,start,end)
        } to next
    }
    fun done(c:HcCursor)=c.page==null && c.change>=changes.size
}

internal fun <T:HcFact> collectSource(member:OpenMember,lease:MemberGate.ExperimentLease,owner:HcOwner,auth:HcAuthority,
    permit:HcAuthority.Permit,feed:PageFeed<T>,from:Instant,until:Instant,reset:Boolean=false,
    beforeCommit:()->Unit={}):HcProgress {
    fun verify():HcWindow {
        if(member.slot!=Slot.A || member.spaceId!=owner.space || member.slot!=owner.slot ||
            permit.kind!=feed.kind || !lease.live()) refuse("session.locked")
        return auth.window(owner,permit,from,until)
    }
    val plan=verify()
    val start=plan.effectiveFrom ?: refuse("input.invalid")
    val firstReadableMs=start.toEpochMilli()+if(start.nano%1_000_000==0) 0 else 1
    val lastReadableMs=until.toEpochMilli()
    val store=member.sourceStore
    val source=JSONArray(listOf(owner.space,feed.instance,permit.kind.name)).toString()
    val scope="$start/$until"
    var saved=store.cursor(source)
    val changed=saved!=null && saved.scope!=scope
    val rebuilt=reset || changed
    val gap=changed || saved?.reason==Rebuild.DISCONTINUITY
    verify()
    var current=saved?.takeUnless { rebuilt } ?: feed.start(scope,rebuilt,gap)
    var pages=0
    // Observations about absent and in-progress days are not ledger facts.
    // Deduplicate only exact transient observations; no cross-source summation.
    val temporary=linkedMapOf<String,HcPrepared>()
    val conflicted=mutableSetOf<String>()
    var transientReview=false
    repeat(128) {
        verify()
        val delta=current.page==null
        val response=feed.next(current,start,until)
        verify()
        if(response==null) {
            if(current.token==saved?.token) {
                current=feed.start(scope,true,gap=true)
                temporary.clear();conflicted.clear();transientReview=false
                return@repeat
            }
            refuse("internal.unavailable")
        }
        val (rows,next)=response
        check(rows.size<=100)
        val prepared=rows.map { it.prepare(start,until) }
        lease.commit {
            auth.publishSource(owner,permit,feed.kind) { recheck ->
                feed.fence(next.token) {
                    store.write(source,saved,next,current.page==0,prepared,firstReadableMs,lastReadableMs) {
                        beforeCommit()
                        if(!lease.live()) refuse("session.locked")
                        feed.fence(next.token) { recheck() }
                    }
                }
            }
        }
        for(item in prepared.filter { it.transientStep }) {
            if(item.volatileStepReview) {
                transientReview=true
                continue
            }
            val id=item.row.id
            if(id in conflicted) continue
            val prior=temporary[id]
            if(prior!=null && prior.row.raw()!=item.row.raw()) {
                conflicted+=id;temporary.remove(id)
            } else temporary[id]=item
        }
        pages++
        saved=next
        current=next
        if(delta && feed.done(next)) {
            verify()
            val stored=store.progress(source,pages,plan.historyGap || next.reason==Rebuild.DISCONTINUITY,
                next.reason!=Rebuild.INITIAL,feed.kind)
            val provisional=temporary.values.mapNotNull { it.steps as? DailyStepAssessment.Provisional }
            val ambiguous=transientReview || conflicted.isNotEmpty() || provisional.size>1
            return stored.copy(stepNoRecord=temporary.values.count { it.steps is DailyStepAssessment.NoRecord },
                stepToday=provisional.singleOrNull()?.count?.takeUnless { ambiguous },
                stepTransientConflict=ambiguous).also { verify() }
        }
    }
    refuse("internal.unavailable")
}
