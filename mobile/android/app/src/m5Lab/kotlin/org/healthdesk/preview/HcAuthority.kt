package org.healthdesk.preview

import java.time.Instant
import java.time.temporal.ChronoUnit

// Synthetic-only domain boundary. No Android health permission or OS data API.
internal enum class HcKind { WEIGHT, SLEEP, STEPS }
internal enum class HcAvailability { AVAILABLE, UNAVAILABLE, UPDATE_REQUIRED }
internal enum class HcAccess { FORBIDDEN, UNAVAILABLE, UPDATE_REQUIRED, UNSUPPORTED, NEEDS_PERMISSION, DENIED, REVOKED, READY }

internal data class HcOwner(val space:String,val slot:Slot,val epoch:Long) {
    init { sourceInstance(space);require(epoch>0) }
}
internal data class HcDevice(val api:Int,val extension:Int,val availability:HcAvailability,val supported:Set<HcKind>) {
    init { require(api>=0 && extension>=0) }
}
internal data class HcProjection(val api:Int?,val extension:Int?,val types:Map<HcKind,HcAccess>,
    val nativeStepPrerequisites:Boolean?=null, val optionalFeatures:List<Int>?=null)
internal data class HcWindow(val requestedFrom:Instant,val effectiveFrom:Instant?,val until:Instant,val historyGap:Boolean)

