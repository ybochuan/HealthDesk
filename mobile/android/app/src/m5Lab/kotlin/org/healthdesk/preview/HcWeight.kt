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

internal data class HcProgress(val active:Int,val deleted:Int,val review:Int,val pages:Int,
    val gap:Boolean,val rebuilt:Boolean)

internal enum class Rebuild { INITIAL, RESCAN, DISCONTINUITY }

internal data class WeightCursor(val scope:String,val token:String,val page:Int?,val change:Int,val serial:String=newId(),val reason:Rebuild=Rebuild.INITIAL)

/** Each token freezes a baseline and an ordered catch-up stream. No system APIs. */
internal class WeightFeed(private val baseline:List<List<HcWeight>>,private val changes:List<List<HcWeight>>,
    val instance:String="synthetic-local",@Volatile private var token:String="fixture-1") {
    val calls=mutableListOf<String>()
    var afterRead:()->Unit={}
    @Synchronized fun expire() { token=newId() }
    @Synchronized fun <T> fence(expected:String,block:()->T):T {
        if(token!=expected) refuse("operation.conflict")
        return block()
    }
    @Synchronized fun start(scope:String,rebuilt:Boolean,gap:Boolean=false):WeightCursor {
        calls+="token"
        return WeightCursor(scope,token,0,0,reason=when {
            gap -> Rebuild.DISCONTINUITY
            rebuilt -> Rebuild.RESCAN
            else -> Rebuild.INITIAL
        })
    }
    fun next(cursor:WeightCursor,start:Instant,end:Instant):Pair<List<HcWeight>,WeightCursor>? {
        val index=cursor.page
        calls+=if(index==null) "changes" else "read"
        if(cursor.token!=token) return null
        val rows=if(index!=null) baseline.getOrNull(index) else changes.getOrNull(cursor.change)
        val next=if(index!=null) cursor.copy(page=(index+1).takeIf { it<baseline.size },serial=newId())
            else cursor.copy(change=cursor.change+if(rows!=null) 1 else 0,serial=newId())
        afterRead()
        // Simulate a provider signalling an out-of-scope result without disclosing it.
        return rows.orEmpty().mapIndexed { i,r ->
            if(r.at>=start && r.at<end) r else HcWeight("gap","gap-$i",null,"","",null,end,null,null)
        } to next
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
    val changed=saved!=null && saved.scope!=scope
    val rebuilt=reset || changed
    val gap=changed || saved?.reason==Rebuild.DISCONTINUITY
    verify()
    var current=saved?.takeUnless { rebuilt } ?: feed.start(scope,rebuilt,gap)
    var pages=0
    repeat(128) {
        verify()
        val delta=current.page==null
        val response=feed.next(current,start,until)
        verify()
        if(response==null) {
            if(current.token==saved?.token) {
                current=feed.start(scope,true,gap=true)
                return@repeat
            }
            refuse("internal.unavailable")
        }
        val (rows,next)=response
        check(rows.size<=100)
        val prepared=rows.map { Triple(it,it.raw(),it.issue(start,until)) }
        lease.commit {
            auth.publishWeight(owner,permit) { recheck ->
                feed.fence(next.token) {
                    store.write(source,saved,next,current.page==0,prepared) {
                        beforeCommit()
                        if(!lease.live()) refuse("session.locked")
                        feed.fence(next.token) { recheck() }
                    }
                }
            }
        }
        pages++
        saved=next
        current=next
        if(delta && feed.done(next)) {
            verify()
            return store.progress(source,pages,plan.historyGap || next.reason==Rebuild.DISCONTINUITY,
                next.reason!=Rebuild.INITIAL).also { verify() }
        }
    }
    refuse("internal.unavailable")
}
