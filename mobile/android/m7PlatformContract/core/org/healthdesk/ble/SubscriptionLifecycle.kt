package org.healthdesk.ble

import java.util.UUID
import java.util.concurrent.atomic.AtomicReference

/** Values must come from the original exclusive claim, member lease, and explicit trusted selection. */
internal data class GrantView<P:Any>(val owner:Any, val lease:Any, val epoch:Long, val peer:P,
    val explicit:Boolean, val trusted:Boolean, val foreground:Boolean, val permitted:Boolean, val self:Boolean)
/** Positive, current evidence for this exact client/link. A bond or permission is NOT evidence. */
internal data class LinkView<P:Any,C:Any>(val peer:P, val client:C, val le:Boolean?,
    val enabled:Boolean?, val status:Int?, val aes:Boolean?, val keyBytes:Int?)
internal data class ServiceNode<S:Any,H:Any,D:Any>(val ref:S,val uuid:UUID,val primary:Boolean,
    val chars:List<CharacteristicNode<S,H,D>>)
internal data class CharacteristicNode<S:Any,H:Any,D:Any>(val ref:H,val parent:S?,val uuid:UUID,
    val notify:Boolean,val indicate:Boolean,val descriptors:List<DescriptorNode<H,D>>)
internal data class DescriptorNode<H:Any,D:Any>(val ref:D,val parent:H?,val uuid:UUID)

/**
 * A passive, single-use journal. It issues NO Bluetooth operations. Each 'started/registered' event
 * reports a platform call's actual return, not its completion. A queued callback arriving before
 * that report is deliberately rejected. No deduplication of mismatched receipts or rearming.
 */
internal class SubscriptionLifecycle<P:Any,C:Any,S:Any,H:Any,D:Any>(
    private val peer:P, private val profile:Profile, private val owner:Any, private val lease:Any,
    private val epoch:Long, private val grant:()->GrantView<P>?, private val link:()->LinkView<P,C>?,
    private val elapsed:()->Long, private val release:(C)->Unit
):AutoCloseable {
    private enum class Step { HANDOFF, CONNECTING, CONNECTED, DISCOVERY, RESOLVED, LOCAL, WRITING, LIVE }
    private val lock=Any()
    private var step=Step.HANDOFF
    @Volatile var terminal=false; private set
    @Volatile var releaseFailed=false; private set
    private var client:C?=null
    private var service:ServiceNode<S,H,D>?=null
    private var endpoint:CharacteristicNode<S,H,D>?=null
    private var cccd:D?=null
    private val start=try { elapsed() } catch (_:Exception) { -1L }
    private var previous=start
    private val pendingRelease=AtomicReference<C?>()
    private val ingress=GattIngress<P,C,S,H>(peer,profile,::allowed) { pendingRelease.set(it) }

    // Call only under lock. Providers are read-only, nonblocking snapshots, never native operations.
    private fun allowed():Boolean {
        if(terminal) return false
        return try {
            val now=elapsed()
            if(epoch<=0 || start<0 || now<previous || (step!=Step.LIVE && now-start>=30_000)) return false
            previous=now
            val g=grant() ?: return false
            if(g.owner!==owner || g.lease!==lease || g.epoch!=epoch || g.peer!==peer ||
                !g.self || !g.explicit || !g.trusted || !g.foreground || !g.permitted) return false
            if(step!=Step.HANDOFF && step!=Step.CONNECTING) {
                val l=link() ?: return false
                if(l.peer!==peer || l.client!==client || l.le!=true || l.enabled!=true ||
                    l.status!=0 || l.aes!=true || l.keyBytes!=16) return false
            }
            !terminal
        } catch (_:Exception) { false }
    }

    private fun retire() {
        terminal=true
        service=null; endpoint=null; cccd=null; client=null
        ingress.close() // queues its unique release; no native call under either lock
    }
    private fun flushRelease() {
        val old=pendingRelease.getAndSet(null) ?: return
        try { release(old) } catch (_:Exception) { releaseFailed=true }
    }
    private inline fun <T> event(rejected:T, body:()->T):T = try {
        synchronized(lock) {
            if(!allowed()) { retire(); rejected }
            else try { body() } catch (_:Exception) { retire(); rejected }
        }
    } finally { flushRelease() }

    // Single owning event loop: permit one bounded operation only from its exact predecessor.
    // A one-shot timer that fires early cannot silently abandon the establishment deadline.
    fun deadlineFired() = event(Unit) { if(step!=Step.LIVE) retire() }
    fun mayConnect() = event(false) { step==Step.HANDOFF }
    fun mayDiscover(p:P,c:C) = event(false) { original(p,c) && step==Step.CONNECTED }
    fun localTarget(p:P,c:C):H? = event(null as H?) {
        if(original(p,c) && step==Step.RESOLVED) endpoint?.ref else null
    }
    fun writeTarget(p:P,c:C):D? = event(null as D?) {
        if(original(p,c) && step==Step.LOCAL) cccd else null
    }

    /** A false initial transfer leaves the returned client owned by its creator. */
    fun returned(p:P,c:C):Boolean = event(false) {
        if(step!=Step.HANDOFF) false
        else if(p!==peer) { retire(); false }
        else if(!ingress.takeReturnedClient(p,c)) { retire(); false }
        else { client=c; step=Step.CONNECTING; true }
    }

    // A callback for a stale client cannot close the current one. A callback for the selected
    // peer before handoff invalidates this attempt rather than trusting a guessed client.
    private fun original(p:P,c:C):Boolean {
        if((p===peer && client==null) || (c===client && p!==peer)) { retire(); return false }
        return c===client && p===peer
    }
    private inline fun expect(p:P,c:C,from:Step,ok:Boolean,next:Step, action:()->Unit={}) {
        event(Unit) {
            if(!original(p,c)) return@event
            if(!ok || step!=from) { retire(); return@event }
            step=next
            if(!allowed()) { retire(); return@event }
            action()
        }
    }
    fun connected(p:P,c:C,ok:Boolean) = expect(p,c,Step.CONNECTING,ok,Step.CONNECTED) {
        ingress.connectedOriginal(p,c)
    }
    fun discoveryStarted(p:P,c:C,accepted:Boolean) = expect(p,c,Step.CONNECTED,accepted,Step.DISCOVERY)
    fun services(p:P,c:C,ok:Boolean,nodes:()->List<ServiceNode<S,H,D>>) = expect(p,c,Step.DISCOVERY,ok,Step.RESOLVED) {
        val s=nodes().singleOrNull { it.uuid==sigUuid(profile.service) }
        val h=s?.chars?.singleOrNull { it.uuid==sigUuid(profile.characteristic) }
        val d=h?.descriptors?.singleOrNull { it.uuid==sigUuid(0x2902) }
        if(s==null || !s.primary || h==null || h.parent!==s.ref || d==null || d.parent!==h.ref ||
            !(if(profile.notify) h.notify else h.indicate)) retire()
        else { service=s; endpoint=h; cccd=d.ref; ingress.discovered(p,c,true) }
    }
    fun localRegistered(p:P,c:C,h:H,accepted:Boolean) = expect(p,c,Step.RESOLVED,accepted,Step.LOCAL) {
        if(h!==endpoint?.ref) retire()
    }
    fun writeStarted(p:P,c:C,d:D,value:ByteArray,accepted:Boolean) = expect(p,c,Step.LOCAL,accepted,Step.WRITING) {
        if(d!==cccd || value.size!=2 || value[1].toInt()!=0 || value[0].toInt()!=(if(profile.notify) 1 else 2)) retire()
    }
    fun descriptor(p:P,c:C,d:D,success:Boolean,stillLinked:(S,H,D)->Boolean) = expect(p,c,Step.WRITING,success,Step.LIVE) {
        val s=service; val h=endpoint
        if(d!==cccd || s==null || h==null || !stillLinked(s.ref,h.ref,d) ||
            !ingress.bindAfterVerifiedSubscription(p,c,s.ref,h.ref,s.uuid,h.uuid,h.notify,h.indicate)) retire()
    }
    fun packet(p:P,c:C,s:S,h:H,value:ByteArray):Packet = event(Packet.IGNORED) {
        if(!original(p,c) || step!=Step.LIVE) Packet.IGNORED
        else {
            val result=ingress.notification(p,c,s,h,value)
            if(ingress.shutdown!=Shutdown.OPEN || !allowed()) { retire(); Packet.IGNORED } else result
        }
    }
    fun changed(p:P,c:C) = event(Unit) { if(original(p,c)) retire() }
    fun unreadableClient(c:C) = event(Unit) { if(client==null || c===client) retire() }
    /** Owner must schedule this on its own monotonic timeout even when no SDK event arrives. */
    fun tick() = event(Unit) {}
    override fun close() {
        terminal=true // also visible immediately to the in-flight parser's post-check
        try { synchronized(lock) { retire() } } finally { flushRelease() }
    }
}
