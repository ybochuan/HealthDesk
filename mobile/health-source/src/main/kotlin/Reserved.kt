package org.healthdesk.source

/** No session, permission, discovery, token or transport implementation in this candidate. */
sealed interface DevicePort {
    fun read(): Result
}

enum class ReservedDevice : DevicePort {
    CLASSIC_SPP, WIFI_LAN, USB_OTG, NFC;

    val metrics: Set<Metric> get() = emptySet()
    override fun read() = Fault.UNAVAILABLE
    fun matrixRow() = "$name RESERVED/UNAVAILABLE"
}

/** Documentation-only routes. No Android bridge to HealthKit. */
enum class PlannedProvider(val transport: Transport, val platform: String) {
    XINGZHE(Transport.API, "vendor-specific"),
    IGPSPORT(Transport.API, "vendor-specific"),
    HEALTH_KIT(Transport.SDK, "iOS"),
    VENDOR_SDK(Transport.SDK, "vendor-specific"),
    VENDOR_CLOUD(Transport.API, "vendor-specific"),
    HONOR_HEALTH_SDK(Transport.SDK, "Android/vendor-specific"),
    HONOR_HEALTH_CLOUD(Transport.API, "vendor-specific"),
    HONOR_WEAR_KIT(Transport.SDK, "Android/vendor-specific");

    val availability get() = Fault.UNAVAILABLE
    fun matrixRow() = "$name $transport PLANNED/UNAVAILABLE"
}

/** A session grant never conveys permission to read a route. */
internal object ExerciseRoute : DevicePort {
    override fun read() = Fault.UNAVAILABLE
    const val row = "GPS RESERVED/UNAVAILABLE"
}
