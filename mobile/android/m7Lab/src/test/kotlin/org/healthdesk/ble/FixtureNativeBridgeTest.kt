package org.healthdesk.ble

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

class FixtureNativeBridgeTest {
    private val lease = SpaceLease("fixture-a", "A", 1, Mode.SELF)
    private val scope = ReadScope(lease, Capture.SYSTEM, "fixture")
    private val stamp = Instant.parse("2026-12-28T00:00:00Z")
    private var clock = 0L
    private val proof = ForegroundProof(true, true, true, true)
    private fun state(serial: Long, current: ReadScope = scope, locked: Boolean = false) =
        AdapterState(BleObservation(serial, Signals(current, current.lease.space, ble = true,
            enabled = true, scan = true, connect = true, foreground = true,
            adapterEnabled = true), proof), true, true, locked)
    private val connected = ConnectionChange(0, true)
    private val encrypted = EncryptionChange(Transport.LE, 0, true, Algorithm.AES, 16)
    private fun bridge(vararg devices: SyntheticPeripheral) =
        FixtureNativeBridge(devices.toList(), state(1, devices.first().registration), { clock },
            FixtureConnectionPort { _, _ -> })

    private fun authorized(b: FixtureNativeBridge, device: SyntheticPeripheral, client: Any): FixtureNativeBridge.Connection {
        val a = requireNotNull(b.discoverByUser(device))
        assertTrue(b.selectByUser(a))
        assertTrue(b.pairByUser(a))
        assertTrue(b.bondEvent(a, device, Bond.BONDING))
        assertTrue(b.bondEvent(a, device, Bond.BONDED))
        assertTrue(b.bindSelfByUser(a, device.registration))
        return requireNotNull(b.authorizeOnceByUser(a, client))
    }

    private fun subscribe(b: FixtureNativeBridge, c: FixtureNativeBridge.Connection,
                          d: SyntheticPeripheral, client: Any) {
        assertTrue(b.linkEvent(c, d, client, connected))
        assertTrue(b.linkEvent(c, d, client, encrypted))
        assertTrue(b.linkEvent(c, d, client, Services(true, d.profile.service,
            d.profile.characteristic, d.profile.notify)))
    }

    @Test fun callbackMustUseOriginalClientPeerAndConnectionGeneration() {
        val d = SyntheticPeripheral(Profile.WEIGHT, scope)
        val counterfeit = SyntheticPeripheral(Profile.WEIGHT, scope)
        bridge(d).use { b ->
            val client = Any()
            val old = authorized(b, d, client)
            assertTrue(b.cancel(old.attempt))
            val fresh = authorized(b, d, client) // Even deliberate reuse cannot revive the old generation.
            assertNotSame(old, fresh)
            assertFalse(b.linkEvent(old, d, client, connected))
            assertFalse(b.linkEvent(fresh, counterfeit, client, connected))
            assertFalse(b.linkEvent(fresh, d, Any(), connected))
            subscribe(b, fresh, d, client)
            assertEquals(Delivery.IGNORED, b.measurement(old, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            assertNull(b.preview(fresh.attempt))
            assertEquals(Delivery.REVIEW, b.measurement(fresh, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            assertNotNull(b.preview(fresh.attempt))
        }
    }

    @Test fun unissuedConnectionCannotRebindTheOriginalAttemptToAnotherClient() {
        val d = SyntheticPeripheral(Profile.WEIGHT, scope)
        bridge(d).use { b ->
            val client = Any()
            val real = authorized(b, d, client)
            val forgedClient = Any()
            val forged = FixtureNativeBridge.Connection(real.attempt, forgedClient)
            val copied = FixtureNativeBridge.Connection(real.attempt, client)
            assertFalse(b.linkEvent(forged, d, forgedClient, connected))
            assertFalse(b.linkEvent(copied, d, client, connected))
            subscribe(b, real, d, client)
            assertEquals(Delivery.IGNORED, b.measurement(copied, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            assertEquals(Delivery.REVIEW, b.measurement(real, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
        }
    }

    @Test fun registeredServiceAndCharacteristicMustBothMatchForEachSupportedProfile() {
        val examples = mapOf(Profile.WEIGHT to "00 b132", Profile.PRESSURE to "00 7800 5000 5a00",
            Profile.HEART to "00 3d", Profile.TEMPERATURE to "00 710100ff")
        assertEquals(Profile.entries.toSet(), examples.keys)
        for ((profile, bytes) in examples) {
            val d = SyntheticPeripheral(profile, scope)
            bridge(d).use { b ->
                val client = Any()
                val c = authorized(b, d, client)
                subscribe(b, c, d, client)
                assertEquals(Delivery.IGNORED, b.measurement(c, d, client, profile.service + 1,
                    profile.characteristic, hex(bytes), stamp))
                assertEquals(Delivery.IGNORED, b.measurement(c, d, client, profile.service,
                    profile.characteristic + 1, hex(bytes), stamp))
                assertNull(b.preview(c.attempt))
                assertEquals(Delivery.REVIEW, b.measurement(c, d, client, profile.service,
                    profile.characteristic, hex(bytes), stamp))
                assertSame(d, b.preview(c.attempt)?.peripheral)
            }
        }
    }

    @Test fun lockRevokesGenerationAndLateRestoredCallbacksCannotReopenIt() {
        val d = SyntheticPeripheral(Profile.WEIGHT, scope)
        val replacement = SyntheticPeripheral(Profile.WEIGHT, scope.copy(lease = lease.copy(epoch = 2)))
        bridge(d, replacement).use { b ->
            val client = Any()
            val c = authorized(b, d, client)
            subscribe(b, c, d, client)
            assertTrue(b.publish(state(2, locked = true)))
            assertTrue(b.publish(state(3)))
            assertFalse(b.linkEvent(c, d, client, connected))
            assertEquals(Delivery.IGNORED, b.measurement(c, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            assertNull(b.discoverByUser(d))
            assertTrue(b.publish(state(4, replacement.registration)))
            assertNotNull(b.discoverByUser(replacement))
        }
    }

    @Test fun failedConnectionAndCancellationNeverDeliverLateMeasurements() {
        val d = SyntheticPeripheral(Profile.WEIGHT, scope)
        bridge(d).use { b ->
            val client = Any()
            val c = authorized(b, d, client)
            assertFalse(b.linkEvent(c, d, client, ConnectionChange(133, true)))
            assertFalse(b.linkEvent(c, d, client, connected))
            assertEquals(Delivery.IGNORED, b.measurement(c, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            val next = authorized(b, d, client)
            subscribe(b, next, d, client)
            assertTrue(b.cancel(next.attempt))
            assertEquals(Delivery.IGNORED, b.measurement(next, d, client, d.profile.service,
                d.profile.characteristic, hex("00 b132"), stamp))
            assertNull(b.preview(next.attempt))
        }
    }

    @Test fun crossBridgeAndUnregisteredPeerCannotBorrowAnAttempt() {
        val d = SyntheticPeripheral(Profile.WEIGHT, scope)
        bridge(d).use { first ->
            bridge(d).use { second ->
                assertNull(first.discoverByUser(SyntheticPeripheral(Profile.WEIGHT, scope)))
                val c = authorized(first, d, Any())
                assertFalse(second.selectByUser(c.attempt))
                assertFalse(second.linkEvent(c, d, Any(), connected))
                assertNull(second.preview(c.attempt))
            }
        }
    }
}
