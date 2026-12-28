package org.healthdesk.preview

import android.app.Instrumentation
import android.os.Build
import android.system.Os
import android.system.OsConstants
import java.util.concurrent.TimeUnit

// Instrumentation-only identity check. No permission manipulation or health access.
internal fun coldFixtureMatches(sdk: Int, hardware: String, abi: String, model: String,
                                page: Long, name: String, pkg: String): Boolean {
    if (sdk != 36 || hardware != "ranchu" || abi != "x86_64" ||
        pkg != "org.healthdesk.preview.m5hc") return false
    return when (page) {
        4096L -> model == "sdk_gphone64_x86_64" &&
            name in setOf("HD05eSynthetic", "HD05eFinal4K")
        16384L -> model == "sdk_gphone16k_x86_64" && name == "HD05eFinal16K"
        else -> false
    }
}

// Exact single LF-terminated property value, no whitespace stripping or host-supplied fallback.
internal fun decodeColdGuestName(raw: ByteArray): String? =
    listOf("HD05eSynthetic", "HD05eFinal4K", "HD05eFinal16K").singleOrNull {
        raw.contentEquals((it + "\n").toByteArray(Charsets.US_ASCII))
    }

internal fun requireHcColdSyntheticFixture(instrumentation: Instrumentation) {
    check(Build.VERSION.SDK_INT == 36 && Build.HARDWARE == "ranchu" &&
        Build.SUPPORTED_ABIS.first() == "x86_64" &&
        instrumentation.targetContext.packageName == "org.healthdesk.preview.m5hc")
    val process = ProcessBuilder("/system/bin/getprop", "ro.boot.qemu.avd_name")
        .redirectErrorStream(true).start()
    val name = try {
        process.outputStream.close()
        check(process.waitFor(2, TimeUnit.SECONDS) && process.exitValue() == 0) {
            "synthetic guest property unavailable"
        }
        val raw = process.inputStream.use { it.readNBytes(65) }
        checkNotNull(decodeColdGuestName(raw)) { "synthetic guest property unavailable" }
    } finally {
        if (process.isAlive) process.destroyForcibly()
        process.inputStream.close()
    }
    check(coldFixtureMatches(Build.VERSION.SDK_INT, Build.HARDWARE, Build.SUPPORTED_ABIS.first(),
        Build.MODEL, Os.sysconf(OsConstants._SC_PAGESIZE), name,
        instrumentation.targetContext.packageName)) { "wrong synthetic cold fixture" }
}
