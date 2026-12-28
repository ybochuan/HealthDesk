package org.healthdesk.source

import java.util.UUID

enum class CommitOutcome { COMMITTED, NOT_COMMITTED, UNKNOWN }

/** One bounded local trace, including tombstones. Never a desktop receipt. */
class Commit internal constructor(
    val binding: Permit, val previous: String?, val checkpoint: String?, val rows: List<Change>,
    val operationId: UUID = UUID.randomUUID(),
    val adapterVersion: String? = null, val readRequestId: UUID? = null
)

fun interface Storage {
    /**
     * Atomically compare binding/adapterVersion/previous position and apply the exact batch.
     * readRequestId identifies the final verified page in this in-process trace, not a desktop receipt.
     * Journal the operation ID and outcome durably before acknowledging. Only
     * NOT_COMMITTED proves no write; exceptions and uncertain outcomes are UNKNOWN.
     */
    fun commit(batch: Commit): CommitOutcome

    /** Read-only reconciliation of the exact operation, binding, position and rows. */
    fun reconcile(batch: Commit): CommitOutcome = CommitOutcome.UNKNOWN
}

/** All grant changes and projections for a member session must share this monitor. */
class Owner private constructor(internal val storage: Storage?) {
    private val lock = Any()
    fun <T> fence(block: () -> T): T = synchronized(lock, block)

    companion object {
        val disabled = Owner(null)
        internal fun synthetic(storage: Storage) = Owner(storage)
    }
}
