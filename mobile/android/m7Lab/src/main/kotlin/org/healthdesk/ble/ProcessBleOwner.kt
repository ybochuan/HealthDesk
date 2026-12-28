package org.healthdesk.ble

import org.healthdesk.contract.Capture
import org.healthdesk.contract.Mode
import org.healthdesk.contract.ReadScope
import java.time.Instant

/** Future native bridge must report all four independent trusted front-state signals.
 * A callback or a visible split-screen Activity alone must never grant authority. */
internal data class ForegroundProof(
    val lifecycleResumed:Boolean, val topResumed:Boolean, val focusCallback:Boolean, val windowFocused:Boolean
) {
    val verified get()=lifecycleResumed && topResumed && focusCallback && windowFocused
}

/** Ordered synthetic native observations. The real bridge is not implemented. */
internal data class BleObservation(val serial:Long,val signals:Signals,val proof:ForegroundProof) {
    fun effective()=signals.copy(foreground=signals.foreground && proof.verified)
}

/** Pure, nonblocking fixture port: no Android/radio/IO, GATT commands, persistence or logging.
 * Release records the simulated connection lifecycle, not physical unsubscribe success.
 * Implementations in this JVM experiment must not perform external work under the owner lock. */
internal interface FixtureBlePort {
    fun acquire(device:SyntheticPeripheral,initial:Signals,elapsed:()->Long):SyntheticBle
    fun release(device:SyntheticPeripheral,reason:Stage)
}
private object InMemoryBlePort:FixtureBlePort {
    override fun acquire(device:SyntheticPeripheral,initial:Signals,elapsed:()->Long)=
        SyntheticBle(device,initial,elapsed)
    override fun release(device:SyntheticPeripheral,reason:Stage) = Unit
}

/** One composition-root owner across all registered fixtures. All publication, gestures,
 * callback delivery, and retirement linearize here. Old handles cannot reach the per-device
 * engine. A missing or contradictory event poisons the owner; a fresh trusted native
 * authority must replace it. No code here scans or connects to a real device. */
internal class ProcessBleOwner(
    registrations:List<SyntheticPeripheral>,
    initial:BleObservation,
    private val elapsed:()->Long,
    private val port:FixtureBlePort=InMemoryBlePort
):AutoCloseable {
    class Handle internal constructor()
    private data class Active(val handle:Handle,val device:SyntheticPeripheral,
                              val engine:SyntheticBle,val ticket:SyntheticBle.Ticket)
    private val registered=registrations.toList()
    private var latest=initial
    private var epochHighWater=initial.signals.scope?.lease?.epoch ?: 0L
    private var current:Active?=null
    private var poisoned=false
    private var clockHighWater=0L
    private var closed=false

    init {
        require(initial.serial>0)
        require(registered.isNotEmpty() && registered.map { it.registration }.distinct().size==registered.size)
    }

    /** Keep time continuity across every fixture session, not just one engine. */
    private fun processElapsed():Long {
        if(poisoned) return -1
        val time=try { elapsed() } catch (_:Exception) { -1L }
        if(time<clockHighWater) {
            poisoned=true
            return -1
        }
        clockHighWater=time
        return time
    }

    private fun terminal(stage:Stage)=stage !in setOf(Stage.SCANNING,Stage.SELECTED,Stage.PAIRING,
        Stage.BONDED,Stage.BOUND,Stage.CONNECTING,Stage.SUBSCRIBED,Stage.REVIEW)

    private fun release(device:SyntheticPeripheral,reason:Stage) {
        try { port.release(device,reason) }
        catch (_:Exception) { poisoned=true }
    }
    private fun retire(a:Active,reason:Stage) {
        if(current!==a) return
        current=null
        release(a.device,reason)
    }
    private fun revokeCurrent() {
        current?.let { a ->
            a.engine.revoke(a.ticket)
            retire(a,Stage.REVOKED)
        }
    }
    private fun poison():Boolean {
        poisoned=true
        revokeCurrent()
        return false
    }
    private fun refresh():Active? {
        val a=current ?: return null
        val state=a.engine.stage()
        if(terminal(state)) { retire(a,state);return null }
        return a
    }

    /** Exact duplicates are harmless; stale, conflicting or skipped notifications
     * cannot be treated as evidence that authorization remained continuous. */
    @Synchronized fun publish(observed:BleObservation):Boolean {
        if(closed || poisoned) return false
        if(observed==latest) { refresh();return !poisoned }
        if(latest.serial==Long.MAX_VALUE || observed.serial!=latest.serial+1) return poison()
        val oldLease=latest.signals.scope?.lease
        val newLease=observed.signals.scope?.lease
        if(newLease!=null && newLease!=oldLease && newLease.epoch<=epochHighWater) return poison()
        if(newLease!=null) epochHighWater=maxOf(epochHighWater,newLease.epoch)
        latest=observed
        current?.engine?.changed(latest.effective())
        refresh()
        return !poisoned
    }

    /** No acquisition even of the fixture port before the exact self and source checks. */
    @Synchronized fun discoverByUser(device:SyntheticPeripheral):Handle? {
        if(closed || poisoned || refresh()!=null || poisoned) return null
        val s=latest.effective()
        val scope=device.registration
        if(registered.none { it===device } || device.firmware!="fixture-1" ||
            scope.lease.slot!="A" || scope.lease.mode!=Mode.SELF || scope.capture!=Capture.SYSTEM ||
            s.hcPathSelected || !s.foreground ||
            !scope.accepts(s.scope,s.capability()==Capability.AVAILABLE,s.ownerSpace)) return null
        if(processElapsed()<0) return null
        val engine=try { port.acquire(device,s,::processElapsed) }
        catch (_:Exception) { poison();return null }
        val ticket=try { engine.discoverByUser(scope) }
        catch (_:Exception) { release(device,Stage.REJECTED);poison();return null }
        if(ticket==null) { release(device,Stage.REJECTED);return null }
        val handle=Handle()
        current=Active(handle,device,engine,ticket)
        return handle
    }

    private fun on(handle:Handle):Active? {
        if(closed || poisoned || current?.handle!==handle) return null
        return refresh()?.takeIf { it.handle===handle }
    }
    /** Poll the same deadline for adapter events that do not advance the engine. */
    @Synchronized fun isLive(h:Handle)=on(h)!=null

    private inline fun action(handle:Handle,operation:(Active)->Boolean):Boolean {
        val a=on(handle) ?: return false
        val result=operation(a)
        return refresh()===a && result
    }

    @Synchronized fun selectByUser(h:Handle,device:SyntheticPeripheral)=
        action(h){it.engine.selectByUser(it.ticket,device)}
    @Synchronized fun pairByUser(h:Handle)=action(h){it.engine.pairByUser(it.ticket)}
    @Synchronized fun systemBond(h:Handle,peer:SyntheticPeripheral,bonded:Boolean)=
        action(h){it.engine.systemBond(it.ticket,peer,bonded)}
    @Synchronized fun bindSelfByUser(h:Handle,scope:ReadScope)=
        action(h){it.engine.bindSelfByUser(it.ticket,scope)}
    @Synchronized fun authorizeOnceByUser(h:Handle)=action(h){it.engine.authorizeOnceByUser(it.ticket)}
    @Synchronized fun services(h:Handle,peer:SyntheticPeripheral,authenticatedEncrypted:Boolean,
                              service:Int,characteristic:Int,notify:Boolean)=
        action(h){it.engine.services(it.ticket,peer,authenticatedEncrypted,service,characteristic,notify)}

    @Synchronized fun receive(h:Handle,peer:SyntheticPeripheral,characteristic:Int,sequence:Long,
                             bytes:ByteArray,receivedAt:Instant):Delivery {
        val a=on(h) ?: return Delivery.IGNORED
        val result=a.engine.receive(a.ticket,peer,characteristic,sequence,bytes,receivedAt)
        val live=refresh()===a
        return if(!live && result in setOf(Delivery.REVIEW,Delivery.REPLAY)) Delivery.IGNORED else result
    }
    @Synchronized fun preview(h:Handle):Review? {
        val a=on(h) ?: return null
        val value=a.engine.preview(a.ticket)
        return value.takeIf { refresh()===a }
    }
    @Synchronized fun rawCopy(h:Handle):ByteArray? {
        val a=on(h) ?: return null
        val copy=a.engine.rawCopy(a.ticket)
        if(refresh()===a) return copy
        copy?.fill(0)
        return null
    }

    private inline fun terminalAction(h:Handle,operation:(Active)->Unit):Boolean {
        val a=on(h) ?: return false
        operation(a)
        refresh()
        return true
    }
    @Synchronized fun cancel(h:Handle)=terminalAction(h){it.engine.cancel(it.ticket)}
    @Synchronized fun revoke(h:Handle)=terminalAction(h){it.engine.revoke(it.ticket)}
    @Synchronized fun disconnected(h:Handle)=terminalAction(h){it.engine.disconnected(it.ticket)}
    @Synchronized fun keyMissing(h:Handle)=terminalAction(h){it.engine.keyMissing(it.ticket)}
    @Synchronized fun encryptionChanged(h:Handle,authenticated:Boolean)=
        terminalAction(h){it.engine.encryptionChanged(it.ticket,authenticated)}

    @Synchronized override fun close() {
        if(closed) return
        closed=true
        revokeCurrent()
    }
}
