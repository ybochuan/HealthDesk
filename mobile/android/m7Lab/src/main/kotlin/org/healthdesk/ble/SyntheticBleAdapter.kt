package org.healthdesk.ble

import org.healthdesk.ble.ProcessBleOwner.Handle
import org.healthdesk.contract.ReadScope
import java.time.Instant

/** Synthetic member and device snapshot. Publish each change, including lock/unlock pairs. */
internal data class AdapterState(
    val observation: BleObservation, val interactive: Boolean, val secure: Boolean, val locked: Boolean
)

/** Normalized fixture events only. Unknown encryption extras stay unknown. */
internal sealed interface LinkEvent
internal enum class Bond : LinkEvent { NONE, BONDING, BONDED, UNKNOWN }
internal data object KeyMissing : LinkEvent
internal data class ConnectionChange(val status: Int, val connected: Boolean) : LinkEvent
internal enum class Transport { LE, BR_EDR }
internal enum class Algorithm { AES, E0 }
internal data class EncryptionChange(
    val transport: Transport?, val status: Int?, val enabled: Boolean?, val algorithm: Algorithm?, val keyBytes: Int?
) : LinkEvent {
    // Closed fixture policy. Encryption alone proves neither identity nor membership.
    val meetsFixturePolicy get() = transport == Transport.LE && status == 0 && enabled == true &&
        algorithm == Algorithm.AES && keyBytes == 16
}
internal data class Services(
    val authenticated: Boolean, val service: Int, val characteristic: Int, val notify: Boolean
) : LinkEvent
internal enum class CloseStep { UNSUBSCRIBE, DISCONNECT, CLOSE }
internal enum class CleanupState { IDLE, PENDING, FAILED }

/** Pure teardown simulation. A return records one completed fixture step, an exception its failure. */
internal fun interface FixtureConnectionPort {
    fun perform(handle: Handle, step: CloseStep)
}

/**
 * Single synthetic entry point for a registry. No platform calls, radio or storage.
 * The source must capture the original handle and registered peer when routing events.
 * Never relabel a delayed callback with whichever handle happens to be active now.
 */
internal class SyntheticBleAdapter(
    registrations: List<SyntheticPeripheral>, initial: AdapterState, elapsed: () -> Long,
    private val port: FixtureConnectionPort
) : AutoCloseable {
    private var latest = initial
    private var retiredThrough = 0L
    private val owner = ProcessBleOwner(registrations, project(initial), elapsed, object : FixtureBlePort {
        override fun acquire(device: SyntheticPeripheral, initial: Signals, elapsed: () -> Long) =
            SyntheticBle(device, initial, elapsed)

        override fun release(device: SyntheticPeripheral, reason: Stage) {
            val a = current ?: return
            current = null
            detach(a, reason)
        }
    })

    private enum class Phase(val hasClient: Boolean = false) {
        IDLE, REQUESTED, BONDING, BONDED, CONNECTING(true), CONNECTED(true), ENCRYPTED(true),
        SUBSCRIBED(true), DETACHED
    }
    private class Attempt(val handle: Handle, val peer: SyntheticPeripheral, var phase: Phase = Phase.IDLE)
    private var current: Attempt? = null
    private class Release(val handle: Handle, val steps: List<CloseStep>)
    private var pending: Release? = null
    @Volatile
    var cleanupState = CleanupState.IDLE
        private set

    // The fixture client and the one-shot review have different lifetimes.
    private fun detach(a: Attempt, reason: Stage) {
        if (!a.phase.hasClient) return
        pending = Release(a.handle, buildList {
            if (reason != Stage.DISCONNECTED) {
                if (a.phase == Phase.SUBSCRIBED) add(CloseStep.UNSUBSCRIBE)
                add(CloseStep.DISCONNECT)
            }
            add(CloseStep.CLOSE)
        })
        a.phase = Phase.DETACHED
        cleanupState = CleanupState.PENDING
    }

    // Take the work under the arbiter, then perform it outside. Revocation must
    // remain possible while a close is pending. Never retry against a new handle.
    private fun <T> transition(action: () -> T): T {
        val result: T
        val release: Release
        synchronized(owner) {
            result = action()
            release = pending ?: return result
            pending = null
        }
        var failed = false
        for (step in release.steps) {
            try { port.perform(release.handle, step) }
            catch (_: Exception) { failed = true }
        }
        synchronized(owner) {
            if (failed) owner.close()
            cleanupState = if (failed) CleanupState.FAILED else CleanupState.IDLE
        }
        return result
    }

    // MemberGate locks on loss of the actual interactive, secure, unlocked foreground.
    // A later onResume without a fresh native lease cannot authorize a new gesture.
    private fun project(state: AdapterState): BleObservation {
        val observation = state.observation
        val signals = observation.signals
        val epoch = signals.scope?.lease?.epoch ?: 0L
        if (!state.interactive || !state.secure || state.locked || !observation.effective().foreground)
            retiredThrough = maxOf(retiredThrough, epoch)
        return if (epoch > retiredThrough) observation
            else observation.copy(signals = signals.copy(foreground = false))
    }

    fun publish(state: AdapterState) = transition {
        // Compare before projection since two different lock states may both project to false.
        if (state.observation.serial == latest.observation.serial && state != latest) {
            owner.close()
            false
        } else {
            latest = state
            owner.publish(project(state))
        }
    } && cleanupState != CleanupState.FAILED

    fun discoverByUser(device: SyntheticPeripheral) = transition {
        // An expired connection must finish releasing before a new gesture can acquire.
        current?.let { owner.isLive(it.handle) }
        if (current != null || cleanupState != CleanupState.IDLE) null
        else owner.discoverByUser(device)?.also { current = Attempt(it, device) }
    }
    fun selectByUser(h: Handle, device: SyntheticPeripheral) = transition { owner.selectByUser(h, device) }
    fun pairByUser(h: Handle) = transition {
        owner.pairByUser(h).also { if (it) current?.phase = Phase.REQUESTED }
    }
    fun bindSelfByUser(h: Handle, scope: ReadScope) = transition { owner.bindSelfByUser(h, scope) }
    fun authorizeOnceByUser(h: Handle) = transition {
        owner.authorizeOnceByUser(h).also { if (it) current?.phase = Phase.CONNECTING }
    }
    /** True for accepted positive evidence only. Loss signals revoke and return false. */
    fun event(h: Handle, peer: SyntheticPeripheral, event: LinkEvent) = transition { applyEvent(h, peer, event) }

    private fun applyEvent(h: Handle, peer: SyntheticPeripheral, event: LinkEvent): Boolean {
        val a = current ?: return false
        if (a.handle !== h || a.peer !== peer || !owner.isLive(h)) return false
        return when (event) {
            Bond.BONDING -> when (a.phase) {
                Phase.REQUESTED -> {
                    a.phase = Phase.BONDING
                    true
                }
                Phase.IDLE, Phase.BONDING -> false
                else -> owner.systemBond(h, peer, false)
            }
            Bond.BONDED -> {
                if (a.phase != Phase.BONDING || !owner.systemBond(h, peer, true)) return false
                a.phase = Phase.BONDED
                true
            }
            Bond.NONE -> if (a.phase == Phase.IDLE) false else owner.systemBond(h, peer, false)
            Bond.UNKNOWN -> owner.systemBond(h, peer, false)
            KeyMissing -> {
                owner.keyMissing(h)
                false
            }
            is ConnectionChange -> {
                if (!a.phase.hasClient) return false
                if (!event.connected || event.status != 0) {
                    if (!event.connected) owner.disconnected(h) else owner.revoke(h)
                    return false
                }
                if (a.phase != Phase.CONNECTING) return false
                a.phase = Phase.CONNECTED
                true
            }
            is EncryptionChange -> {
                if (event.transport == Transport.BR_EDR || (!a.phase.hasClient && a.phase != Phase.DETACHED)) return false
                if (!event.meetsFixturePolicy) {
                    owner.encryptionChanged(h, false)
                    return false
                }
                if (a.phase == Phase.CONNECTING || a.phase == Phase.DETACHED) return false
                if (a.phase == Phase.CONNECTED) a.phase = Phase.ENCRYPTED
                true
            }
            is Services -> {
                if (a.phase != Phase.ENCRYPTED) return false
                owner.services(h, peer, event.authenticated, event.service, event.characteristic, event.notify)
                    .also { if (it) a.phase = Phase.SUBSCRIBED }
            }
        }
    }

    fun receive(h: Handle, peer: SyntheticPeripheral, characteristic: Int, sequence: Long,
                bytes: ByteArray, receivedAt: Instant): Delivery {
        val result = transition {
            val a = current
            if (a == null || a.handle !== h || a.phase != Phase.SUBSCRIBED) return@transition Delivery.IGNORED
            owner.receive(h, peer, characteristic, sequence, bytes, receivedAt).also {
                if (it == Delivery.REVIEW) detach(a, Stage.REVIEW)
            }
        }
        return if (result == Delivery.REVIEW && preview(h) == null) Delivery.IGNORED else result
    }

    fun preview(h: Handle) = transition { if (cleanupState == CleanupState.IDLE) owner.preview(h) else null }
    fun rawCopy(h: Handle) = transition { if (cleanupState == CleanupState.IDLE) owner.rawCopy(h) else null }
    // Cancellation and revocation acknowledge ticket retirement. Check cleanupState separately.
    fun cancel(h: Handle) = transition { owner.cancel(h) }
    fun revoke(h: Handle) = transition { owner.revoke(h) }
    override fun close() = transition { owner.close() }
}
