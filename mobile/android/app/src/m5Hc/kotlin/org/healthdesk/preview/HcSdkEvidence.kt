package org.healthdesk.preview

import java.time.Instant

/** Time-only evidence for complete authorized days. Never infer a count. */
internal data class HcStepIndex(val start:Long,val end:Long,val keepRaw:Boolean)
internal fun sdkStepIndex(start:Instant,end:Instant,from:Instant,until:Instant,today:Instant):HcStepIndex? {
    val closedEnd=minOf(until,today)
    val a=maxOf(start,from)
    val b=minOf(end,closedEnd)
    if(a>=b) return null
    val first=a.toEpochMilli()+if(a.nano%1_000_000==0) 0 else 1
    val last=b.toEpochMilli()
    // An interval shorter than the persisted millisecond granularity cannot
    // prove a positive projected overlap. Do not round beyond its scope.
    if(first>=last) return null
    return HcStepIndex(first,last,start>=from && end<=closedEnd)
}

/** SDK versions compare only for a nonempty client identity; the origin and
 * client-ID anchor are checked independently in the member ledger. */
internal fun sdkComparableVersion(clientId:String?,version:Long):Long? =
    version.takeIf { !clientId.isNullOrBlank() && it>0 }
