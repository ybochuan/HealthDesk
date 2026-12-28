package org.healthdesk.ble

import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothGattService
import android.bluetooth.BluetoothProfile

/**
 * Compile-only API 36 edge. NO entry point and NO registered callback in any app variant.
 * A future owner creates one callback for an explicit selection, owns foreground revocation,
 * separately verifies link security/CCCD completion, and closes on every loss of authority.
 * Never route to the fixture (which fabricates security evidence), UI, member store or sync.
 */
internal class DetachedM7GattCallback(selected: BluetoothDevice, profile: Profile,
                                      originalLeaseStillAllowed: () -> Boolean) : BluetoothGattCallback(), AutoCloseable {
    private val route = GattIngress<BluetoothDevice,BluetoothGatt,BluetoothGattService,BluetoothGattCharacteristic>(
        selected, profile, originalLeaseStillAllowed, BluetoothGatt::close)

    // Call exactly once, with the return of this callback's own explicit foreground connection.
    // Android does not promise wrapper identity for every path. Mismatch fails closed.
    // On rejected initial handoff, the creator (not the callback) must dispose its returned client.
    fun takeReturnedClient(gatt: BluetoothGatt) = route.takeReturnedClient(gatt.device, gatt)

    override fun onConnectionStateChange(gatt: BluetoothGatt, status: Int, newState: Int) {
        if (status == BluetoothGatt.GATT_SUCCESS && newState == BluetoothProfile.STATE_CONNECTED)
            route.connectedOriginal(gatt.device,gatt)
        else route.invalidateOriginal(gatt.device,gatt)
    }

    override fun onServicesDiscovered(gatt: BluetoothGatt, status: Int) =
        route.discovered(gatt.device,gatt,status == BluetoothGatt.GATT_SUCCESS)

    override fun onServiceChanged(gatt: BluetoothGatt) = route.invalidateOriginal(gatt.device,gatt)

    override fun onDescriptorWrite(gatt: BluetoothGatt, descriptor: BluetoothGattDescriptor, status: Int) {
        // Successful writes do NOT prove subscription; the owner must correlate its exact CCCD operation.
        if (status != BluetoothGatt.GATT_SUCCESS) route.invalidateOriginal(gatt.device,gatt)
    }

    /** No discovery or write here. Check the cached object graph only AFTER independent confirmation. */
    fun bindAfterVerifiedSubscription(gatt: BluetoothGatt, service: BluetoothGattService,
                                      endpoint: BluetoothGattCharacteristic): Boolean =
        try {
            endpoint.service === service && gatt.services.any { it === service } &&
                service.characteristics.any { it === endpoint } &&
                route.bindAfterVerifiedSubscription(gatt.device,gatt,service,endpoint,service.uuid,endpoint.uuid,
                    endpoint.properties and BluetoothGattCharacteristic.PROPERTY_NOTIFY != 0,
                    endpoint.properties and BluetoothGattCharacteristic.PROPERTY_INDICATE != 0)
        } catch (_: SecurityException) {
            route.invalidateOriginal(gatt.device,gatt)
            false
        }

    override fun onCharacteristicChanged(gatt: BluetoothGatt, characteristic: BluetoothGattCharacteristic,
                                         value: ByteArray) {
        val service = characteristic.service ?: return
        route.notification(gatt.device,gatt,service,characteristic,value) // Deliberately discard even FORMAT_VALID.
    }

    // No legacy getValue(), read replies, scanner, autoconnect, bonding, retry, log or result sink.
    val shutdown: Shutdown get() = route.shutdown
    override fun close() = route.close()
}
