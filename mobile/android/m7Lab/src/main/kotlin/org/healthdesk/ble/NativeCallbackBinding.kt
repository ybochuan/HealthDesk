package org.healthdesk.ble

import java.time.Instant

/**
 * Synthetic platform callback registration contract. A future audited Android
 * adapter must capture the original GATT client, its exact service instance and
 * characteristic instance after independent connection/security evidence. Equal
 * UUIDs do not imply equal instances. This type does not call Android or provide
 * any authority, and stays internal to the candidate.
 */
internal class NativeCallbackBinding private constructor(
    private val bridge: FixtureNativeBridge,
    private val connection: FixtureNativeBridge.Connection,
    private val peer: SyntheticPeripheral,
    private val client: Any,
    private val serviceInstance: Any,
    private val characteristicInstance: Any
) {
    fun deliver(observedPeer: SyntheticPeripheral, observedClient: Any, observedService: Any,
                observedCharacteristic: Any, bytes: ByteArray, receivedAt: Instant): Delivery {
        if (peer !== observedPeer || client !== observedClient || serviceInstance !== observedService ||
            characteristicInstance !== observedCharacteristic) return Delivery.IGNORED
        return bridge.measurement(connection, peer, client, peer.profile.service,
            peer.profile.characteristic, bytes, receivedAt)
    }

    companion object {
        /** Called only after matching the complete profile and subscription evidence. */
        fun bind(bridge: FixtureNativeBridge, connection: FixtureNativeBridge.Connection,
                 peer: SyntheticPeripheral, client: Any, serviceInstance: Any,
                 characteristicInstance: Any, evidence: Services): NativeCallbackBinding? {
            if (serviceInstance === characteristicInstance || serviceInstance === client ||
                characteristicInstance === client) return null
            if (!bridge.linkEvent(connection, peer, client, evidence)) return null
            return NativeCallbackBinding(bridge, connection, peer, client, serviceInstance, characteristicInstance)
        }
    }
}
