package org.healthdesk.ble

import org.healthdesk.contract.ReadScope
import java.time.Instant
import java.util.concurrent.atomic.AtomicReference

/**
 * Candidate-only callback routing fixture. No Android SDK, Bluetooth API, permissions,
 * device scan, raw radio identifiers, background tasks or data persistence.
 *
 * Future platform composition owns one bridge and captures these exact immutable
 * attempt/connection objects in its callback registration; never look up a callback
 * using the currently selected device/client. The existing adapter arbitrates all
 * lifecycle, cancellation, authorization, deadline and cleanup transitions.
 */
internal class FixtureNativeBridge(
    registrations: List<SyntheticPeripheral>,
    initial: AdapterState,
    elapsed: () -> Long,
    port: FixtureConnectionPort
) : AutoCloseable {
    private val identity = Any()
    private val adapter = SyntheticBleAdapter(registrations, initial, elapsed, port)

    // Opaque identity belongs to this bridge and one underlying owner handle.
    internal class Attempt internal constructor(
        private val origin: Any,
        internal val handle: ProcessBleOwner.Handle,
        internal val peer: SyntheticPeripheral
    ) {
        private val issued = AtomicReference<Connection?>()
        internal fun belongsTo(owner: Any) = origin === owner
        internal fun issue(owner: Any, client: Any): Connection? {
            if (!belongsTo(owner)) return null
            val result = Connection(this, client)
            return result.takeIf { issued.compareAndSet(null, result) }
        }
        internal fun issued(c: Connection) = issued.get() === c
    }
    // Distinct even when the fixture client reference is reused.
    internal class Connection internal constructor(
        val attempt: Attempt,
        internal val client: Any
    )

    private fun owns(a: Attempt) = a.belongsTo(identity)
    private fun matches(a: Attempt, peer: SyntheticPeripheral) = owns(a) && a.peer === peer
    private fun matches(c: Connection, peer: SyntheticPeripheral, client: Any) =
        matches(c.attempt, peer) && c.attempt.issued(c) && c.client === client

    fun publish(state: AdapterState) = adapter.publish(state)

    fun discoverByUser(device: SyntheticPeripheral): Attempt? =
        adapter.discoverByUser(device)?.let { Attempt(identity, it, device) }

    fun selectByUser(a: Attempt) = owns(a) && adapter.selectByUser(a.handle, a.peer)
    fun pairByUser(a: Attempt) = owns(a) && adapter.pairByUser(a.handle)
    fun bindSelfByUser(a: Attempt, scope: ReadScope) = owns(a) && adapter.bindSelfByUser(a.handle, scope)

    /** Explicit user authorization is required before a link callback generation exists. */
    fun authorizeOnceByUser(a: Attempt, client: Any): Connection? =
        if (owns(a) && adapter.authorizeOnceByUser(a.handle)) a.issue(identity, client) else null

    /** Bond/key-loss events must be bound to the original registered peer and attempt. */
    fun bondEvent(a: Attempt, peer: SyntheticPeripheral, event: LinkEvent): Boolean =
        matches(a, peer) && (event is Bond || event === KeyMissing) &&
            adapter.event(a.handle, peer, event)

    /** Link events can only route through their own connection and client identity. */
    fun linkEvent(c: Connection, peer: SyntheticPeripheral, client: Any, event: LinkEvent): Boolean =
        matches(c, peer, client) &&
            (event is ConnectionChange || event is EncryptionChange || event is Services) &&
            adapter.event(c.attempt.handle, peer, event)

    /** One final profile value only. Service ID must match too, not just characteristic ID. */
    fun measurement(c: Connection, peer: SyntheticPeripheral, client: Any,
                    service: Int, characteristic: Int, bytes: ByteArray, receivedAt: Instant): Delivery {
        if (!matches(c, peer, client) || service != peer.profile.service ||
            characteristic != peer.profile.characteristic) return Delivery.IGNORED
        return adapter.receive(c.attempt.handle, peer, characteristic, 1L, bytes, receivedAt)
    }

    fun preview(a: Attempt): Review? = if (owns(a)) adapter.preview(a.handle) else null
    fun cancel(a: Attempt) = owns(a) && adapter.cancel(a.handle)
    fun revoke(a: Attempt) = owns(a) && adapter.revoke(a.handle)
    override fun close() = adapter.close()
}
