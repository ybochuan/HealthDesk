package org.healthdesk.ble

import org.healthdesk.contract.Capture
import org.healthdesk.contract.Mode
import org.healthdesk.contract.ReadScope
import org.healthdesk.contract.SpaceLease
import java.time.Instant
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Tiny cross-module facade for the Android synthetic-only candidate.
 * No arbitrary input, native radio, registered real device, measurement export,
 * persistence or authority grant. A trusted app composition passes a live local
 * lease check; fixture signals are not real Android Bluetooth capability evidence.
 */
class NativeFixtureSession private constructor(
    epoch: Long,
    private val live: () -> Boolean,
    elapsed: () -> Long
) : AutoCloseable {
    enum class Result { REVIEWED, REJECTED }
    private val closed = AtomicBoolean(false)
    private val used = AtomicBoolean(false)
    private val scope = ReadScope(SpaceLease("fixture", "A", epoch, Mode.SELF), Capture.SYSTEM, "fixture.scale")
    private val device = SyntheticPeripheral(Profile.WEIGHT, scope)
    private val bridge = FixtureNativeBridge(listOf(device),
        AdapterState(BleObservation(1, Signals(scope, scope.lease.space, ble = true, enabled = true,
            scan = true, connect = true, foreground = true, adapterEnabled = true),
            ForegroundProof(true, true, true, true)), true, true, false),
        elapsed, FixtureConnectionPort { _, _ -> })

    private fun allowed(): Boolean =
        !closed.get() && runCatching(live).getOrDefault(false) && !closed.get()

    fun runOnce(): Result {
        if (!used.compareAndSet(false, true)) return Result.REJECTED
        try {
            if (!allowed()) return Result.REJECTED
            val a = bridge.discoverByUser(device) ?: return Result.REJECTED
            if (!allowed() || !bridge.selectByUser(a)) return Result.REJECTED
            if (!allowed() || !bridge.pairByUser(a)) return Result.REJECTED
            if (!allowed() || !bridge.bondEvent(a, device, Bond.BONDING)) return Result.REJECTED
            if (!allowed() || !bridge.bondEvent(a, device, Bond.BONDED)) return Result.REJECTED
            if (!allowed() || !bridge.bindSelfByUser(a, scope)) return Result.REJECTED
            if (!allowed()) return Result.REJECTED
            val client = Any() // Opaque synthetic client; never a BluetoothGatt.
            val c = bridge.authorizeOnceByUser(a, client) ?: return Result.REJECTED
            if (!allowed() || !bridge.linkEvent(c, device, client, ConnectionChange(0, true))) return Result.REJECTED
            if (!allowed() || !bridge.linkEvent(c, device, client,
                    EncryptionChange(Transport.LE, 0, true, Algorithm.AES, 16))) return Result.REJECTED
            if (!allowed()) return Result.REJECTED
            val service = Any()
            val characteristic = Any()
            val callback = NativeCallbackBinding.bind(bridge, c, device, client, service, characteristic,
                Services(true, device.profile.service, device.profile.characteristic, device.profile.notify))
                ?: return Result.REJECTED
            if (!allowed() || callback.deliver(device, client, service, characteristic,
                    byteArrayOf(0, 0xb1.toByte(), 0x32), Instant.EPOCH) != Delivery.REVIEW)
                return Result.REJECTED
            return if (allowed() && bridge.preview(a) != null && allowed()) Result.REVIEWED else Result.REJECTED
        } finally {
            // The candidate returns only a synthetic status; never retain a measurement.
            close()
        }
    }

    override fun close() {
        if (closed.compareAndSet(false, true)) bridge.close()
    }

    companion object {
        fun open(self: Boolean, epoch: Long, live: () -> Boolean, elapsed: () -> Long): NativeFixtureSession? =
            if (!self || epoch <= 0 || !runCatching(live).getOrDefault(false)) null
            else NativeFixtureSession(epoch, live, elapsed)
    }
}
