package org.healthdesk.preview

import java.time.Instant
import java.time.temporal.ChronoUnit

// Synthetic-only domain boundary. No Android health permission or OS data API.
internal enum class HcKind { WEIGHT, SLEEP, STEPS }
internal enum class HcAvailability { AVAILABLE, UNAVAILABLE, UPDATE_REQUIRED }
internal enum class HcAccess { FORBIDDEN, UNAVAILABLE, UPDATE_REQUIRED, UNSUPPORTED, NEEDS_PERMISSION, DENIED, REVOKED, READY }

internal data class HcOwner(val space:String,val slot:Slot,val epoch:Long) {
    init { sourceInstance(space);require(epoch>0) }
}
internal data class HcDevice(val api:Int,val extension:Int,val availability:HcAvailability,val supported:Set<HcKind>) {
    init { require(api>=0 && extension>=0) }
}
internal data class HcProjection(val api:Int?,val extension:Int?,val types:Map<HcKind,HcAccess>,
    val nativeStepPrerequisites:Boolean?=null, val optionalFeatures:List<Int>?=null)
internal data class HcWindow(val requestedFrom:Instant,val effectiveFrom:Instant?,val until:Instant,val historyGap:Boolean)

internal enum class HcPermissionState { NEVER, GRANTED, DENIED, REVOKED }
internal data class HcPermission(val state:HcPermissionState,val generation:Long,val firstGranted:Instant?)

internal data class HcSnapshot(val device:HcDevice,val permissions:Map<HcKind,HcPermission>) {
    fun permission(kind:HcKind)=permissions.getValue(kind)
}

/** Adapter reports an atomic, immutable synthetic capability + permission snapshot;
 * the domain never assumes SDK/extension means a feature. Decisions are CAS by type. */
internal interface HcProvider {
    fun snapshot():HcSnapshot
    fun decide(kind:HcKind,approved:Boolean,now:Instant,expectedDevice:HcDevice,expectedGeneration:Long):HcPermission
    fun revoke(kind:HcKind)
}

/** A deterministic provider, with no record reads in 05a and no real permission methods. */
internal class SyntheticHcProvider(device:HcDevice):HcProvider {
    private var device=device.copy(supported=device.supported.toSet())
    private val permissions=HcKind.entries.associateWith {
        HcPermission(HcPermissionState.NEVER,0,null)
    }.toMutableMap()
    var probes=0;private set
    var permissionChecks=0;private set
    var decisions=0;private set
    var revocations=0;private set
    var capabilityChanges=0;private set
    // Local authorization fence only. No record or cursor I/O under the lease.
    @Synchronized fun <T> fence(p:HcAuthority.Permit, block:()->T):T {
        fun verify() {
            if(device!=p.device || permissions[p.kind]!=HcPermission(HcPermissionState.GRANTED,p.generation,p.firstGranted))
                refuse("session.locked")
        }
        verify()
        return block()
    }
    @Synchronized override fun snapshot():HcSnapshot {
        probes++;permissionChecks+=HcKind.entries.size
        return HcSnapshot(device,permissions.toMap())
    }
    @Synchronized override fun decide(kind:HcKind,approved:Boolean,now:Instant,
        expectedDevice:HcDevice,expectedGeneration:Long):HcPermission {
        val before=permissions.getValue(kind)
        if(device!=expectedDevice || before.generation!=expectedGeneration || device.api!=36 ||
            device.availability!=HcAvailability.AVAILABLE || kind !in device.supported) refuse("session.locked")
        decisions++
        return HcPermission(if(approved) HcPermissionState.GRANTED else HcPermissionState.DENIED,
            Math.addExact(before.generation,1),before.firstGranted ?: now.takeIf { approved }).also { permissions[kind]=it }
    }
    @Synchronized override fun revoke(kind:HcKind) {
        val before=permissions.getValue(kind)
        revocations++
        permissions[kind]=before.copy(state=HcPermissionState.REVOKED,generation=Math.addExact(before.generation,1))
    }
    @Synchronized fun change(next:HcDevice) {
        // Temporary capability change within the same simulated installation.
        // First-grant history stays fixed; actual reinstall is a distinct unimplemented gate.
        capabilityChanges++
        HcKind.entries.forEach(::revoke)
        device=next.copy(supported=next.supported.toSet())
    }
}

/** Additional source authority, subordinate to the real MemberGate lease.
 * Requests and permits are opaque object identities and cannot survive close,
 * source permission generation, or an independent member/session. */
internal class HcAuthority(
    private val owner:HcOwner,private val provider:HcProvider,
    private val elapsed:()->Long,private val clock:()->Instant,private val live:()->Boolean
):AutoCloseable {
    internal class Request internal constructor(val kind:HcKind,internal val created:Long,
        internal val device:HcDevice,internal val permissionGeneration:Long)
    internal class Permit internal constructor(val kind:HcKind,internal val generation:Long,
        internal val firstGranted:Instant,internal val device:HcDevice)

    private val grants=mutableMapOf<HcKind,Permit>()
    private var pending:Request?=null
    private var closed=false

    private fun current(actor:HcOwner) {
        if(closed || actor!=owner || !live()) refuse("session.locked")
    }
    private fun self(actor:HcOwner) {
        current(actor)
        if(owner.slot!=Slot.A) refuse("input.invalid")
    }
    private fun availability(d:HcDevice,kind:HcKind):HcAccess? = when {
        d.api!=36 || d.availability==HcAvailability.UNAVAILABLE -> HcAccess.UNAVAILABLE
        d.availability==HcAvailability.UPDATE_REQUIRED -> HcAccess.UPDATE_REQUIRED
        kind !in d.supported -> HcAccess.UNSUPPORTED
        else -> null
    }
    private fun state(d:HcDevice,kind:HcKind,p:HcPermission):HcAccess = when {
        p.state==HcPermissionState.REVOKED -> HcAccess.REVOKED
        p.state==HcPermissionState.DENIED -> HcAccess.DENIED
        p.state==HcPermissionState.GRANTED && grants[kind]?.let { it.generation==p.generation && it.device==d }==true -> HcAccess.READY
        else -> HcAccess.NEEDS_PERMISSION
    }

    @Synchronized fun inspect(actor:HcOwner):HcProjection {
        current(actor)
        if(owner.slot!=Slot.A) return HcProjection(null,null,HcKind.entries.associateWith { HcAccess.FORBIDDEN })
        val before=provider.snapshot()
        val d=before.device
        val result=HcKind.entries.associateWith { kind -> availability(d,kind) ?: state(d,kind,before.permission(kind)) }
        current(actor)
        if(provider.snapshot()!=before) refuse("session.locked")
        return HcProjection(d.api,d.extension,result)
    }

    @Synchronized fun begin(actor:HcOwner,kind:HcKind):Request {
        self(actor)
        if(pending!=null) refuse("input.invalid")
        val before=provider.snapshot()
        val d=before.device
        if(availability(d,kind)!=null) refuse("internal.unavailable")
        val p=before.permission(kind)
        if(state(d,kind,p)==HcAccess.READY) refuse("input.invalid")
        val now=elapsed()
        if(now<0) refuse("internal.unavailable")
        self(actor)
        val after=provider.snapshot()
        if(after.device!=d || after.permission(kind)!=p) refuse("session.locked")
        return Request(kind,now,d,p.generation).also { pending=it }
    }

    @Synchronized fun cancel(actor:HcOwner,request:Request) {
        self(actor)
        if(pending!==request) refuse("session.locked")
        pending=null
    }

    @Synchronized fun resolve(actor:HcOwner,request:Request,approved:Boolean):Permit? {
        self(actor)
        if(pending!==request) refuse("session.locked")
        pending=null // even a denied or expired request is consumed only once
        if(elapsed()-request.created !in 0L until 60000L) refuse("session.locked")
        val before=provider.snapshot()
        val d=before.device
        if(d!=request.device || availability(d,request.kind)!=null ||
            before.permission(request.kind).generation!=request.permissionGeneration) refuse("session.locked")
        val at=clock()
        self(actor)
        // Atomic fake provider decision prevents a revoked generation from being
        // implicitly approved if the provider changed after the initial snapshot.
        val outcome=provider.decide(request.kind,approved,at,d,request.permissionGeneration)
        self(actor)
        val after=provider.snapshot()
        if(after.device!=d || after.permission(request.kind)!=outcome ||
            outcome.generation<=request.permissionGeneration) refuse("session.locked")
        if(!approved) {
            if(outcome.state!=HcPermissionState.DENIED) refuse("internal.unavailable")
            grants.remove(request.kind);return null
        }
        if(outcome.state!=HcPermissionState.GRANTED || outcome.firstGranted==null) refuse("internal.unavailable")
        return Permit(request.kind,outcome.generation,outcome.firstGranted,d).also { grants[it.kind]=it }
    }

    @Synchronized fun revoke(actor:HcOwner,kind:HcKind) {
        self(actor)
        if(pending?.kind==kind) pending=null
        grants.remove(kind)
        provider.revoke(kind)
        self(actor)
    }

    @Synchronized fun window(actor:HcOwner,permit:Permit,from:Instant,until:Instant):HcWindow {
        self(actor)
        if(grants[permit.kind]!==permit) refuse("session.locked")
        val before=provider.snapshot()
        val d=before.device
        val p=before.permission(permit.kind)
        if(d!=permit.device || availability(d,permit.kind)!=null || p.state!=HcPermissionState.GRANTED ||
            p.generation!=permit.generation || p.firstGranted!=permit.firstGranted) refuse("session.locked")
        val now=clock()
        if(from>=until || until>now) refuse("input.invalid")
        val floor=permit.firstGranted.minus(30,ChronoUnit.DAYS)
        val begin=maxOf(from,floor).takeIf { it<until }
        self(actor)
        val after=provider.snapshot()
        if(after.device!=d || after.permission(permit.kind)!=p) refuse("session.locked")
        return HcWindow(from,begin,until,from<floor)
    }

    @Synchronized fun <T> publishSource(actor:HcOwner,p:Permit,expected:HcKind,block:(()->Unit)->T):T {
        fun verify() {
            self(actor)
            if(expected !in setOf(HcKind.WEIGHT,HcKind.SLEEP,HcKind.STEPS) || p.kind!=expected || grants[p.kind]!==p) refuse("session.locked")
        }
        verify()
        val local=provider as? SyntheticHcProvider ?: refuse("internal.unavailable")
        return local.fence(p) { block { verify();local.fence(p) {} } }
    }

    @Synchronized override fun close() {
        closed=true
        pending=null
        grants.clear()
    }
}
