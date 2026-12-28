package org.healthdesk.contract.vendor

internal data class Cursor(val ticket: Ticket, val page: String?, val change: String)
internal data class Page(val expected: Cursor, val nextPage: String?, val change: String,
    val rows: List<Reading>, val deleted: Set<Key> = emptySet(), val expired: Boolean = false)
internal sealed interface Result
internal data object Applied : Result
internal data object Stopped : Result
internal data object Rebuild : Result

/** Single-threaded synthetic trace only. No persistence or platform handles.
 * 'page' walks the baseline with change C0 fixed, then null selects changes.
 * Expiry blocks this trace until an explicit new baseline; it never erases history.
 */
internal class Fixture(first: Cursor, private val matrix: Matrix) {
    private data class State(val cursor: Cursor, val heads: Map<Key,Reading> = emptyMap(),
        val tombstones: Set<Key> = emptySet(), val visited: Set<Cursor> = emptySet())
    private var state = State(first)
    private var closed = false
    private var observed = java.time.Instant.MIN
    private val ticket = first.ticket
    private val grant = ticket.grant
    private val source = grant.source
    val cursor get() = state.cursor

    init { require(!first.page.isNullOrBlank() && first.change.isNotBlank()) }

    // Inspection of synthetic test state only, not a read endpoint.
    fun head(key: Key) = state.heads[key]?.snapshot()

    private fun permits(live: Live): Boolean {
        fun can(op: Op) = matrix.allowed(source.route,op,live.now)?.covers(grant.requested) == true
        // This fixture has one combined change feed. Gate both operations before fetching.
        if (closed || live.now < observed || Synthetic.open(grant,live,matrix) != Ready(ticket) ||
            (cursor.page == null && (!grant.permissions.changes || !grant.permissions.deleteNotice ||
                !can(Op.CHANGES) || !can(Op.DELETE_NOTICE)))) {
            closed = true
            return false
        }
        observed = live.now
        return true
    }

    fun read(expected: Cursor, live: () -> Live, fetch: () -> Page): Result {
        val before = state
        if (closed || expected != cursor || !permits(live())) return Stopped
        val page = fetch()
        val current = live()
        if (!permits(current) || state !== before || page.expected != expected) return Stopped
        if (page.expired) {
            closed = true
            return Rebuild
        }

        val baseline = expected.page != null
        val next = Cursor(ticket,page.nextPage,page.change)
        if (page.change.isBlank() || page.nextPage?.isBlank() == true || next == expected ||
            next in before.visited || page.rows.size > 100 || page.deleted.size > 100) return Stopped
        if (baseline && (page.change != expected.change || page.deleted.isNotEmpty())) return Stopped
        if (!baseline && page.nextPage != null) return Stopped
        if (page.deleted.any { !it.belongsTo(source) }) return Stopped

        val retired = before.tombstones + page.deleted
        val heads = before.heads.toMutableMap()
        page.deleted.forEach { heads.remove(it) }
        for (input in page.rows) {
            val row = input.snapshot()
            if (!row.valid(source,grant.requested,current.now)) return Stopped
            if (row.key in retired) continue
            if (!row.follows(heads[row.key])) return Stopped
            heads[row.key] = row
        }
        val candidate = State(next,heads,retired,before.visited + expected)
        if (!permits(live()) || state !== before) return Stopped
        state = candidate
        return Applied
    }
}
