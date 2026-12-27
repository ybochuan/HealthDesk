package org.healthdesk.contract

/** A credential request requires all native foreground signals; none implies another. */
data class CredentialWindow(
    val observedFocus: Boolean,
    val actualFocus: Boolean,
    val topResumed: Boolean,
    val resumed: Boolean,
) {
    val eligible: Boolean get() = observedFocus && actualFocus && topResumed && resumed
}
