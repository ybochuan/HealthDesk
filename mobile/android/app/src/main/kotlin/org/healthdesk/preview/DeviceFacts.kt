package org.healthdesk.preview

internal enum class Support { AVAILABLE, UNAUTHORIZED, UNAVAILABLE, RESERVED }
internal enum class Capability(val label: Int) {
    CREDENTIAL(R.string.credential), BINDING(R.string.binding),
    HEALTH(R.string.health), BLUETOOTH(R.string.bluetooth), NETWORK(R.string.sync),
    BACKUP(R.string.transfer)
}

/** Diagnostic projection only. It cannot issue a lease or start work. */
internal data class DeviceFacts(val secure: Boolean, val checkedAt: Long) {
    fun support(item: Capability) = when (item) {
        Capability.CREDENTIAL -> if (secure) Support.AVAILABLE else Support.UNAVAILABLE
        Capability.BINDING -> Support.UNAUTHORIZED
        Capability.HEALTH, Capability.BLUETOOTH, Capability.NETWORK, Capability.BACKUP -> Support.RESERVED
    }
}
