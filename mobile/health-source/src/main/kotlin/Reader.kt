package org.healthdesk.source

enum class Phase { UNREAD, READING, PARTIAL, EMPTY, DATA, RETRY, INVALID, UNAVAILABLE, REVOKED, REBUILD, CONFLICT,
    COMMIT_UNKNOWN, REVIEW_REQUIRED }

class Snapshot(val phase: Phase, val lastComplete: List<Sample>?) {
    val fresh get() = phase == Phase.EMPTY || phase == Phase.DATA
    val stale get() = !fresh && lastComplete != null
}

private data class Key(val origin: String, val id: String)
private class Entry(val row: Change, val sample: Sample?)
private class PendingCommit(val batch: Commit, val proposed: Map<Key, Entry>, val advance: String?, val changed: Boolean)
private val digest = Regex("[0-9a-f]{64}")

/**
 * One serialized, bounded in-memory trace per native permit. No storage or receipt authority.
 * Native code owns the access fence and must serialize invalidation with final publication.
 */
class Reader(
    registry: Registry, internal val permit: Permit, internal val owner: Owner = Owner.disabled,
    private val current: () -> Permit?
) {
    private val route = registry.lookup(permit.source, permit.rights.metric)
    private val legacyFixture = registry.legacyFixture
    private var legacyUsed = false
    private var boundPort: BoundPort? = null
    private var entries = mapOf<Key, Entry>()
    private var pending: PendingCommit? = null
    private val checkpoints = mutableSetOf<String>()
    private val continuations = mutableSetOf<String>()
    private var checkpoint: String? = null
    private var continuation: String? = null
    private var pages = 0
    private var complete = false
    private var phase = Phase.UNREAD
    private var published: List<Sample>? = null
    private var retired = false
    private var expired = false
    private var busy = false

    private fun active(): Boolean {
        if (retired) return false
        val live = try { current() } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            null
        } catch (_: Exception) { null } // no trusted current permit: fail closed
        if (route == permit.rights && live == permit && boundPort?.live() != false) return true
        retire()
        return false
    }

    private fun retire() {
        retired = true
        boundPort?.cancel(this)
        phase = Phase.REVOKED
        published = null
        entries = emptyMap()
        // Native storage must retain the durable attempt journal independently of this Reader.
        pending = null
        checkpoints.clear()
        continuations.clear()
        checkpoint = null
        continuation = null
    }

    fun snapshot(): Snapshot = owner.fence {
        when {
            owner.storage == null || route == null -> Snapshot(Phase.UNAVAILABLE, null)
            !active() -> Snapshot(Phase.REVOKED, null)
            else -> Snapshot(phase, published?.toList())
        }
    }

    fun view(): List<Sample>? = snapshot().let { if (it.fresh) it.lastComplete else null }

    private fun finish(status: Status): Status {
        phase = when (status) {
            Status.UNAVAILABLE -> Phase.UNAVAILABLE
            Status.DENIED -> Phase.REVOKED
            Status.RETRY -> Phase.RETRY
            Status.CONFLICT -> Phase.CONFLICT
            Status.INVALID -> Phase.INVALID
            Status.COMMIT_UNKNOWN -> Phase.COMMIT_UNKNOWN
            Status.REVIEW_REQUIRED -> Phase.REVIEW_REQUIRED
            Status.REBUILD -> {
                expired = true
                published = null
                Phase.REBUILD
            }
            Status.COMPLETE, Status.STAGED, Status.UNCHANGED -> when {
                continuation != null -> Phase.PARTIAL
                else -> {
                    published = entries.values.mapNotNull { it.sample }
                    if (published!!.isEmpty()) Phase.EMPTY else Phase.DATA
                }
            }
        }
        return status
    }

    fun sdk(port: Sdk) = read(Transport.SDK) { port.changes(checkpoint) }
    fun api(port: OfficialApi) = read(Transport.API) { port.read(checkpoint, continuation) }
    fun ble(port: Ble) = read(Transport.BLE) { Page(listOf(port.measurement()), null) }
    fun file(port: LocalFile) = read(Transport.FILE) { Page(port.selectedRows(), null) }

    internal fun bound(port: BoundPort) = read(permit.source.transport,port) { ticket -> port.retrieve(ticket!!) }

    private fun read(transport: Transport, port: BoundPort? = null, fetch: (ReadTicket?) -> Result): Status {
        var ticket: ReadTicket? = null
        val stop = owner.fence {
            when {
                owner.storage == null || route == null -> Status.UNAVAILABLE
                !active() -> Status.DENIED
                busy -> Status.CONFLICT
                pending != null -> Status.COMMIT_UNKNOWN
                expired -> Status.REBUILD
                permit.source.transport != transport -> finish(Status.UNAVAILABLE)
                port == null && (!legacyFixture || boundPort != null) -> finish(Status.UNAVAILABLE)
                port != null && (legacyUsed || (boundPort != null && boundPort !== port) ||
                    !port.claim(this,owner,permit)) -> finish(Status.INVALID)
                port != null && !port.live() -> { retire(); Status.DENIED }
                complete -> finish(Status.COMPLETE)
                pages >= 64 -> finish(Status.REBUILD)
                else -> {
                    if (port == null) legacyUsed = true
                    else {
                        boundPort = port
                        ticket = port.ticket(this,checkpoint,continuation)
                        if (ticket == null) { retire(); return@fence Status.DENIED }
                    }
                    busy = true
                    phase = Phase.READING
                    null
                }
            }
        }
        if (stop != null) return stop
        try {
            // A blocking provider must not prevent revocation.
            val result = try {
                if (owner.fence { active() }) fetch(ticket) else Fault.DENIED
            } catch (_: SecurityException) {
                Fault.DENIED
            } catch (_: java.io.IOException) {
                Fault.RETRY
            } catch (_: IllegalArgumentException) {
                Fault.INVALID_SOURCE
            } catch (_: InterruptedException) {
                Thread.currentThread().interrupt()
                Fault.RETRY
            } catch (_: Exception) {
                // A source failure before storage cannot prove an event or advance its cursor.
                // Do not catch JVM Error or reinterpret uncertain storage outcomes.
                Fault.RETRY
            }
            return owner.fence {
                if (!active()) return@fence Status.DENIED
                finish(when (result) {
                    Fault.DENIED -> { retire(); Status.DENIED }
                    Fault.UNAVAILABLE -> Status.UNAVAILABLE
                    Fault.RETRY -> Status.RETRY
                    Fault.EXPIRED -> Status.REBUILD
                    Fault.INVALID_SOURCE -> Status.INVALID
                    is Page -> stage(result,ticket)
                })
            }
        } finally {
            owner.fence {
                if (phase == Phase.READING) phase = Phase.INVALID
                busy = false
            }
        }
    }

    private fun stage(page: Page, ticket: ReadTicket?): Status {
        if (page.rows.size > 100) return Status.INVALID
        val next = page.continuation
        val advance = page.checkpoint
        if (next != null) {
            if (permit.source.transport != Transport.API || advance != null ||
                next.isBlank() || next.length > 2048 || next in continuations) return Status.INVALID
        } else {
            if (permit.rights.changes != (advance != null)) return Status.INVALID
            if (advance != null && advance == checkpoint && permit.rights.idleCheckpoint) {
                if (page.rows.isNotEmpty() || continuation != null) return Status.CONFLICT
                return if (active()) Status.UNCHANGED else Status.DENIED
            }
            if (advance != null && (advance.isBlank() || advance.length > 2048 || advance in checkpoints))
                return Status.INVALID
        }
        val proposed = entries.toMutableMap()
        // A JSON snapshot has a single issuer. Its numeric IDs and UUIDs are unique
        // across the whole snapshot, including pages staged but not yet published.
        val jsonList = ticket?.context?.version == "xingzhe-list-v1" &&
            permit.rights.metric == Metric.EXERCISE && permit.source.transport == Transport.API
        val uuids = mutableSetOf<String>()
        var issuer: String? = null
        if (jsonList) for (entry in entries.values) {
            issuer = entry.row.origin
            uuids.add((entry.row.body as? ExerciseSession)?.cloud?.uuid ?: return Status.INVALID)
        }
        var changed = false
        for (input in page.rows) {
            val row = input.freeze() ?: return Status.INVALID
            if (!validId(row.origin) || !validId(row.id)) return Status.INVALID
            if (permit.source.transport == Transport.FILE && !digest.matches(row.origin)) return Status.INVALID
            if (row.client != null && !validId(row.client)) return Status.INVALID
            if (row.version != null && (row.client == null || row.version !in 1..9007199254740991L))
                return Status.INVALID
            val key = Key(row.origin, row.id)
            val previous = proposed[key]?.row
            if (jsonList) {
                val uuid = (row.body as? ExerciseSession)?.cloud?.uuid ?: return Status.INVALID
                if (previous != null || !uuids.add(uuid) || (issuer != null && issuer != row.origin))
                    return Status.INVALID
                issuer = row.origin
            }
            // Scope rejection precedes wire review, then representability precedes zone conversion.
            val point = row.body as? TimedPoint
            if (point != null && (point.at < permit.from || point.at >= permit.until)) return Status.INVALID
            if (row.needsTimeReview() || permit.needsBodyFatReview(row) || permit.needsScalarReview(row))
                return Status.REVIEW_REQUIRED
            val exercise = row.body as? ExerciseSession
            if (permit.source.transport == Transport.FILE && permit.rights.metric == Metric.EXERCISE &&
                exercise?.window?.end == permit.until && exercise.samples.any { it.at == permit.until })
                return Status.REVIEW_REQUIRED
            val sample = if (row.body != Delete) (permit.normalize(row) ?: return Status.INVALID).copy(adapterVersion = boundPort?.version) else {
                if (!permit.rights.deletes || previous == null || row.version == null) return Status.INVALID
                null
            }
            if (sample?.value is ExerciseSummary && sample.value.session.sport == Sport.UNKNOWN) return Status.REVIEW_REQUIRED
            if (previous == row) continue
            if (previous != null) {
                if (!permit.rights.changes || previous.client != row.client ||
                    previous.version == null || row.version == null) return Status.CONFLICT
                if (row.version < previous.version) continue
                if (row.version == previous.version || previous.body == Delete) return Status.CONFLICT
            }
            proposed[key] = Entry(row, sample)
            if (proposed.size > 6400) return Status.REBUILD
            changed = true
        }
        // Within this already single source/metric/grant, a local closed day is
        // one effective aggregate. Never infer the winner from IDs or counts.
        // Validate after processing the whole page, so an explicit tombstone
        // plus reissued identity in the same atomic page can remain legal.
        if (permit.rights.metric == Metric.DAILY_STEPS) {
            val days = mutableSetOf<Pair<java.time.LocalDate,String>>()
            for (entry in proposed.values) {
                val fact = (entry.sample?.value as? DayTotal)?.fact ?: continue
                if (!days.add(fact.window.date to fact.window.zone)) return Status.CONFLICT
            }
        }
        if (permit.rights.metric == Metric.EXERCISE && proposed.values.sumOf {
            val session = it.row.body as ExerciseSession
            session.samples.size + session.laps.size + session.segments.size + session.pauses.orEmpty().size
        } > 16384) return Status.REBUILD
        if (!active()) return Status.DENIED
        if (next == null && (changed || continuation != null || advance != null || published == null)) {
            val batch = Commit(permit, checkpoint, advance,
                java.util.Collections.unmodifiableList(proposed.values.map { it.row }),
                adapterVersion = boundPort?.version, readRequestId = ticket?.id)
            val attempt = PendingCommit(batch, proposed, advance, changed)
            pending = attempt
            val outcome = storageOutcome { owner.storage!!.commit(batch) }
            if (!active()) return Status.DENIED
            when (outcome) {
                CommitOutcome.UNKNOWN -> return Status.COMMIT_UNKNOWN
                CommitOutcome.NOT_COMMITTED -> {
                    pending = null
                    return Status.RETRY
                }
                CommitOutcome.COMMITTED -> pending = null
            }
        }
        return applyPage(proposed, next, advance, changed)
    }

    private fun storageOutcome(operation: () -> CommitOutcome): CommitOutcome =
        try {
            operation()
        } catch (_: SecurityException) {
            // Denial never proves no write. Retire this grant, leave the durable
            // operation journal for the independently authorized recovery path.
            retire()
            CommitOutcome.UNKNOWN
        } catch (_: Exception) {
            CommitOutcome.UNKNOWN
        }

    /** No fetch or submit while unresolved. Only the exact durable attempt may be reconciled. */
    fun reconcile(): Status = owner.fence {
        if (owner.storage == null || route == null) return@fence Status.UNAVAILABLE
        if (!active()) return@fence Status.DENIED
        if (busy) return@fence Status.CONFLICT
        val attempt = pending ?: return@fence Status.INVALID
        busy = true
        try {
            val outcome = storageOutcome { owner.storage.reconcile(attempt.batch) }
            if (!active()) return@fence Status.DENIED
            when (outcome) {
                CommitOutcome.UNKNOWN -> finish(Status.COMMIT_UNKNOWN)
                CommitOutcome.NOT_COMMITTED -> {
                    pending = null
                    finish(Status.RETRY)
                }
                CommitOutcome.COMMITTED -> {
                    pending = null
                    finish(applyPage(attempt.proposed, null, attempt.advance, attempt.changed))
                }
            }
        } finally {
            busy = false
        }
    }

    private fun applyPage(proposed: Map<Key, Entry>, next: String?, advance: String?, changed: Boolean): Status {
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
    val owner = readers.firstOrNull()?.owner ?: return null
    if (readers.any { it.owner !== owner }) return null
    return owner.fence { project(readers, preferred) }
}

private fun project(readers: List<Reader>, preferred: Source?): List<Sample>? {
    val first = readers.first().permit
    if (readers.any { it.permit.account != first.account ||
            it.permit.scope.lease != first.scope.lease || it.permit.rights.metric != first.rights.metric ||
            it.permit.from != first.from || it.permit.until != first.until }) return null
    val selected = readers.singleOrNull { it.permit.source == preferred } ?: return null
    // Never consume unselected data. Unread/unavailable/stale peers do not veto a
    // fresh explicit choice, but revoked/mismatched sessions still fail closed.
    if (readers.any { it !== selected && it.snapshot().phase == Phase.REVOKED }) return null
    return selected.view()
}
