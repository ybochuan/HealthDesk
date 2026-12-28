package org.healthdesk.preview

import android.content.pm.PackageManager
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Test

/** Actual app UID guard-only test. No health provider call or storage access. */
class HcSdkColdFixtureGateTest {
    @Test fun ordinaryUidGuestPropertyMatches() {
        val instr = InstrumentationRegistry.getInstrumentation()
        requireHcColdSyntheticFixture(instr)
        for (kind in listOf("WEIGHT","SLEEP","STEPS"))
            check(instr.targetContext.checkSelfPermission("android.permission.health.READ_" + kind) ==
                PackageManager.PERMISSION_DENIED) { "guard-only requires no health permission" }
    }
}
