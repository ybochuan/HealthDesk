package org.healthdesk.ble

import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import org.junit.Assert.*
import org.junit.Test
import java.lang.reflect.Modifier

/** Executed against the exact SDK public stub; no Android API is invoked. */
class Api36AdmissionTest {
    @Test fun applicationCannotCallAnSdkStartWithSyntheticEvidence() {
        val companion=DetachedM7GattCallback.Companion::class.java
        // The previous candidate exposed the SDK invocation with caller-provided Evidence.
        // A public ordinary Android 36 client cannot supply exact-link proof; deny composition.
        val start=companion.declaredMethods.filter { it.name=="startSelected" }
        assertEquals(DetachedM7GattCallback.Availability.UNAVAILABLE_NO_ATTEMPT_BOUND_LINK_PROOF,
            DetachedM7GattCallback.availability())
        assertFalse(start.isEmpty())
        assertTrue(start.all { Modifier.isPrivate(it.modifiers) })
        assertTrue(DetachedM7GattCallback::class.java.declaredClasses
            .single { it.simpleName=="Evidence" }.let { Modifier.isPrivate(it.modifiers) })
    }

    @Test fun callbackCannotBeConstructedByOrdinaryKotlinCallers() {
        val constructors=DetachedM7GattCallback::class.java.declaredConstructors
        assertTrue(constructors.all { Modifier.isPrivate(it.modifiers) || it.isSynthetic })
    }

    @Test fun official36ProvidesPeerScopedEncryptionEventButNoSessionScopedQueryOrCallback() {
        val device=BluetoothDevice::class.java
        assertNotNull(device.getField("ACTION_ENCRYPTION_CHANGE"))
        assertNotNull(device.getField("EXTRA_DEVICE"))
        assertNotNull(device.getField("EXTRA_TRANSPORT"))
        assertNotNull(device.getField("EXTRA_ENCRYPTION_STATUS"))
        assertNotNull(device.getField("EXTRA_ENCRYPTION_ENABLED"))
        assertNotNull(device.getField("EXTRA_KEY_SIZE"))
        assertNotNull(device.getField("EXTRA_ENCRYPTION_ALGORITHM"))
        assertFalse(device.methods.any { it.name=="getEncryptionStatus" })
        assertFalse(BluetoothGatt::class.java.declaredMethods.any { it.name.contains("encrypt",true) })
        assertFalse(BluetoothGattCallback::class.java.declaredMethods.any { it.name.contains("encrypt",true) })
    }
}
