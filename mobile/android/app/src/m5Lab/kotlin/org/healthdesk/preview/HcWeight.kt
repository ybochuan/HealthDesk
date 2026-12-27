package org.healthdesk.preview

import java.time.Instant
import java.time.ZoneId
import java.time.temporal.ChronoUnit
import org.json.JSONArray

/** Exact synthetic SDK representation, never an inferred manual measurement. */
internal data class HcWeight(
    val origin:String, val id:String, val version:Long?, val value:String, val unit:String,
    val precision:Int?, val at:Instant, val offset:Int?, val zone:String?, val deleted:Boolean=false,
    val kind:HcKind=HcKind.WEIGHT
) {
    fun raw()=JSONArray(listOf(origin,id,version,value,unit,precision,at.toString(),offset,zone,deleted,kind.name)).toString()

    fun issue(start:Instant,end:Instant):String? {
        if(kind!=HcKind.WEIGHT || origin.isBlank() || id.isBlank()) return "identity"
        if(deleted) return null
        if(version!=null && version !in 1..9007199254740991L) return "revision"
        val u=WeightUnit.entries.find { it.name==unit } ?: return "unit"
        if(!WeightFields.exactAmount(value,u) || precision!=value.substringAfter('.',"").length) return "precision"
        if(at<start || at>=end || at.nano%1000000!=0) return "window"
        if(offset==null || offset !in -1080..1080) return "offset"
        if(zone!=null && (zone !in ZoneId.getAvailableZoneIds() ||
                ZoneId.of(zone).rules.getOffset(at).totalSeconds!=offset*60)) return "zone"
        return null
    }
}

internal data class HcProgress(val active:Int,val deleted:Int,val review:Int,val pages:Int,
    val gap:Boolean,val rebuilt:Boolean)

internal data class WeightCursor(val scope:String,val token:String,val page:Int?,val change:Int,val serial:String=newId())

/** Each token freezes a baseline and an ordered catch-up stream. No system APIs. */
internal class WeightFeed(private val baseline:List<List<HcWeight>>,private val changes:List<List<HcWeight>>,
    val instance:String="synthetic-local",private var token:String="fixture-1") {
    val calls=mutableListOf<String>()
    var afterRead:()->Unit={}
    fun expire() { token=newId() }
    fun start(scope:String):WeightCursor {
        calls+="token"
        return WeightCursor(scope,token,0,0)
    }
    fun next(cursor:WeightCursor):Pair<List<HcWeight>,WeightCursor>? {
        val index=cursor.page
        calls+=if(index==null) "changes" else "read"
        if(cursor.token!=token) return null
        val rows=if(index!=null) baseline.getOrNull(index) else changes.getOrNull(cursor.change)
        val next=if(index!=null) cursor.copy(page=(index+1).takeIf { it<baseline.size },serial=newId())
            else cursor.copy(change=cursor.change+if(rows!=null) 1 else 0,serial=newId())
        afterRead()
        return rows.orEmpty().toList() to next
    }
    fun done(c:WeightCursor)=c.page==null && c.change>=changes.size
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
    beforeCommit:()->Unit={}):HcProgress {
    fun verify():HcWindow {
        if(member.slot!=Slot.A || member.spaceId!=owner.space || member.slot!=owner.slot ||
            permit.kind!=HcKind.WEIGHT || !lease.live()) refuse("session.locked")
        return auth.window(owner,permit,from,until)
    }
    val plan=verify()
    val start=plan.effectiveFrom ?: refuse("input.invalid")
    val store=member.sourceStore
    val source=JSONArray(listOf(owner.space,feed.instance,permit.kind.name)).toString()
    val scope="$start/$until"
    var saved=store.cursor(source)
    var rebuilt=reset || (saved!=null && saved.scope!=scope)
    verify()
    var current=saved?.takeUnless { rebuilt } ?: feed.start(scope)
    var pages=0
    repeat(128) {
        verify()
        val delta=current.page==null
        val response=feed.next(current)
        verify()
        if(response==null) {
            if(current.token==saved?.token) {
                rebuilt=true
                current=feed.start(scope)
                return@repeat
            }
            refuse("internal.unavailable")
        }
        val (rows,next)=response
        check(rows.size<=100)
        val prepared=rows.map { Triple(it,it.raw(),it.issue(start,until)) }
        lease.commit {
            auth.publishWeight(owner,permit) { recheck ->
                store.write(source,saved,next,prepared) {
                    beforeCommit()
                    if(!lease.live()) refuse("session.locked")
                    recheck()
                }
            }
        }
        pages++
        saved=next
        current=next
        if(delta && feed.done(next)) {
            verify()
            return store.progress(source,pages,plan.historyGap,rebuilt).also { verify() }
        }
    }
    refuse("internal.unavailable")
}
