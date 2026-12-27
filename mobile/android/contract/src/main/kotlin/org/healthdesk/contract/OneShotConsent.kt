package org.healthdesk.contract

/** A preview handle belongs to one lease, stage/identity and in-memory controller.
 * Recomposition never grants permission. Invalidation is terminal for this visit. */
class OneShotConsent {
    class Preview internal constructor(internal val epoch: Long, internal val identity: String)
    private var active: Preview? = null
    private var valid = true
    @Synchronized fun preview(epoch: Long, identity: String): Preview {
        check(valid && epoch >= 0 && identity.isNotBlank())
        return Preview(epoch, identity).also { active = it }
    }
    @Synchronized fun consume(p: Preview, epoch: Long, identity: String): Boolean {
        if (!valid || active !== p || p.epoch != epoch || p.identity != identity) return false
        active = null
        return true
    }
    @Synchronized fun invalidate() { active = null; valid = false }
}