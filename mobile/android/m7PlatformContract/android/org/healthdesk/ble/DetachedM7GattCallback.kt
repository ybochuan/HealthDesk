package org.healthdesk.ble

import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothGattService
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothStatusCodes

/**
 * Detached API 36 passive edge, never registered, no operational driver or Gradle source set.
 * One explicit foreground selection, one exclusive original grant and a fresh GATT per callback.
 * No real authority or link provider is implemented by this candidate.
 */
internal class DetachedM7GattCallback(
    selected: BluetoothDevice, private val profile: Profile, owner:Any, lease:Any, epoch:Long,
    currentGrant:()->GrantView<BluetoothDevice>?, currentLink:()->LinkView<BluetoothDevice,BluetoothGatt>?,
    elapsedRealtime:()->Long
): BluetoothGattCallback(), AutoCloseable {
    private val session=SubscriptionLifecycle<BluetoothDevice,BluetoothGatt,BluetoothGattService,
        BluetoothGattCharacteristic,BluetoothGattDescriptor>(
        selected,profile,owner,lease,epoch,currentGrant,currentLink,elapsedRealtime,BluetoothGatt::close)

    /** False: handoff did not take ownership; the caller must release its own returned client. */
    fun takeReturnedClient(g:BluetoothGatt):Boolean = try { session.returned(g.device,g) }
        catch (_: SecurityException) { session.unreadableClient(g); false }

    private inline fun observe(g:BluetoothGatt, event:(BluetoothDevice)->Unit) {
        try { event(g.device) } catch (_: SecurityException) { session.unreadableClient(g) }
    }
    override fun onConnectionStateChange(gatt: BluetoothGatt, status:Int, newState:Int) = observe(gatt) {
        session.connected(it,gatt,status==BluetoothGatt.GATT_SUCCESS && newState==BluetoothProfile.STATE_CONNECTED)
    }
    // These three methods accept actual SDK returns from a future exclusive operation owner.
    // No SDK operation is issued here; a delayed callback cannot stand in for its start, or vice versa.
    fun discoveryStartResult(g:BluetoothGatt, accepted:Boolean) = observe(g) {session.discoveryStarted(it,g,accepted)}
    fun localRegistrationResult(g:BluetoothGatt,h:BluetoothGattCharacteristic,accepted:Boolean) =
        observe(g) { session.localRegistered(it,g,h,accepted) }
    fun descriptorWriteStartResult(g:BluetoothGatt,d:BluetoothGattDescriptor,attemptedValue:ByteArray,code:Int) =
        observe(g) { session.writeStarted(it,g,d,attemptedValue,code==BluetoothStatusCodes.SUCCESS) }

    override fun onServicesDiscovered(gatt:BluetoothGatt,status:Int) = observe(gatt) { p ->
        session.services(p,gatt,status==BluetoothGatt.GATT_SUCCESS) {
            // Read cached hierarchy only for the authorized original client after its discovery.
            gatt.services.filter { it.uuid==sigUuid(profile.service) }.map { s ->
                ServiceNode(s,s.uuid,s.type==BluetoothGattService.SERVICE_TYPE_PRIMARY,
                    s.characteristics.filter { it.uuid==sigUuid(profile.characteristic) }.map { h ->
                        CharacteristicNode(h,h.service,h.uuid,
                            h.properties and BluetoothGattCharacteristic.PROPERTY_NOTIFY!=0,
                            h.properties and BluetoothGattCharacteristic.PROPERTY_INDICATE!=0,
                            h.descriptors.filter { it.uuid==sigUuid(0x2902) }.map { d ->
                                DescriptorNode(d,d.characteristic,d.uuid)
                            })
                    })
            }
        }
    }
    override fun onDescriptorWrite(gatt:BluetoothGatt,descriptor:BluetoothGattDescriptor,status:Int) = observe(gatt) { p ->
        session.descriptor(p,gatt,descriptor,status==BluetoothGatt.GATT_SUCCESS) { s,h,d ->
            // A graph replaced since discovery cannot provide the old subscription's receipt.
            s.type==BluetoothGattService.SERVICE_TYPE_PRIMARY &&
                gatt.services.singleOrNull { it.uuid==sigUuid(profile.service) }===s &&
                h.service===s && s.characteristics.singleOrNull { it.uuid==sigUuid(profile.characteristic) }===h &&
                d.characteristic===h && h.descriptors.singleOrNull { it.uuid==sigUuid(0x2902) }===d &&
                h.properties and (if(profile.notify) BluetoothGattCharacteristic.PROPERTY_NOTIFY
                    else BluetoothGattCharacteristic.PROPERTY_INDICATE)!=0
        }
    }
    override fun onServiceChanged(gatt:BluetoothGatt) = observe(gatt) { session.changed(it,gatt) }
    override fun onCharacteristicChanged(gatt:BluetoothGatt,characteristic:BluetoothGattCharacteristic,value:ByteArray) =
        observe(gatt) { p -> characteristic.service?.let { session.packet(p,gatt,it,characteristic,value) }; Unit }
    fun checkDeadline() = session.tick()
    val releaseFailed get()=session.releaseFailed
    override fun close() = session.close()
}
