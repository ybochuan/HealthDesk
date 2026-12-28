package org.healthdesk.ble

import org.healthdesk.preview.ExperimentRevocations
import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothGattService
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothStatusCodes

/**
 * Detached API 36 client edge, omitted from all Gradle source sets. No registered caller.
 * Public API 36.0 does not expose attempt-bound LE encryption proof. No caller-accessible
 * start, selection, grant or link provider is supplied here.
 */
internal class DetachedM7GattCallback private constructor(
    private val selected: BluetoothDevice, private val profile: Profile, owner:Any, lease:Any, epoch:Long,
    currentGrant:()->GrantView<BluetoothDevice>?, currentLink:()->LinkView<BluetoothDevice,BluetoothGatt>?,
    elapsedRealtime:()->Long
): BluetoothGattCallback(), AutoCloseable {
    private val session=SubscriptionLifecycle<BluetoothDevice,BluetoothGatt,BluetoothGattService,
        BluetoothGattCharacteristic,BluetoothGattDescriptor>(
        selected,profile,owner,lease,epoch,currentGrant,currentLink,elapsedRealtime,BluetoothGatt::close)

    private var driver:AttemptDriver<BluetoothDevice,BluetoothGatt,BluetoothGattService,
        BluetoothGattCharacteristic,BluetoothGattDescriptor>?=null

    /**
     * Trust boundary for a FUTURE independent, reviewed source; no implementation or UI here.
     * originalGrant must capture an explicit user selection, exclusive MemberGate claim + lease
     * and a separately verified device, never a bond/name/address; currentLink may never turn
     * peer-level broadcasts into client-bound evidence in the presence of ambiguity.
     */
    private interface Evidence {
        // Atomically attach before the first SDK call. All callbacks and removal run on main.
        // Return null on absent/retired/replaced claim, unsupported proof source, or no authority.
        fun attach(claim:ExperimentRevocations.Claim, lease:Any, epoch:Long, peer:BluetoothDevice,
            revoked:()->Unit):AutoCloseable?
        fun originalGrant():GrantView<BluetoothDevice>?
        fun currentLink():LinkView<BluetoothDevice,BluetoothGatt>?
    }

    internal enum class Availability { UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF }

    companion object {
        // Expose the reason, not an injectable boolean that would allow arbitrary client creation.
        fun availability():Availability = Availability.UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF

        /**
         * API 36 SDK type-check only; no callable composition entry. The encryption broadcast
         * identifies a device and transport, not this attempt/client. Even a genuine current
         * member claim and successful user picker cannot make that broadcast attempt-bound.
         */
        @Suppress("unused")
        private fun startSelected(context:Context, selected:BluetoothDevice, profile:Profile, owner:ExperimentRevocations.Claim,
            lease:Any, epoch:Long, evidence:Evidence?):DetachedM7GattCallback? {
            if(evidence==null || Looper.myLooper()!==Looper.getMainLooper()) return null
            val app=context.applicationContext
            val handler=Handler(Looper.getMainLooper())
            val grant={
                if(app.checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT)!=PackageManager.PERMISSION_GRANTED) null
                else evidence.originalGrant()
            }
            val cb=DetachedM7GattCallback(selected,profile,owner,lease,epoch,grant,
                evidence::currentLink,SystemClock::elapsedRealtime)
            val ops=AttemptDriver(cb.session,selected,profile) { action ->
                val watch=evidence.attach(owner,lease,epoch,selected,cb::close) ?: return@AttemptDriver null
                val task=Runnable { action() }
                var scheduled=false
                try {
                    scheduled=handler.postDelayed(task,30_000)
                    if(!scheduled) null else ({ try { handler.removeCallbacks(task) } finally { watch.close() } })
                } finally { if(!scheduled) watch.close() }
            }
            cb.driver=ops
            ops.start({ selected.connectGatt(app,false,cb,BluetoothDevice.TRANSPORT_LE,
                BluetoothDevice.PHY_LE_1M_MASK,handler) }, BluetoothGatt::getDevice, BluetoothGatt::close)
            return cb // a handle, NOT success or a subscription; close on every owner revocation.
        }
    }

    private inline fun observe(g:BluetoothGatt, event:(BluetoothDevice)->Unit) {
        try { event(g.device) } catch (_: SecurityException) { session.unreadableClient(g) }
        finally { driver?.afterBoundary() }
    }
    override fun onConnectionStateChange(gatt: BluetoothGatt, status:Int, newState:Int) = observe(gatt) {
        session.connected(it,gatt,status==BluetoothGatt.GATT_SUCCESS && newState==BluetoothProfile.STATE_CONNECTED)
        driver?.discover(it,gatt,BluetoothGatt::discoverServices)
        Unit
    }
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
        driver?.subscribe(p,gatt,{g,h->g.setCharacteristicNotification(h,true)},
            {g,d,v->g.writeDescriptor(d,v)==BluetoothStatusCodes.SUCCESS})
        Unit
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
    val releaseFailed get()=session.releaseFailed || driver?.releaseFailed==true
    override fun close() { driver?.close() ?: session.close() }
}
