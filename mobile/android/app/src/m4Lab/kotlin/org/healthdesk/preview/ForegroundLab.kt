package org.healthdesk.preview

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.LinkProperties
import android.os.Build
import androidx.compose.runtime.*
import org.healthdesk.contract.*
import org.healthdesk.preview.transport.r3.*
import java.io.File
import java.net.Socket
import java.time.Instant
import java.time.LocalDate

internal fun nearbyAllowed(c:Context) =
    c.checkSelfPermission(Manifest.permission.NEARBY_WIFI_DEVICES) == PackageManager.PERMISSION_GRANTED

/** The experiment uses only the chosen emulator's current network and host-loopback alias.
 * Revocation closes the currently tracked socket; a request already accepted is not undone. */
private class NetworkFence(private val context: Context) : AutoCloseable {
    private val manager = context.getSystemService(ConnectivityManager::class.java)
    private val network = checkNotNull(manager.activeNetwork)
    @Volatile private var valid = true
    private var socket: Socket? = null
    private val initialLink = manager.getLinkProperties(network)
    private fun transports(caps: NetworkCapabilities?) = listOf(
        NetworkCapabilities.TRANSPORT_WIFI, NetworkCapabilities.TRANSPORT_CELLULAR,
        NetworkCapabilities.TRANSPORT_ETHERNET, NetworkCapabilities.TRANSPORT_VPN,
        NetworkCapabilities.TRANSPORT_BLUETOOTH, NetworkCapabilities.TRANSPORT_WIFI_AWARE,
        NetworkCapabilities.TRANSPORT_USB
    ).filter { caps?.hasTransport(it)==true }
    private val initialTransports = transports(manager.getNetworkCapabilities(network))
    private val callback = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(n: Network) { if (n != network) invalidate() }
        override fun onLost(n: Network) { if (n == network) invalidate() }
        override fun onCapabilitiesChanged(n: Network, caps: NetworkCapabilities) {
            if (n != network || transports(caps) != initialTransports) invalidate()
        }
        override fun onLinkPropertiesChanged(n: Network, link: LinkProperties) {
            if (n != network || link != initialLink) invalidate()
        }
    }
    init {
        check(nearbyAllowed(context))
        manager.registerDefaultNetworkCallback(callback)
    }
    fun live(): Boolean = valid && nearbyAllowed(context) && manager.activeNetwork == network &&
        manager.getLinkProperties(network)==initialLink &&
        transports(manager.getNetworkCapabilities(network))==initialTransports
    @Synchronized fun track(s: Socket) {
        check(live() && socket == null)
        network.bindSocket(s)
        check(live())
        socket = s
    }
    @Synchronized fun untrack(s: Socket) { if (socket === s) socket = null }
    @Synchronized private fun invalidate() {
        valid = false
        runCatching { socket?.close() }
        socket = null
    }
    override fun close() {
        invalidate()
        runCatching { manager.unregisterNetworkCallback(callback) }
    }
}

/** UI receives projections and opaque state; fixture transport credentials never leave this controller.
 * Scope is supplied independently by the synthetic desktop. Not a real pairing/QR provisioner. */
internal class ForegroundLab(private val gate: MemberGate, private val ctx: Context, private val epoch: Long) {
    private class Offer(val invite: Invite, val approval: ApprovedWeight, val channel: LabChannel,
                        val row: WeightVersion?, val prior: PreviousTransfer?, val fence: NetworkFence,
                        val confirmedCode: String, val deadline: Long, val keyRun:String)
    private class ResumeOffer(val locator:ResumeWindowLocator,val anchor:WeightAnchor,
                              val prior:PreviousTransfer,val channel:LabChannel,
                              val fence:NetworkFence,val deadline:Long,val code:String)
    private val consent = OneShotConsent()
    @Volatile private var closed = false
    @Volatile private var fence: NetworkFence? = null
    private var offer: Offer? = null
    private var resumeOffer:ResumeOffer?=null
    private var previous: PreviousTransfer? = null
    private var bearer: String? = null
    private var pendingPair: OriginalPair? = null
    private var permit: OneShotConsent.Preview? = null
    private var identity: String? = null

    enum class Step { START, LOCAL, LOADING, SCOPE, PAIR_PENDING, PAIR_UNKNOWN, PAIR_EXPIRED, FROZEN, ABANDONED, WAITING, COOLDOWN, PAUSED, COMMITTED, REJECTED, FAILED, CANCELLED, NO_RECORD }
    var step by mutableStateOf(Step.START); private set
    var info by mutableStateOf(""); private set
    var record by mutableStateOf(""); private set
    var receipt by mutableStateOf(""); private set
    var bindingInfo by mutableStateOf(""); private set
    var pendingReview by mutableStateOf(false); private set
    data class LocalProjection(val batch:String,val binding:String,val state:DeliveryState,val legacy:Boolean,val paused:Boolean,val cooling:Boolean)
    var originals by mutableStateOf<List<LocalProjection>>(emptyList()); private set
    private var localRows=emptyList<PreviousTransfer>()

    fun inspectLocal() {
        if(closed || step !in setOf(Step.START,Step.LOCAL)) return
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease -> member.originalTransfers(null,lease::live) }) { r ->
            if(closed) return@experiment
            r.fold({ rows ->
                localRows=rows
                originals=rows.map { LocalProjection(it.key.batch+" · "+it.key.digest,it.key.binding+" / "+it.key.generation,it.state,it.grant.anchor==null,it.paused,it.cooling) }
                step=Step.LOCAL
            },{ step=Step.FAILED })
        }
    }
    fun cancelLocal(index:Int) {
        if(closed || step!=Step.LOCAL) return
        val old=localRows.getOrNull(index) ?: return
        if(old.state!=DeliveryState.FROZEN) return
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            check(!closed && lease.live())
            // Re-read exact row and state under the current member gate.
            val current=member.originalTransfers(null,lease::live).single { it.key==old.key }
            check(current==old && current.state==DeliveryState.FROZEN)
            val box=member.outbox(current.grant) { !closed && lease.live() }
            lease.commit { box.cancel(current.key) }
        }) { r ->
            if(closed) return@experiment
            if(r.isSuccess) { step=Step.LOCAL;inspectLocal() }
            else step=Step.FAILED
        }
    }

    private fun action(id: String) {
        identity = id
        permit = consent.preview(epoch,id)
    }
    private fun accept(): Boolean {
        val handle = permit ?: return false
        val id = identity ?: return false
        if (!consent.consume(handle,epoch,id)) return false
        permit = null
        identity = null
        return !closed
    }
    private fun status(p: PreviousTransfer) {
        previous = p
        record = "" // Never present the current revision as a recovered frozen batch.
        receipt = p.key.batch + " · " + p.key.digest
        bindingInfo=p.key.binding+" / "+p.key.generation
        pendingReview=p.state==DeliveryState.PENDING
        step = when(p.state) {
            DeliveryState.FROZEN -> Step.ABANDONED
            DeliveryState.PENDING, DeliveryState.IN_FLIGHT, DeliveryState.UNKNOWN -> when {
                p.paused -> Step.PAUSED
                p.cooling -> Step.COOLDOWN
                else -> Step.WAITING
            }
            DeliveryState.COMMITTED -> Step.COMMITTED
            DeliveryState.REJECTED -> Step.REJECTED
            DeliveryState.CANCELLED -> Step.CANCELLED
        }
        if (step in setOf(Step.ABANDONED,Step.WAITING)) {
            val r=resumeOffer
            action(if(r==null) "original|"+p.key else "resume|"+r.locator.nonce+"|"+r.anchor.digest()+"|"+p.key)
        }
    }

    // Fixed laboratory files, not SAF, intents, user supplied URLs or real archives.
    private fun read(name:String,slot:Slot,limit:Int):ByteArray {
        require(ctx.packageName=="org.healthdesk.preview.m4" && Build.MODEL.startsWith("sdk_gphone"))
        val file=File(ctx.filesDir,"ui-"+slot.name+"-"+name)
        require(file.isFile && file.length() in 1L..limit.toLong() && !java.nio.file.Files.isSymbolicLink(file.toPath()))
        return file.readBytes().also { require(it.size in 1..limit) }
    }
    private fun readOffer(member: OpenMember, lease: MemberGate.ExperimentLease): Offer {
        val slot = member.slot
        fun t(name:String,limit:Int=512)=read(name,slot,limit).decodeToString()
        val approvedCode = t("confirmed",64)
        val now=Instant.now().epochSecond
        val invite = Invite.read(t("offer"),approvedCode,now)
        val deadline=android.os.SystemClock.elapsedRealtime()+(invite.expires-now)*1000L
        val keyRun=t("run",32)
        val device = Device.open(slot.name,keyRun)
        val root = certificate(read("root.der",slot,4096))
        val leaf = certificate(read("leaf.der",slot,4096))
        val from = "2026-01-18T00:00:00.000Z"
        val until = "2026-01-18T23:59:59.999Z"
        val approval = ApprovedWeight(t("receiver",64),slot.name.lowercase().repeat(32),
            if(slot==Slot.A) "self" else "delegate",sourceInstance(member.spaceId),from,until,hash(leaf.encoded))
        approval.requireMatch(invite)
        val network = NetworkFence(ctx)
        fence=network
        if (closed) { network.close(); error("closed experiment") }
        try {
            val live = { !closed && lease.live() && network.live() && Instant.now().epochSecond < invite.expires && android.os.SystemClock.elapsedRealtime()<deadline }
            val channel = LabChannel(invite,device,root,leaf,approval,live,network::track,network::untrack)
            val priors = member.previousTransfers(invite.scope,lease::live)
            check(priors.size<=1)
            val prior=priors.singleOrNull()
            if(prior!=null) {
                // v4/v5 authority cannot be promoted even in the previous
                // invitation. Stable certificate/root/key/receiver pins must
                // agree for a previously frozen or submitted v6 batch.
                val original=checkNotNull(prior.grant.anchor)
                original.requireMatch(prior.grant)
                original.requireTransport(invite.receiver,invite.root,invite.server,approval.peer,keyRun)
            }
            val rows = member.readWeight {
                rows(LocalDate.parse("2026-01-18"),LocalDate.parse("2026-01-18"),false)
            }.filter {
                val at=Instant.ofEpochSecond(it.reading.instantMinute*60)
                at>=Instant.parse(from) && at<Instant.parse(until)
            }
            // Only the dedicated synthetic data envelope may be transmitted; this is
            // not a real-record send UX. One record avoids ambiguous auto-selection.
            val row=rows.singleOrNull()?.takeIf {
                it.reading.original=="62.40" && it.reading.unit==WeightUnit.kg &&
                    it.reading.zone=="Asia/Shanghai" && it.reading.time.toString()=="12:00" &&
                    it.reading.offset.totalSeconds==28800 &&
                    it.source==(if(slot==Slot.A) WeightSource.SELF_MANUAL else WeightSource.CAREGIVER_MANUAL)
            }
            check(live())
            return Offer(invite,approval,channel,row,prior,network,approvedCode.take(12),deadline,keyRun)
        } catch(e:Exception) { network.close(); throw e }
    }
    fun inspect() {
        if (closed || step != Step.START || !nearbyAllowed(ctx)) return
        step=Step.LOADING
        gate.experiment(epoch,::readOffer) { r ->
            if(closed) return@experiment
            r.fold({ o ->
                offer=o
                // The full independently confirmed receiver, scope, source + leaf
                // identity are verified natively; user gets a neutral receiver and code.
                info=o.approval.receiver+"\n"+o.confirmedCode+" · "+o.invite.root.take(12)+" · "+o.invite.server.take(12)+
                    "\n"+o.invite.scope.take(12)+" · "+o.approval.instance.takeLast(12)+
                    "\n"+o.approval.from+" – "+o.approval.until
                val row=o.row
                record=if(row==null) "" else row.reading.original+" "+row.reading.unit.name+" · "+
                    row.reading.day+" "+row.reading.time+" "+row.reading.zone+" · "+row.revision.takeLast(12)
                if(o.prior!=null) status(o.prior)
                else if(row==null) step=Step.NO_RECORD
                else { step=Step.SCOPE; action("pair|"+o.invite.scope+"|"+row.record+"|"+row.revision) }
            },{ error ->
                // Synthetic APK only. No exception message, fixture fields or values.
                android.util.Log.w("M4Lab","Preview rejected: "+error.javaClass.simpleName+" at "+
                    error.stackTrace.firstOrNull { it.className.startsWith("org.healthdesk.") }?.let { it.methodName+":"+it.lineNumber })
                step=Step.FAILED
            })
        }
    }
    private fun readResume(member:OpenMember,lease:MemberGate.ExperimentLease):ResumeOffer {
        val slot=member.slot
        val now=Instant.now().epochSecond
        val code=read("resume-confirmed",slot,64).decodeToString()
        val locator=ResumeWindowLocator.read(read("resume",slot,768).decodeToString(),code,now)
        val key=ReceiptKey(locator.binding,locator.generation,locator.batch,locator.digest)
        val prior=member.originalTransfers(null,lease::live).single { it.key==key }
        val anchor=checkNotNull(prior.grant.anchor)
        anchor.requireMatch(prior.grant)
        locator.requireMatch(anchor,key)
        check(prior.state in setOf(DeliveryState.UNKNOWN,DeliveryState.PENDING))
        val deadline=android.os.SystemClock.elapsedRealtime()+(locator.expires-now)*1000L
        val device=Device.open(slot.name,anchor.keyRun)
        val root=certificate(read("root.der",slot,4096))
        val leaf=certificate(read("leaf.der",slot,4096))
        val network=NetworkFence(ctx)
        fence=network
        if(closed) { network.close();error("closed experiment") }
        try {
            val live={ !closed && lease.live() && network.live() && Instant.now().epochSecond<locator.expires &&
                android.os.SystemClock.elapsedRealtime()<deadline }
            val channel=LabChannel.resume(locator,anchor,key,device,root,leaf,live,network::track,network::untrack)
            check(live())
            return ResumeOffer(locator,anchor,prior,channel,network,deadline,code.take(12))
        } catch(e:Exception) { network.close();throw e }
    }

    fun inspectResume() {
        if(closed || step!=Step.START || !nearbyAllowed(ctx)) return
        step=Step.LOADING
        gate.experiment(epoch,::readResume) { r ->
            if(closed) return@experiment
            r.fold({ o ->
                resumeOffer=o
                info=o.anchor.receiver+"\n"+o.code+" · "+o.anchor.root.take(12)+" · "+o.anchor.server.take(12)+
                    "\n"+o.anchor.scopeDigest.take(12)+" · "+o.anchor.instance.takeLast(12)+
                    "\n"+o.anchor.from+" – "+o.anchor.until
                status(o.prior)
            },{ step=Step.FAILED })
        }
    }

    private fun valid(lease:MemberGate.ExperimentLease,o:ResumeOffer) =
        !closed && lease.live() && o.fence.live() && Instant.now().epochSecond<o.locator.expires &&
            android.os.SystemClock.elapsedRealtime()<o.deadline

    private fun valid(lease:MemberGate.ExperimentLease,o:Offer) =
        !closed && lease.live() && o.fence.live() && Instant.now().epochSecond<o.invite.expires &&
            android.os.SystemClock.elapsedRealtime()<o.deadline
    private fun current(p:PreviousTransfer,member:OpenMember,o:Offer) {
        val anchor=checkNotNull(p.grant.anchor)
        anchor.requireMatch(p.grant)
        anchor.requireTransport(o.invite.receiver,o.invite.root,o.invite.server,o.approval.peer,o.keyRun)
        check(p.grant.space==member.spaceId && p.grant.slot==member.slot &&
            p.grant.scopeDigest==o.invite.scope && p.grant.slotId==o.approval.slot &&
            p.grant.instance==o.approval.instance && p.grant.from==Instant.parse(o.approval.from) &&
            p.grant.until==Instant.parse(o.approval.until) && p.grant.once)
    }
    private class OriginalPair(val started:R3Reply.Started, val retry:PairRecoveryWindow)
    private class PairResult(val original:OriginalPair, val frozen:PreviousTransfer?, val credential:String?,
                             val resultUnknown:Boolean=false)
    private fun complete(member:OpenMember,lease:MemberGate.ExperimentLease,o:Offer,row:WeightVersion,
                         original:OriginalPair):PairResult {
        val started=original.started
        check(valid(lease,o) && member.slot.name.lowercase().repeat(32)==o.approval.slot &&
            sourceInstance(member.spaceId)==o.approval.instance &&
            member.readWeight { history(row.record).firstOrNull() }==row)
        val reply=runCatching {
            o.channel.exchange(R3Call.Complete(started.pairingId,started.bindingId,started.generation))
        }.getOrNull()
        check(valid(lease,o))
        if(reply==null || reply is R3Reply.Pending) return PairResult(original,null,null,reply==null)
        val done=reply as R3Reply.Credential
        val anchor=WeightAnchor(o.approval.receiver,o.invite.root,o.invite.server,o.approval.peer,o.keyRun,
            o.approval.slot,o.approval.mode,o.approval.instance,o.approval.from,o.approval.until,
            done.bindingId,done.generation,o.invite.scope)
        val grant=WeightGrant(member.spaceId,member.slot,o.approval.slot,done.bindingId,done.generation,
            Instant.parse(o.approval.from),Instant.parse(o.approval.until),true,o.approval.instance,o.invite.scope,anchor)
        val key=lease.commit { member.outbox(grant){ valid(lease,o) }.freeze(row.record,row.revision) }
        return PairResult(original,PreviousTransfer(grant,key,DeliveryState.FROZEN,false),done.credential)
    }
    private fun receivePair(o:Offer,result:Result<PairResult>,allowOriginal:Boolean) {
        if(closed) return
        result.fold({ pair ->
            val p=pair.frozen
            if(p==null) {
                if(allowOriginal && pair.original.retry.available(android.os.SystemClock.elapsedRealtime())) {
                    pendingPair=pair.original
                    val started=pair.original.started
                    step=if(pair.resultUnknown) Step.PAIR_UNKNOWN else Step.PAIR_PENDING
                    action("complete|"+o.invite.scope+"|"+started.pairingId+"|"+started.bindingId+"|"+started.generation)
                } else step=if(allowOriginal) Step.PAIR_EXPIRED else Step.FAILED
            } else {
                previous=p; bearer=pair.credential
                bindingInfo=p.key.binding+" / "+p.key.generation
                receipt=p.key.batch+" · "+p.key.digest
                step=Step.FROZEN; action("send|"+o.invite.scope+"|"+p.key)
            }
        },{ step=Step.FAILED })
    }
    fun pair() {
        val o=offer ?: return
        val row=o.row ?: return
        if(step!=Step.SCOPE || !accept()) return
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            check(valid(lease,o) && member.slot.name.lowercase().repeat(32)==o.approval.slot &&
                sourceInstance(member.spaceId)==o.approval.instance &&
                member.readWeight { history(row.record).firstOrNull() }==row)
            val startAt=android.os.SystemClock.elapsedRealtime()
            val started=o.channel.exchange(R3Call.Start(o.invite.challenge,o.approval.slot)) as R3Reply.Started
            val firstCompleteAt=android.os.SystemClock.elapsedRealtime()
            val original=OriginalPair(started,PairRecoveryWindow(startAt,started.expiresInSeconds,firstCompleteAt,o.deadline))
            complete(member,lease,o,row,original)
        }) { r -> receivePair(o,r,true) }
    }
    fun completeOriginal() {
        val o=offer ?: return
        val row=o.row ?: return
        val original=pendingPair ?: return
        if(step !in setOf(Step.PAIR_PENDING,Step.PAIR_UNKNOWN) || !accept()) return
        pendingPair=null // explicit one permitted completion retry, never another Start
        if(!original.retry.consume(android.os.SystemClock.elapsedRealtime())) {
            step=Step.PAIR_EXPIRED
            return
        }
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease -> complete(member,lease,o,row,original) }) { r -> receivePair(o,r,false) }
    }
    fun send() {
        val o=offer ?: return
        val p=previous ?: return
        val secret=bearer ?: return
        if(step!=Step.FROZEN || !accept()) return
        bearer=null
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            current(p,member,o)
            check(valid(lease,o))
            val box=member.outbox(p.grant){ valid(lease,o) }
            val task=lease.commit { box.claim(p.key) }
            val bytes=lease.commit { task.bytes }
            val reply=try { runCatching { o.channel.exchange(R3Call.Upload(p.key,secret,ManualBatch.parse(bytes))) }.getOrNull() }
                finally { bytes.fill(0) }
            val result=lease.commit { box.finish(task,reply) }
            p.copy(state=result,paused=box.paused(p.key),cooling=box.cooling())
        }) { r -> if(!closed) r.fold(::status,{ step=Step.FAILED }) }
    }
    private fun renewAndLookup(channel:LabChannel,key:ReceiptKey):R3Reply {
        val started=android.os.SystemClock.elapsedRealtime()
        val renewed=channel.exchange(R3Call.Renew(key.binding,key.generation))
        if(renewed !is R3Reply.Credential) return renewed
        check(android.os.SystemClock.elapsedRealtime()<started+renewed.expiresInSeconds*1000L)
        return channel.exchange(R3Call.Lookup(key,renewed.credential))
    }

    private fun lookupResume(o:ResumeOffer) {
        val p=previous ?: return
        if(step!=Step.WAITING || !accept()) return
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            check(valid(lease,o))
            val fresh=member.originalTransfers(null,lease::live).single { it.key==p.key }
            check(fresh.grant==p.grant && fresh.grant.anchor==o.anchor && !fresh.paused && !fresh.cooling &&
                fresh.state in setOf(DeliveryState.UNKNOWN,DeliveryState.PENDING))
            o.locator.requireMatch(o.anchor,fresh.key)
            val box=member.outbox(fresh.grant){ valid(lease,o) }
            val query=lease.commit { box.recoverOriginal(fresh.key); box.query(fresh.key) }
            val reply=runCatching { renewAndLookup(o.channel,fresh.key) }.getOrNull()
            val result=lease.commit { box.finish(query,reply) }
            fresh.copy(state=result,paused=box.paused(fresh.key),cooling=box.cooling())
        }) { r -> if(!closed) r.fold(::status,{step=Step.FAILED}) }
    }

    fun lookup() {
        resumeOffer?.let { lookupResume(it);return }
        val o=offer ?: return
        val p=previous ?: return
        if(step!=Step.WAITING || !accept()) return
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            current(p,member,o)
            check(valid(lease,o))
            val box=member.outbox(p.grant){ valid(lease,o) }
            val query=lease.commit { box.recoverOriginal(p.key); box.query(p.key) }
            val reply=runCatching { renewAndLookup(o.channel,p.key) }.getOrNull()
            val result=lease.commit { box.finish(query,reply) }
            p.copy(state=result,paused=box.paused(p.key),cooling=box.cooling())
        }) { r -> if(!closed) r.fold(::status,{ step=Step.FAILED }) }
    }
    fun cancelFrozen() {
        val o=offer ?: return
        val p=previous ?: return
        if(step !in setOf(Step.FROZEN,Step.ABANDONED)) return
        bearer=null
        consent.invalidate()
        step=Step.LOADING
        gate.experiment(epoch,{ member,lease ->
            current(p,member,o)
            val box=member.outbox(p.grant,lease::live)
            lease.commit { box.cancel(p.key) }
        }) { r -> if(!closed) step=if(r.isSuccess) Step.CANCELLED else Step.FAILED }
    }
    /** Polling is presentation-only; no requests. The socket fence itself rejects
     * changes immediately, even before the next frame. */
    fun invalidateChangedNetwork() {
        val p=pendingPair
        if(!closed && p!=null && !p.retry.available(android.os.SystemClock.elapsedRealtime())) {
            dispose()
            info="";record="";receipt="";bindingInfo=""
            step=Step.PAIR_EXPIRED
            return
        }
        val o=offer
        val r=resumeOffer
        if(!closed && fence != null && (fence?.live()!=true ||
                (o!=null && (Instant.now().epochSecond>=o.invite.expires || android.os.SystemClock.elapsedRealtime()>=o.deadline)) ||
                (r!=null && (Instant.now().epochSecond>=r.locator.expires || android.os.SystemClock.elapsedRealtime()>=r.deadline)))) {
            dispose()
            info=""
            record=""
            receipt=""
            bindingInfo=""
            step=Step.FAILED
        }
    }
    fun dispose() {
        closed=true
        consent.invalidate()
        fence?.close()
        fence=null
        bearer=null
        pendingPair?.retry?.invalidate()
        pendingPair=null
        offer=null
        resumeOffer=null
        previous=null
        localRows=emptyList()
        originals=emptyList()
        permit=null
        identity=null
    }
}