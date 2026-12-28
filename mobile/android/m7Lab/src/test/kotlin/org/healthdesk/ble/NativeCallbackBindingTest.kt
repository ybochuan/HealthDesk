package org.healthdesk.ble

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

class NativeCallbackBindingTest {
    private val scope = ReadScope(SpaceLease("fixture", "A", 1, Mode.SELF), Capture.SYSTEM, "fixture.scale")
    private val device = SyntheticPeripheral(Profile.WEIGHT, scope)
    private val proof = ForegroundProof(true, true, true, true)
    private val state = AdapterState(BleObservation(1, Signals(scope, scope.lease.space, ble = true,
        enabled = true, scan = true, connect = true, foreground = true, adapterEnabled = true), proof),
        true, true, false)
    private val stamp = Instant.EPOCH
    private val frame = hex("00 b132")

    private fun connect(b: FixtureNativeBridge, client: Any): FixtureNativeBridge.Connection {
        val a = requireNotNull(b.discoverByUser(device))
        assertTrue(b.selectByUser(a))
        assertTrue(b.pairByUser(a))
        assertTrue(b.bondEvent(a, device, Bond.BONDING))
        assertTrue(b.bondEvent(a, device, Bond.BONDED))
        assertTrue(b.bindSelfByUser(a, scope))
        val c = requireNotNull(b.authorizeOnceByUser(a, client))
        assertTrue(b.linkEvent(c, device, client, ConnectionChange(0, true)))
        assertTrue(b.linkEvent(c, device, client, EncryptionChange(Transport.LE, 0, true, Algorithm.AES, 16)))
        return c
    }

    @Test fun identicalUuidInstancesCannotSubstituteForOriginalServiceOrCharacteristic() {
        FixtureNativeBridge(listOf(device), state, { 0L }, FixtureConnectionPort { _, _ -> }).use { b ->
            val client = Any(); val service = Any(); val characteristic = Any()
            val c = connect(b, client)
            val binding = requireNotNull(NativeCallbackBinding.bind(b, c, device, client, service, characteristic,
                Services(true, device.profile.service, device.profile.characteristic, false)))
            assertEquals(Delivery.IGNORED, binding.deliver(device, client, Any(), characteristic, frame, stamp))
            assertEquals(Delivery.IGNORED, binding.deliver(device, client, service, Any(), frame, stamp))
            assertNull(b.preview(c.attempt))
            assertEquals(Delivery.REVIEW, binding.deliver(device, client, service, characteristic, frame, stamp))
        }
    }

    @Test fun retiredBindingCannotBeRelabelledForNewConnectionEvenWithSameClientAndInstances() {
        FixtureNativeBridge(listOf(device), state, { 0L }, FixtureConnectionPort { _, _ -> }).use { b ->
            val client = Any(); val service = Any(); val characteristic = Any()
            val old = connect(b, client)
            val evidence = Services(true, device.profile.service, device.profile.characteristic, false)
            val prior = requireNotNull(NativeCallbackBinding.bind(b, old, device, client, service, characteristic, evidence))
            assertTrue(b.revoke(old.attempt))
            val fresh = connect(b, client)
            val next = requireNotNull(NativeCallbackBinding.bind(b, fresh, device, client, service, characteristic, evidence))
            assertEquals(Delivery.IGNORED, prior.deliver(device, client, service, characteristic, frame, stamp))
            assertNull(b.preview(fresh.attempt))
            assertEquals(Delivery.REVIEW, next.deliver(device, client, service, characteristic, frame, stamp))
        }
    }
}
