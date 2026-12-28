package org.healthdesk.preview

import android.app.Instrumentation
import android.app.UiAutomation
import android.os.Build
import android.os.ParcelFileDescriptor
import android.system.Os
import android.system.OsConstants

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

internal fun requireHcColdSyntheticFixture(instrumentation: Instrumentation) {
    check(Build.VERSION.SDK_INT == 36 && Build.HARDWARE == "ranchu" &&
        Build.SUPPORTED_ABIS.first() == "x86_64" &&
        instrumentation.targetContext.packageName == "org.healthdesk.preview.m5hc")
    // Both reader and synthetic writer run concurrently. No accessibility service is needed.
    val shell = instrumentation.getUiAutomation(UiAutomation.FLAG_DONT_USE_ACCESSIBILITY)
        .executeShellCommand("getprop ro.boot.qemu.avd_name")
    val name = ParcelFileDescriptor.AutoCloseInputStream(shell).bufferedReader().use { it.readText().trim() }
    check(coldFixtureMatches(Build.VERSION.SDK_INT, Build.HARDWARE, Build.SUPPORTED_ABIS.first(),
        Build.MODEL, Os.sysconf(OsConstants._SC_PAGESIZE), name,
        instrumentation.targetContext.packageName)) { "wrong synthetic cold fixture" }
}
