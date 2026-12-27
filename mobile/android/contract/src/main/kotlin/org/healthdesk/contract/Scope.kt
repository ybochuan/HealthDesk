package org.healthdesk.contract

enum class Mode { SELF, DELEGATE }
enum class Capture { MANUAL, SYSTEM }

/** Local cancellation fence. Passing it is never desktop authorization. */
data class SpaceLease(val space: String, val slot: String, val epoch: Long, val mode: Mode) {
    init { require(space.isNotBlank() && slot.isNotBlank() && epoch > 0) }
}

data class ReadScope(val lease: SpaceLease, val capture: Capture, val sourceInstance: String) {
    init { require(sourceInstance.isNotBlank()) }

    fun accepts(live: ReadScope?, systemPermission: Boolean, systemOwner: String?): Boolean =
        this == live && (capture == Capture.MANUAL ||
            (lease.mode == Mode.SELF && systemPermission && systemOwner == lease.space))
}
