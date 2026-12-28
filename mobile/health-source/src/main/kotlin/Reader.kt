package org.healthdesk.source

private data class Key(val origin: String, val id: String)
private class Entry(val row: Change, val sample: Sample?)
private val digest = Regex("[0-9a-f]{64}")

/**
 * One serialized, bounded in-memory trace per native permit. No storage or receipt authority.
 * Native code owns the access fence and must serialize invalidation with final publication.
 */
class Reader(registry: Registry, internal val permit: Permit, private val current: () -> Permit?) {
    private val route = registry.lookup(permit.source, permit.rights.metric)
    private var entries = mapOf<Key, Entry>()
    private val checkpoints = mutableSetOf<String>()
    private val continuations = mutableSetOf<String>()
    private var checkpoint: String? = null
    private var continuation: String? = null
    private var pages = 0
    private var complete = false
    private var retired = false
    private var expired = false
    private var busy = false

    private fun active(): Boolean {
        if (!retired && route == permit.rights && current() == permit) return true
        retire()
        return false
    }

    private fun retire() {
        retired = true
        entries = emptyMap()
        checkpoints.clear()
        continuations.clear()
        checkpoint = null
        continuation = null
    }

    internal fun ready() = active() && !expired && continuation == null
    fun view(): List<Sample>? = if (ready()) entries.values.mapNotNull { it.sample } else null

    fun sdk(port: Sdk) = read(Transport.SDK) { port.changes(checkpoint) }
    fun api(port: OfficialApi) = read(Transport.API) { port.read(checkpoint, continuation) }
    fun ble(port: Ble) = read(Transport.BLE) { Page(listOf(port.measurement()), null) }
    fun file(port: LocalFile) = read(Transport.FILE) { Page(port.selectedRows(), null) }

    private fun read(transport: Transport, fetch: () -> Result): Status {
        if (permit.source.transport != transport || route == null) return Status.UNAVAILABLE
        if (!active()) return Status.DENIED
        if (complete) return Status.COMPLETE
        if (expired || pages >= 64) {
            expired = true
            return Status.REBUILD
        }
        if (busy) return Status.CONFLICT
        busy = true
        try {
            val result = try {
                fetch()
            } catch (_: SecurityException) {
                Fault.DENIED
            } catch (_: java.io.IOException) {
                Fault.RETRY
            }
            if (!active()) return Status.DENIED
            return when (result) {
                Fault.DENIED -> { retire(); Status.DENIED }
                Fault.UNAVAILABLE -> Status.UNAVAILABLE
                Fault.RETRY -> Status.RETRY
                Fault.EXPIRED -> { expired = true; Status.REBUILD }
                is Page -> stage(result)
            }
        } finally {
            busy = false
        }
    }

    private fun stage(page: Page): Status {
        if (page.rows.size > 100) return Status.INVALID
        val next = page.continuation
        val advance = page.checkpoint
        if (next != null) {
            if (permit.source.transport != Transport.API || advance != null ||
                next.isBlank() || next.length > 2048 || next in continuations) return Status.INVALID
        } else {
            if (permit.rights.changes != (advance != null)) return Status.INVALID
            if (advance != null && (advance.isBlank() || advance.length > 2048 || advance in checkpoints))
                return Status.INVALID
        }
        val proposed = entries.toMutableMap()
        var changed = false
        for (row in page.rows) {
            if (!validId(row.origin) || !validId(row.id)) return Status.INVALID
            if (permit.source.transport == Transport.FILE && !digest.matches(row.origin)) return Status.INVALID
            if (row.client != null && !validId(row.client)) return Status.INVALID
            if (row.version != null && (row.client == null || row.version !in 1..9007199254740991L))
                return Status.INVALID
            val key = Key(row.origin, row.id)
            val previous = proposed[key]?.row
            val sample = if (row.point != null) permit.normalize(row) ?: return Status.INVALID else {
                if (!permit.rights.deletes || previous == null || row.version == null) return Status.INVALID
                null
            }
            if (previous == row) continue
            if (previous != null) {
                if (!permit.rights.changes || previous.client != row.client ||
                    previous.version == null || row.version == null) return Status.CONFLICT
                if (row.version < previous.version) continue
                if (row.version == previous.version || previous.point == null) return Status.CONFLICT
            }
            proposed[key] = Entry(row, sample)
            if (proposed.size > 6400) return Status.REBUILD
            changed = true
        }
        if (!active()) return Status.DENIED
        entries = proposed
        if (permit.source.transport == Transport.API || permit.rights.changes) pages++
        continuation = next
        if (next != null) {
            continuations.add(next)
        } else {
            continuations.clear()
            checkpoint = advance
            if (advance != null) checkpoints.add(advance)
            complete = permit.source.transport == Transport.API && !permit.rights.changes
        }
        return if (changed) Status.STAGED else Status.UNCHANGED
    }
}

/** Explicit single-source projection. Never sum streams or collapse same-time measurements. */
fun select(readers: List<Reader>, preferred: Source?): List<Sample>? {
    val first = readers.firstOrNull()?.permit ?: return null
    if (readers.any { it.permit.account != first.account ||
            it.permit.scope.lease != first.scope.lease || it.permit.rights.metric != first.rights.metric ||
            it.permit.from != first.from || it.permit.until != first.until }) return null
    val selected = readers.singleOrNull { it.permit.source == preferred } ?: return null
    if (readers.any { it !== selected && !it.ready() }) return null
    return selected.view()
}
