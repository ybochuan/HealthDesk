package org.healthdesk.source

/** One bounded local trace, including tombstones. Never a desktop receipt. */
class Commit internal constructor(
    val binding: Permit, val previous: String?, val checkpoint: String?, val rows: List<Change>
)

fun interface Storage {
    /** Compare binding and previous position and apply atomically. False means no write. */
    fun commit(batch: Commit): Boolean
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
