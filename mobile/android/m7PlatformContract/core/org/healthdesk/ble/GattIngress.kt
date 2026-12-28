package org.healthdesk.ble

import java.util.UUID

/** Detached SDK input contract only: never emits a measurement, identity, or bytes. */
internal enum class Packet { IGNORED, MALFORMED, FORMAT_VALID }
internal enum class Shutdown { OPEN, CLOSING, CLOSED, FAILED }
internal fun sigUuid(short: Int): UUID = UUID((short.toLong() shl 32) or 0x1000L, -0x7fffff7fa064cb05L)

/**
 * A NEW object per user selection, grant generation and client. Never resolve "current device".
 * live must read that original grant/lease and all foreground/permission/security conditions;
 * it is not an authorization implementation. Even FORMAT_VALID confers no authority.
 */
internal class GattIngress<P : Any, C : Any, S : Any, H : Any>(
    private val selection: P,
    private val profile: Profile,
    private val live: () -> Boolean,
    private val releaseOwnedClient: (C) -> Unit
) : AutoCloseable {
    private val lock = Any()
    private var client: C? = null
    private var service: S? = null
    private var characteristic: H? = null
    private var connected = false
    private var discovered = false
    @Volatile var shutdown = Shutdown.OPEN
        private set

    private fun liveOrRetire(): Boolean {
        if (shutdown != Shutdown.OPEN) return false
        if (try { live() } catch (_: Exception) { false }) return shutdown == Shutdown.OPEN
        close()
        return false
    }

    /** Only true transfers ownership. On false the connection initiator still owns its return value. */
    fun takeReturnedClient(observedPeer: P, returnedClient: C): Boolean {
        if (!liveOrRetire()) return false
        return synchronized(lock) {
            if (shutdown != Shutdown.OPEN || client != null || selection !== observedPeer) false
            else { client = returnedClient; true }
        }
    }

    private fun original(p: P, c: C) = selection === p && client === c

    fun connectedOriginal(p: P, c: C) = retireIf {
        if (!original(p,c)) false else if (connected) true else { connected = true; false }
    }

    fun discovered(p: P, c: C, success: Boolean) {
        if (!success) { invalidateOriginal(p,c); return }
        retireIf {
            if (!original(p,c)) false else if (!connected || discovered) true
            else { discovered = true; false }
        }
    }

    // Called by a future independent subscription/authorization owner, never by a notification.
    fun bindAfterVerifiedSubscription(p: P, c: C, s: S, h: H, serviceId: UUID, characteristicId: UUID,
                                      canNotify: Boolean, canIndicate: Boolean): Boolean {
        if (!liveOrRetire()) return false
        return synchronized(lock) {
            if (shutdown != Shutdown.OPEN || !original(p,c) || !discovered || service != null ||
                sigUuid(profile.service) != serviceId || sigUuid(profile.characteristic) != characteristicId ||
                !(if (profile.notify) canNotify else canIndicate)) false
            else { service = s; characteristic = h; true }
        }
    }

    fun notification(p: P, c: C, s: S, h: H, bytes: ByteArray): Packet {
        if (!liveOrRetire()) return Packet.IGNORED
        val match = synchronized(lock) { shutdown == Shutdown.OPEN && original(p,c) && service === s && characteristic === h }
        if (!match) return Packet.IGNORED
        val valid = bytes.size in 2..512 && SigDecoder.decode(profile, bytes.copyOf()) != null
        if (!liveOrRetire()) return Packet.IGNORED
        return synchronized(lock) {
            if (shutdown != Shutdown.OPEN) Packet.IGNORED else if (valid) Packet.FORMAT_VALID else Packet.MALFORMED
        }
    }

    /** Pre-return terminal callback for the chosen peer poisons the attempt, never closes a foreign client. */
    fun invalidateOriginal(p: P, c: C) = retireIf { selection === p && (client == null || client === c) }

    private inline fun retireIf(whenLocked: () -> Boolean) {
        val old = synchronized(lock) {
            if (shutdown != Shutdown.OPEN || !whenLocked()) return
            shutdown = Shutdown.CLOSING
            service = null; characteristic = null
            client.also { client = null }
        }
        // Android cleanup/reentrancy must never run under the route lock.
        try {
            if (old != null) releaseOwnedClient(old)
            shutdown = Shutdown.CLOSED
        } catch (_: Exception) {
            shutdown = Shutdown.FAILED // No re-open/re-pair, and no claim that platform release succeeded.
        }
    }

    override fun close() = retireIf { true }
}
