package org.healthdesk.preview

/** Only for the foreground m5Hc member worker. Never hold its lease across an SDK suspend call. */
internal suspend fun withVerifiedSdkFact(lease: MemberGate.ExperimentLease, refresh: suspend () -> Unit,
    checkScope: () -> Unit, read: () -> HcLocalFact, consume: (HcLocalFact) -> Unit) {
    refresh()
    val selected = lease.commit {
        checkScope()
        read().also { checkScope() }
    }
    refresh()
    lease.commit {
        checkScope()
        consume(selected)
    }
}
