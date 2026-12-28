package org.healthdesk.preview

import android.content.Context
import android.os.Build
import android.os.SystemClock
import androidx.compose.runtime.*
import java.time.Instant
import java.time.temporal.ChronoUnit
import org.healthdesk.contract.Failure

internal enum class HcScenario { ALL, MISSING, UPDATE, WEIGHT_ONLY }

/** UI only sees a neutral projection and sends explicit intents. The provider,
 * request, permit and actual member identity remain on the member worker. */
internal class HcLabController(private val gate:MemberGate,ctx:Context,private val epoch:Long) {
    init {
        require(ctx.packageName=="org.healthdesk.preview.m5" && Build.VERSION.SDK_INT==36 &&
            Build.MODEL.startsWith("sdk_gphone"))
    }
    private data class Planned(val permit:HcAuthority.Permit,val value:HcWindow)
    private class Session(val owner:HcOwner,val provider:SyntheticHcProvider,val authority:HcAuthority) {
        var pending:HcAuthority.Request?=null
        val permits=mutableMapOf<HcKind,HcAuthority.Permit>()
        var window:Planned?=null
    }
    private data class View(val projection:HcProjection,val pending:HcKind?,val window:HcWindow?,val progress:HcProgress?,val scanKind:HcKind?)
    @Volatile private var closed=false
    @Volatile private var session:Session?=null
    var scanKind by mutableStateOf<HcKind?>(null);private set
    var busy by mutableStateOf(false);private set
    var projection by mutableStateOf<HcProjection?>(null);private set
    var pending by mutableStateOf<HcKind?>(null);private set
    var window by mutableStateOf<HcWindow?>(null);private set
    var progress by mutableStateOf<HcProgress?>(null);private set
    var failure by mutableStateOf<Failure?>(null);private set

    private fun device(s:HcScenario)=HcDevice(36,0,when(s) {
        HcScenario.MISSING -> HcAvailability.UNAVAILABLE
        HcScenario.UPDATE -> HcAvailability.UPDATE_REQUIRED
        else -> HcAvailability.AVAILABLE
    },if(s==HcScenario.WEIGHT_ONLY) setOf(HcKind.WEIGHT) else HcKind.entries.toSet())

    private fun work(scan:Boolean=false,reset:Boolean=false,action:(Session)->Unit) {
        if(closed || busy) return
        busy=true;failure=null;progress=null
        gate.experiment(epoch,{ member,lease ->
            if(closed || !lease.live()) refuse("session.locked")
            val owner=HcOwner(member.spaceId,member.slot,epoch)
            val s=session ?: run {
                val p=SyntheticHcProvider(device(HcScenario.ALL))
                Session(owner,p,HcAuthority(owner,p,SystemClock::elapsedRealtime,Instant::now) { !closed && lease.live() })
                    .also { if(closed) refuse("session.locked");session=it }
            }
            if(s.owner!=owner || closed || !lease.live()) refuse("session.locked")
            try {
                action(s)
                val result=if(scan) {
                    val plan=checkNotNull(s.window)
                    when(plan.permit.kind) {
                        HcKind.WEIGHT -> collectWeight(member,lease,owner,s.authority,plan.permit,syntheticWeightFeed(plan.value.until),
                            plan.value.requestedFrom,plan.value.until,reset)
                        HcKind.SLEEP -> collectSleep(member,lease,owner,s.authority,plan.permit,syntheticSleepFeed(plan.value.until),
                            plan.value.requestedFrom,plan.value.until,reset)
                        HcKind.STEPS -> collectSteps(member,lease,owner,s.authority,plan.permit,syntheticStepsFeed(plan.value.until),
                            plan.value.requestedFrom,plan.value.until,reset)
                    }
                } else null
                // Never re-display a prior history plan after provider generation or
                // member authority changes. The plan contains no record values.
                val verified=s.window?.let { old ->
                    s.authority.window(owner,old.permit,old.value.requestedFrom,old.value.until)
                }
                val info=s.authority.inspect(owner)
                if(s.window?.let { info.types[it.permit.kind]!=HcAccess.READY }==true) s.window=null
                View(info,s.pending?.kind,verified.takeIf { s.window!=null },result.takeIf { s.window!=null },s.window?.permit?.kind).also {
                    if(closed || !lease.live()) refuse("session.locked")
                }
            } catch(e:Exception) {
                // Failure must not leave an old READY projection or stale window.
                s.window=null
                s.pending?.let { runCatching { s.authority.cancel(owner,it) } }
                s.pending=null
                if(e is LocalFailure) throw e
                refuse("internal.unavailable")
            }
        }) { r ->
            if(closed) return@experiment
            busy=false
            r.fold({ projection=it.projection;pending=it.pending;window=it.window;progress=it.progress;scanKind=it.scanKind },
                { failure=(it as? LocalFailure)?.failure ?: Failure.local("internal.unavailable")
                    projection=null;pending=null;window=null })
        }
    }

    fun refresh()=work { }
    fun begin(kind:HcKind)=work { s ->
        s.window=null
        s.pending=s.authority.begin(s.owner,kind)
    }
    fun decide(approved:Boolean)=work { s ->
        val original=checkNotNull(s.pending)
        s.pending=null
        val p=s.authority.resolve(s.owner,original,approved)
        if(p!=null) s.permits[p.kind]=p else s.permits.remove(original.kind)
        s.window=null
    }
    fun cancel()=work { s ->
        val original=checkNotNull(s.pending)
        s.pending=null
        s.authority.cancel(s.owner,original)
    }
    fun revoke(kind:HcKind)=work { s ->
        s.authority.revoke(s.owner,kind)
        s.permits.remove(kind)
        s.window=null
    }
    fun scenario(next:HcScenario)=work { s ->
        // Never allow simulated provider control for a caregiver, even if UI is bypassed.
        if(s.owner.slot!=Slot.A) refuse("input.invalid")
        s.pending?.let { s.authority.cancel(s.owner,it) };s.pending=null
        s.permits.clear();s.window=null
        s.provider.change(device(next))
    }
    fun history(kind:HcKind)=work { s ->
        val now=Instant.now()
        val permit=checkNotNull(s.permits[kind])
        s.window=Planned(permit,s.authority.window(s.owner,permit,now.minus(45,ChronoUnit.DAYS),now))
    }
    fun scan(reset:Boolean)=work(scan=true,reset=reset) { s ->
        val plan=checkNotNull(s.window)
        if(plan.permit!==s.permits[plan.permit.kind]) refuse("session.locked")
    }
    fun dispose() {
        closed=true
        session?.authority?.close()
        session=null
        projection=null;pending=null;window=null
        failure=null;busy=false;progress=null
    }
}
