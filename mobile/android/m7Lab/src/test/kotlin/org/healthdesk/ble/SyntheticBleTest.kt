package org.healthdesk.ble

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

class SyntheticBleTest {
    private val scope = ReadScope(SpaceLease("A", "A", 1, Mode.SELF), Capture.SYSTEM, "fixture.scale")
    private val other = scope.copy(lease = SpaceLease("B", "B", 2, Mode.SELF))
    private val active = Signals(scope, "A", ble = true, enabled = true, scan = true,
        connect = true, foreground = true, adapterEnabled = true)
    private val device = SyntheticPeripheral(Profile.WEIGHT, scope)
    private var clock = 0L
    private val lab = SyntheticBle(device, active) { clock }
    private val reading = hex("00 b132")
    private val receivedAt = Instant.parse("2026-12-27T00:00:00Z")

    private fun start(owner: SyntheticBle = lab, peer: SyntheticPeripheral = device): SyntheticBle.Ticket {
        val t = requireNotNull(owner.discoverByUser(peer.registration))
        assertTrue(owner.selectByUser(t, peer))
        assertTrue(owner.pairByUser(t))
        assertTrue(owner.systemBond(t, peer, true))
        assertTrue(owner.bindSelfByUser(t, peer.registration))
        assertTrue(owner.authorizeOnceByUser(t))
        return t
    }

    private fun subscribe(owner: SyntheticBle = lab, peer: SyntheticPeripheral = device): SyntheticBle.Ticket {
        val t = start(owner, peer)
        val p = peer.profile
        assertTrue(owner.services(t, peer, true, p.service, p.characteristic, p.notify))
        return t
    }

    private fun send(t: SyntheticBle.Ticket, bytes: ByteArray = reading, seq: Long = 1L) =
        lab.receive(t, device, 0x2A9D, seq, bytes, receivedAt)

    @Test fun onlyUserSelectedPairedBoundAndAuthorized() {
        assertEquals(Stage.IDLE, lab.stage())
        val t = requireNotNull(lab.discoverByUser(scope))
        assertNull(lab.discoverByUser(scope))
        assertFalse(lab.pairByUser(t))
        assertFalse(lab.selectByUser(t, SyntheticPeripheral(Profile.WEIGHT, scope)))
        assertTrue(lab.selectByUser(t, device))
        assertFalse(lab.systemBond(t, device, true))
        assertTrue(lab.pairByUser(t))
        assertFalse(lab.bindSelfByUser(t, scope))
        assertTrue(lab.systemBond(t, device, true))
        assertEquals(Stage.BONDED, lab.stage())
        assertEquals(Delivery.IGNORED, send(t))
        assertFalse(lab.authorizeOnceByUser(t))
        assertFalse(lab.bindSelfByUser(t, other))
        assertTrue(lab.bindSelfByUser(t, scope))
        assertEquals(Delivery.IGNORED, send(t))
        assertTrue(lab.authorizeOnceByUser(t))
        assertFalse(lab.authorizeOnceByUser(t))
        assertEquals(Delivery.IGNORED, send(t))
    }

    private val denied = listOf(active.copy(api = 35), active.copy(ble = false), active.copy(enabled = false),
        active.copy(scan = false), active.copy(connect = false), active.copy(foreground = false),
        active.copy(adapterEnabled = false), active.copy(hcPathSelected = true), active.copy(scope = null),
        active.copy(ownerSpace = null), active.copy(ownerSpace = "B"), active.copy(scope = other, ownerSpace = "B"),
        active.copy(scope = scope.copy(lease = scope.lease.copy(mode = Mode.DELEGATE))),
        active.copy(scope = scope.copy(lease = scope.lease.copy(epoch = 2))),
        active.copy(scope = scope.copy(lease = scope.lease.copy(slot = "B"))),
        active.copy(scope = scope.copy(capture = Capture.MANUAL)),
        active.copy(scope = scope.copy(sourceInstance = "fixture.other")))

    @Test fun capabilityAndMemberGates() {
        assertEquals(Capability.SCAN_DENIED, active.copy(scan = false).capability())
        assertEquals(Capability.CONNECT_DENIED, active.copy(connect = false).capability())
        for (signals in denied) assertNull(SyntheticBle(device, signals) { 0 }.discoverByUser(scope))
        val unknown = SyntheticPeripheral(Profile.WEIGHT, scope, firmware = "reset")
        assertNull(SyntheticBle(unknown, active) { 0 }.discoverByUser(scope))
        lab.changed(active.copy(api = 37))
        assertNotNull(lab.discoverByUser(scope))
    }

    @Test fun anyLossDuringReadOrReviewIsTerminalEvenAfterReturnToA() {
        for (signals in denied) for (review in listOf(false, true)) {
            val owner = SyntheticBle(device, active) { clock }
            val t = subscribe(owner)
            if (review) assertEquals(Delivery.REVIEW, owner.receive(t, device, 0x2A9D, 1, reading, receivedAt))
            owner.changed(signals)
            assertNull(owner.discoverByUser(scope))
            owner.changed(active)
            assertEquals(Stage.REVOKED, owner.stage())
            assertNull(owner.preview(t))
            assertNull(owner.rawCopy(t))
            assertEquals(Delivery.IGNORED, owner.receive(t, device, 0x2A9D, 1, reading, receivedAt))
            if (signals.scope?.lease != scope.lease) assertNull(owner.discoverByUser(scope))
        }
    }

    @Test fun serviceIdentityLinkAndSubscriptionType() {
        val imposter = SyntheticPeripheral(Profile.WEIGHT, scope)
        assertFalse(lab.services(start(), imposter, true, 0x181D, 0x2A9D, false))
        assertFalse(lab.services(start(), device, false, 0x181D, 0x2A9D, false))
        assertFalse(lab.services(start(), device, true, 0x181B, 0x2A9D, false))
        assertFalse(lab.services(start(), device, true, 0x181D, 0x2A9C, false))
        assertFalse(lab.services(start(), device, true, 0x181D, 0x2A9D, true))
        val t = subscribe()
        assertEquals(Delivery.IGNORED, lab.receive(t, imposter, 0x2A9D, 1L, reading, receivedAt))
        assertEquals(Delivery.IGNORED, lab.receive(t, device, 0x2A9C, 1L, reading, receivedAt))
        assertNull(lab.preview(t))
    }

    @Test fun singleReviewImmutableEvidenceAndReplayConflict() {
        val t = subscribe()
        val bytes = reading.copyOf()
        assertEquals(Delivery.REVIEW, send(t, bytes))
        bytes.fill(0)
        val review = requireNotNull(lab.preview(t))
        requireNotNull(lab.rawCopy(t)).fill(0)
        assertArrayEquals(reading, requireNotNull(lab.rawCopy(t)))
        assertSame(device, review.peripheral)
        assertEquals(scope, review.scope)
        assertEquals(receivedAt, review.receivedAt)
        assertNull(review.measurement.localTime)
        assertEquals(Delivery.REPLAY, send(t))
        assertEquals(Delivery.IGNORED, send(t, seq = 2))
        assertSame(review, lab.preview(t))
        assertEquals(Delivery.INVALID, send(t, hex("00 b232")))
        assertEquals(Stage.REJECTED, lab.stage())
        assertNull(lab.preview(t))
    }

    @Test fun noGuestUnknownOrReassignedSlot() {
        for (id in listOf(null, 0, 1, 254, 255)) {
            val peer = SyntheticPeripheral(Profile.WEIGHT, scope, user = 1)
            val owner = SyntheticBle(peer, active.copy(scope = peer.registration)) { clock }
            val t = subscribe(owner, peer)
            val payload = if (id == null) reading else hex("04 b132") + id.toByte()
            val result = owner.receive(t, peer, 0x2A9D, 1, payload, receivedAt)
            assertEquals(if (id == 1) Delivery.REVIEW else Delivery.INVALID, result)
        }
        assertEquals(Delivery.INVALID, send(subscribe(), hex("04 b132 01")))
    }

    @Test fun malformedOutOfOrderAndWrappedCallbacksNeverBecomeFacts() {
        for (seq in listOf(0L, -1L, 2L, Long.MAX_VALUE)) assertEquals(Delivery.INVALID, send(subscribe(), seq = seq))
        for (bytes in listOf(hex("00 b1"), hex("00 ffff"), ByteArray(513))) {
            val t = subscribe()
            assertEquals(Delivery.INVALID, send(t, bytes))
            assertNull(lab.preview(t))
            assertEquals(Delivery.IGNORED, send(t))
        }
    }

    @Test fun monotonicDeadlineAtBothBoundariesDoesNotSlide() {
        val scan = requireNotNull(lab.discoverByUser(scope))
        clock = 15_000
        assertFalse(lab.selectByUser(scan, device))
        val t = subscribe()
        clock += 89_999
        assertEquals(Delivery.REVIEW, send(t))
        clock++
        assertNull(lab.preview(t))
        assertEquals(Stage.TIMED_OUT, lab.stage())
        val rollback = subscribe()
        clock--
        assertEquals(Delivery.IGNORED, send(rollback))
        assertEquals(Stage.TIMED_OUT, lab.stage())
        assertNull(lab.discoverByUser(scope))
    }

    @Test fun deadlineCrossingDuringDecodeSuppressesDelivery() {
        var calls = 0
        val owner = SyntheticBle(device, active) { if (calls++ > 0 && clock == 1L) 90_000L else 0L }
        val t = subscribe(owner)
        calls = 0
        clock = 1
        assertEquals(Delivery.IGNORED, owner.receive(t, device, 0x2A9D, 1, reading, receivedAt))
        assertNull(owner.preview(t))
        assertNull(owner.rawCopy(t))
        assertEquals(Stage.TIMED_OUT, owner.stage())
    }

    @Test fun keyLossEncryptionDisconnectCancelAndRevokeNeverResume() {
        fun stop(reason: Stage, action: (SyntheticBle.Ticket) -> Unit) {
            val t = subscribe()
            action(t)
            lab.encryptionChanged(t, true)
            assertFalse(lab.systemBond(t, device, true))
            assertEquals(reason, lab.stage())
            assertEquals(Delivery.IGNORED, send(t))
            val fresh = subscribe()
            action(t)
            assertEquals(Stage.SUBSCRIBED, lab.stage())
            assertEquals(Delivery.IGNORED, send(t))
            assertEquals(Delivery.REVIEW, send(fresh))
            assertNull(lab.preview(t))
            lab.cancel(fresh)
        }
        stop(Stage.BOND_LOST, lab::keyMissing)
        stop(Stage.BOND_LOST) { lab.systemBond(it, device, false) }
        stop(Stage.REVOKED) { lab.encryptionChanged(it, false) }
        stop(Stage.DISCONNECTED, lab::disconnected)
        stop(Stage.CANCELLED, lab::cancel)
        stop(Stage.REVOKED, lab::revoke)
    }

    @Test fun fourSyntheticPeripheralsOnlyFinalCharacteristics() {
        for ((p, payload) in mapOf(Profile.WEIGHT to "00 b132", Profile.PRESSURE to "00 7800 5000 ff07",
            Profile.HEART to "04 4a", Profile.TEMPERATURE to "00 710100ff")) {
            val peer = SyntheticPeripheral(p, scope.copy(sourceInstance = "fixture." + p.name))
            val owner = SyntheticBle(peer, active.copy(scope = peer.registration)) { 0L }
            val t = subscribe(owner, peer)
            for (interim in listOf(0x2A36, 0x2A1E)) {
                assertEquals(Delivery.IGNORED, owner.receive(t, peer, interim, 1, hex(payload), receivedAt))
            }
            assertEquals(Delivery.REVIEW, owner.receive(t, peer, p.characteristic, 1, hex(payload), receivedAt))
            assertEquals(Stage.REVIEW, owner.stage())
        }
    }

    @Test fun slotBEvenWhenMislabelledSelfCannotStart() {
        val peer = SyntheticPeripheral(Profile.WEIGHT, other)
        val owner = SyntheticBle(peer, active.copy(scope = other, ownerSpace = "B")) { 0 }
        assertNull(owner.discoverByUser(other))
    }

    @Test fun expiredScanOrReviewNeverBlocksFreshGestureOrLeaksBytes() {
        val scan = requireNotNull(lab.discoverByUser(scope))
        clock = 15_000
        val first = subscribe()
        assertFalse(lab.selectByUser(scan, device))
        assertEquals(Delivery.REVIEW, send(first))
        assertNotNull(lab.preview(first))
        assertNotNull(lab.rawCopy(first))
        clock += 90_000
        val second = subscribe()
        assertNull(lab.rawCopy(first))
        assertNull(lab.rawCopy(second))
        assertEquals(Delivery.REVIEW, send(second))
        lab.revoke(second)
        assertNull(lab.rawCopy(second))
    }

    @Test fun anotherPeripheralCannotAcquireBusyOwner() {
        val first = subscribe()
        val next = scope.copy(sourceInstance = "fixture.heart")
        val otherPeer = SyntheticPeripheral(Profile.HEART, next)
        assertNull(lab.discoverByUser(next))
        assertFalse(lab.selectByUser(first, otherPeer))
        assertEquals(Delivery.IGNORED, lab.receive(first, otherPeer, 0x2A37, 1, hex("00 3c"), receivedAt))
        assertEquals(Delivery.REVIEW, send(first))
    }
}
