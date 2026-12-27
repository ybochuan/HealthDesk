package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test

class CredentialWindowTest {
    @Test fun allFourNativeSignalsAreNecessary() {
        val eligible = CredentialWindow(true, true, true, true)
        assertTrue(eligible.eligible)
        assertFalse(eligible.copy(observedFocus = false).eligible)
        assertFalse(eligible.copy(actualFocus = false).eligible)
        assertFalse(eligible.copy(topResumed = false).eligible)
        assertFalse(eligible.copy(resumed = false).eligible)
    }

    @Test fun lateLifecycleResumeAndPaneFocusDoNotAuthorizeEarly() {
        val started = CredentialWindow(true, true, true, false)
        assertFalse(started.eligible)
        assertTrue(started.copy(resumed = true).eligible)
        val neighborTop = CredentialWindow(true, true, false, true)
        assertFalse(neighborTop.eligible)
        assertTrue(neighborTop.copy(topResumed = true).eligible)
        assertFalse(neighborTop.copy(topResumed = true, actualFocus = false).eligible)
    }
}
