package org.healthdesk.contract

/** Conservative local bound. The server separately authorizes the same original
 * pairing identifier, authenticated certificate and original receiver window. */
class PairRecoveryWindow(startRequestMs: Long, challengeTtlSeconds: Long,
                         completeRequestMs: Long, invitationDeadlineMs: Long) {
    private val end = minOf(invitationDeadlineMs,
        Math.addExact(startRequestMs, Math.multiplyExact(challengeTtlSeconds, 1000L)),
        Math.addExact(completeRequestMs, 60_000L))
    private var valid = true
    private var last = completeRequestMs
    init {
        require(startRequestMs >= 0 && challengeTtlSeconds in 1L..300L &&
            completeRequestMs >= startRequestMs)
    }
    @Synchronized fun available(now: Long): Boolean {
        if (!valid || now < last || now >= end) {
            valid=false
            return false
        }
        last=now
        return true
    }
    @Synchronized fun consume(now:Long):Boolean {
        if (!available(now)) return false
        valid=false
        return true
    }
    @Synchronized fun invalidate() { valid=false }
}