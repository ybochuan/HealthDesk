package org.healthdesk.source

// Keep existing exhaustive transport dispatch source-compatible.
private fun dispatch(t: Transport) = when (t) {
    Transport.SDK -> "sdk"
    Transport.BLE -> "ble"
    Transport.FILE -> "file"
    Transport.API -> "api"
}

internal fun reserved() {
    check(Transport.entries.map(::dispatch) == listOf("sdk", "ble", "file", "api"))
    val expected = listOf("CLASSIC_SPP", "WIFI_LAN", "USB_OTG", "NFC")
    check(Registry.reserved.map { it.name } == expected)
    for (device in Registry.reserved) {
        check(device.read() == Fault.UNAVAILABLE)
        check(device.metrics.isEmpty())
        check(device.matrixRow() == "${device.name} RESERVED/UNAVAILABLE")
        check(device.matrixRow() in Registry(emptyList()).matrix())
    }
    check(PlannedProvider.HEALTH_KIT.transport == Transport.SDK)
    check(PlannedProvider.HEALTH_KIT.platform == "iOS")
    check(PlannedProvider.VENDOR_SDK.transport == Transport.SDK)
    check(PlannedProvider.VENDOR_CLOUD.transport == Transport.API)
    PlannedProvider.entries.forEach { check(it.availability == Fault.UNAVAILABLE) }
    println("PASS reserved device ports, platform declarations, original four-way dispatch")
}
