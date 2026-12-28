package org.healthdesk.source

import java.time.Instant
import org.healthdesk.contract.*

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
    val planned = PlannedProvider.entries.associate { it.name to it.transport }
    check(planned["HONOR_HEALTH_SDK"] == Transport.SDK)
    check(planned["HONOR_HEALTH_CLOUD"] == Transport.API)
    check(planned["HONOR_WEAR_KIT"] == Transport.SDK)
    for (route in listOf("HONOR_HEALTH_SDK", "HONOR_HEALTH_CLOUD", "HONOR_WEAR_KIT")) {
        check(Registry(emptyList()).matrix().single { it.startsWith(route+" ") }.endsWith("PLANNED/UNAVAILABLE"))
    }
    check(HonorHealthSdk.changes(null) == Fault.UNAVAILABLE)
    check(HonorHealthCloud.read(null,null) == Fault.UNAVAILABLE)
    var writes = 0
    val owner = Owner.synthetic { writes++; CommitOutcome.COMMITTED }
    val from = Instant.parse("2026-12-01T00:00:00Z")
    for (transport in listOf(Transport.SDK, Transport.API)) {
        val source = Source("honor","CN","synthetic",transport)
        val cap = Capability(Metric.WEIGHT, changes=true)
        val permit = Permit(source, ReadScope(SpaceLease("A","slot",1,Mode.SELF),Capture.SYSTEM,source.instance),
            "partition",1,cap,from,from.plusSeconds(60))
        val reader = Reader(Registry(listOf(source to cap)),permit,owner){permit}
        val status = if (transport==Transport.SDK) reader.sdk(HonorHealthSdk) else reader.api(HonorHealthCloud)
        check(status == Status.UNAVAILABLE)
        check(reader.snapshot().phase == Phase.UNAVAILABLE && reader.view() == null)
    }
    check(writes == 0)
    println("PASS Honor SDK/cloud unavailable, no data or commits, Wear Kit reserved")
    println("PASS reserved device ports, platform declarations, original four-way dispatch")
}
