package org.healthdesk.ble

import org.healthdesk.contract.Capture
import org.healthdesk.contract.Mode
import org.healthdesk.contract.ReadScope
import java.time.Instant

/** Fixture identity is object identity, never a radio locator, UUID or user slot.
 * The registry intentionally contains no physical device. Null user = dedicated single-user fixture. */
internal class SyntheticPeripheral(
    val profile: Profile,
    val registration: ReadScope,
    val user: Int? = null,
    val firmware: String = "fixture-1"
) {
    init {
        require(registration.capture == Capture.SYSTEM && registration.lease.mode == Mode.SELF)
        if (user != null) require(user in 0..254 && profile in setOf(Profile.PRESSURE, Profile.WEIGHT))
    }
    val model = "HealthDesk synthetic " + profile.name
    val hardware = "fixture-1"
    val adapterVersion = 1
}

/** A simulated native snapshot. Publish each permission, foreground or lease change, even A→B→A. */
internal data class Signals(
    val scope: ReadScope?, val ownerSpace: String?,
    val api: Int = 36, val ble: Boolean = false, val enabled: Boolean = false,
    val scan: Boolean = false, val connect: Boolean = false, val foreground: Boolean = false,
    val adapterEnabled: Boolean = false, val hcPathSelected: Boolean = false
) {
    fun capability() = when {
        api < 36 || !ble -> Capability.UNSUPPORTED
        !enabled -> Capability.OFF
        !scan -> Capability.SCAN_DENIED
        !connect -> Capability.CONNECT_DENIED
        !adapterEnabled -> Capability.DISABLED
        else -> Capability.AVAILABLE
    }
}

internal enum class Capability { UNSUPPORTED, OFF, SCAN_DENIED, CONNECT_DENIED, DISABLED, AVAILABLE }
internal enum class Stage {
    IDLE, SCANNING, SELECTED, PAIRING, BONDED, BOUND, CONNECTING, SUBSCRIBED, REVIEW,
    CANCELLED, TIMED_OUT, DISCONNECTED, REVOKED, BOND_LOST, REJECTED
}
internal enum class Delivery { REVIEW, REPLAY, IGNORED, INVALID }

/** A single immutable snapshot for explicit local review. No stable SIG record ID/revision or offset.
 * Sequence identifies only one synthetic callback; never use it as a health record identity. */
internal class Review(
    val scope: ReadScope, val peripheral: SyntheticPeripheral, val measurement: Measurement,
    val receivedAt: Instant, val sequence: Long
)

/** Simulated foreground owner; all transitions and callback delivery share one monitor.
 * Poll or publish events with a monotonic millisecond clock. No radio, timer, database or transport. */
internal class SyntheticBle(
    private val device: SyntheticPeripheral, initial: Signals, private val elapsed: () -> Long
) {
    private var signals = initial
    // The owner is scoped to this registration. A replacement lease requires a fresh owner.
    private var retired = initial.scope?.lease != device.registration.lease
    class Ticket internal constructor(internal val scope: ReadScope)
    private var current: Ticket? = null
    private var state = Stage.IDLE
    private var deadline = 0L
    private var last = 0L
    private var review: Review? = null
    private var rawFrame: ByteArray? = null

    private fun end(reason: Stage): Boolean {
        state = reason
        current = null
        rawFrame?.fill(0)
        rawFrame = null
        review = null
        return false
    }

    private fun now() = try { elapsed() } catch (_: Exception) { -1L }

    private fun authorized(scope: ReadScope) =
        !retired && scope.lease.slot == "A" && device.firmware == "fixture-1" && scope.capture == Capture.SYSTEM &&
            scope == device.registration && !signals.hcPathSelected && signals.foreground &&
            scope.accepts(signals.scope, signals.capability() == Capability.AVAILABLE, signals.ownerSpace)

    private fun live(ticket: Ticket): Boolean {
        if (current !== ticket) return false
        val time = now()
        if (time < last || time >= deadline) return end(Stage.TIMED_OUT)
        last = time
        return true
    }

    @Synchronized fun stage(): Stage {
        current?.let { live(it) }
        return state
    }

    @Synchronized fun changed(latest: Signals) {
        signals = latest
        if (latest.scope?.lease != device.registration.lease) retired = true
        val active = current ?: return
        if (!authorized(active.scope)) end(Stage.REVOKED) else live(active)
    }

    @Synchronized fun discoverByUser(scope: ReadScope): Ticket? {
        if (current?.let { live(it) } == true || !authorized(scope)) return null
        val start = now()
        if (start < last || start > Long.MAX_VALUE - 90_000L) return null
        last = start
        deadline = start + 15_000L
        state = Stage.SCANNING
        return Ticket(scope).also { current = it }
    }

    private fun move(ticket: Ticket, from: Stage, to: Stage): Boolean {
        if (!live(ticket) || state != from) return false
        state = to
        return true
    }

    @Synchronized fun selectByUser(ticket: Ticket, candidate: SyntheticPeripheral): Boolean {
        if (candidate !== device || !move(ticket, Stage.SCANNING, Stage.SELECTED)) return false
        deadline += 75_000L // Fixed total of 90 s from original gesture, never extended on callbacks.
        return true
    }

    @Synchronized fun pairByUser(ticket: Ticket) = move(ticket, Stage.SELECTED, Stage.PAIRING)

    @Synchronized fun systemBond(ticket: Ticket, peer: SyntheticPeripheral, bonded: Boolean): Boolean {
        if (!live(ticket) || peer !== device) return false
        if (!bonded) return end(Stage.BOND_LOST)
        return move(ticket, Stage.PAIRING, Stage.BONDED)
    }

    @Synchronized fun bindSelfByUser(ticket: Ticket, selected: ReadScope): Boolean =
        ticket.scope == selected && move(ticket, Stage.BONDED, Stage.BOUND)

    @Synchronized fun authorizeOnceByUser(ticket: Ticket) = move(ticket, Stage.BOUND, Stage.CONNECTING)

    @Synchronized fun services(ticket: Ticket, peer: SyntheticPeripheral, authenticatedEncrypted: Boolean,
                               service: Int, characteristic: Int, notify: Boolean): Boolean {
        if (!live(ticket) || state != Stage.CONNECTING) return false
        val profile = device.profile
        if (peer !== device || !authenticatedEncrypted || service != profile.service ||
            characteristic != profile.characteristic || notify != profile.notify) return end(Stage.REJECTED)
        return move(ticket, Stage.CONNECTING, Stage.SUBSCRIBED)
    }

    @Synchronized fun receive(ticket: Ticket, peer: SyntheticPeripheral, characteristic: Int,
                              sequence: Long, bytes: ByteArray, receivedAt: Instant): Delivery {
        if (!live(ticket) || peer !== device || characteristic != device.profile.characteristic)
            return Delivery.IGNORED
        val previous = review
        if (previous != null) {
            if (sequence != previous.sequence) return Delivery.IGNORED
            if (rawFrame.contentEquals(bytes)) return Delivery.REPLAY
            end(Stage.REJECTED)
            return Delivery.INVALID
        }
        if (state != Stage.SUBSCRIBED) return Delivery.IGNORED
        // Single measurement per subscription. No assembly of partial characteristic values.
        val snapshot = if (bytes.size in 2..512 && sequence == 1L) bytes.copyOf() else null
        val decoded = snapshot?.let { SigDecoder.decode(device.profile, it) }
        if (decoded == null || decoded.user != device.user) {
            snapshot?.fill(0)
            end(Stage.REJECTED)
            return Delivery.INVALID
        }
        if (!move(ticket, Stage.SUBSCRIBED, Stage.REVIEW)) {
            snapshot.fill(0)
            return Delivery.IGNORED
        }
        rawFrame = snapshot
        review = Review(ticket.scope, device, decoded, receivedAt, sequence)
        return Delivery.REVIEW
    }

    @Synchronized fun rawCopy(ticket: Ticket): ByteArray? = if (live(ticket)) rawFrame?.copyOf() else null
    @Synchronized fun preview(ticket: Ticket): Review? = if (live(ticket)) review else null

    @Synchronized fun cancel(ticket: Ticket) { if (current === ticket) end(Stage.CANCELLED) }
    @Synchronized fun revoke(ticket: Ticket) { if (current === ticket) end(Stage.REVOKED) }
    @Synchronized fun disconnected(ticket: Ticket) { if (current === ticket) end(Stage.DISCONNECTED) }
    @Synchronized fun keyMissing(ticket: Ticket) { if (current === ticket) end(Stage.BOND_LOST) }
    @Synchronized fun encryptionChanged(ticket: Ticket, authenticated: Boolean) {
        if (!authenticated && current === ticket) end(Stage.REVOKED)
    }
}
