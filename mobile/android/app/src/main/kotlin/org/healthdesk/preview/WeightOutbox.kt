package org.healthdesk.preview

import java.time.Instant
import java.time.format.DateTimeFormatterBuilder
import java.util.concurrent.Callable
import org.healthdesk.contract.ManualBatch
import org.healthdesk.contract.ManualWeight
import org.healthdesk.contract.ReceiptKey
import org.healthdesk.contract.ReceiptState
import org.healthdesk.contract.R3Reply

/** A fixed manual-weight authorization supplied by the authenticated owner, never a credential. */
internal data class WeightGrant(
    val space: String, val slot: Slot, val slotId: String, val binding: String, val generation: Long,
    val from: Instant, val until: Instant, val once: Boolean, val instance: String = space,
    val scopeDigest: String = "", val anchor: WeightAnchor? = null
) {
    init {
        val token = Regex("[0-9a-f]{32}")
        require(space.isNotBlank() && (instance == space || instance == sourceInstance(space)) &&
            token.matches(slotId) && token.matches(binding))
        require(scopeDigest.isEmpty() || (scopeDigest.matches(Regex("[0-9a-f]{64}")) && instance == sourceInstance(space)))
        require(generation in 1..4294967295L && from < until)
        anchor?.requireMatch(this)
    }
}

internal fun sourceInstance(space: String): String = space.replace("-", "").also {
    require(it.matches(Regex("[0-9a-f]{32}")))
}

internal data class PreviousTransfer(val grant: WeightGrant, val key: ReceiptKey, val state: DeliveryState, val paused: Boolean, val cooling: Boolean=false)

internal enum class DeliveryState { FROZEN, IN_FLIGHT, PENDING, UNKNOWN, COMMITTED, REJECTED, CANCELLED }

internal class OutboxTask(
    val key: ReceiptKey, val token: String, private val owner: WeightOutbox,
    private var take: (() -> ByteArray)?
) {
    fun belongsTo(box: WeightOutbox) = owner === box
    val bytes: ByteArray get() = synchronized(this) {
        val once = checkNotNull(take)
        take = null
        once()
    }
}

/** Member worker only. The lease predicate includes foreground, member epoch and grant validity.
 * No network operation runs inside the database transaction or renews the lease. */
internal class WeightOutbox(
    private val db: MemberDatabase, private val weights: WeightRepository,
    private val grant: WeightGrant, private val clock: () -> Pair<Int,Long>, private val live: () -> Boolean
) {
    private val dao = db.outbox()

    private fun <T> atomic(work: () -> T): T {
        fun fence() { if (!db.isOpen || !live()) refuse("session.locked") }
        fence()
        return db.runInTransaction(Callable {
            fence()
            work().also { fence() }
        }).also { fence() }
    }

    private fun OutboxTables.Batch.identity(): ReceiptKey {
        check(spaceId == grant.space && slot == grant.slot.name && slotId == grant.slotId &&
            binding == grant.binding && generation == grant.generation && once == grant.once && scopeDigest == grant.scopeDigest &&
            scopeStart == grant.from.toString() && scopeEnd == grant.until.toString() &&
            anchor == grant.anchor?.encode().orEmpty())
        return ReceiptKey(binding, generation, batchId, digest)
    }

    private fun row(key: ReceiptKey) = checkNotNull(dao.get(key.batch)).also { check(it.identity() == key) }

    fun keys() = atomic {
        dao.ids(grant.space, grant.binding, grant.generation).map { checkNotNull(dao.get(it)).identity() }
    }

    fun state(key: ReceiptKey) = atomic { DeliveryState.valueOf(row(key).state) }
    fun paused(key: ReceiptKey) = atomic { row(key).paused }
    fun cooling(): Boolean = atomic {
        val (boot,now)=clock()
        check(boot>=0 && now>=0)
        dao.cooling(grant.binding,boot,now)
    }

    private fun OutboxTables.Batch.move(next: DeliveryState, token: String = "", stop: Boolean = paused) {
        val clear = next in setOf(DeliveryState.CANCELLED, DeliveryState.COMMITTED, DeliveryState.REJECTED)
        check(dao.transition(batchId, state, task, next.name, token, stop, clear) == 1)
    }

    fun freeze(record: String, revision: String): ReceiptKey = atomic {
        check(!dao.blocked(record, revision) && dao.unresolved() < 100)
        val history = weights.history(record).asReversed()
        val head = history.last()
        check(head.revision == revision && head.action != WeightAction.VOID &&
            db.weight().record(grant.space, record)?.currentRevision == revision)
        // R0 sequence counts every local revision, including void/restore. Only an active head is sent.
        history.forEachIndexed { index, version ->
            check(version.parent == history.getOrNull(index - 1)?.revision)
            check((index == 0) == (version.action == WeightAction.ADD))
        }
        val reading = head.reading
        val at = Instant.ofEpochSecond(reading.instantMinute * 60)
        check(at >= grant.from && at < grant.until)
        val event = ManualWeight(record, history.size.toLong(),
            DateTimeFormatterBuilder().appendInstant(3).toFormatter().format(at),
            reading.offset.totalSeconds / 60, reading.zone, reading.original, reading.unit.name)
        val wire = ManualBatch.create(newId(), grant.instance, listOf(event))
        val frozen = OutboxTables.Batch().apply {
            spaceId = grant.space
            slot = grant.slot.name
            slotId = grant.slotId
            binding = grant.binding
            generation = grant.generation
            scopeStart = grant.from.toString()
            scopeEnd = grant.until.toString()
            once = grant.once
            scopeDigest = grant.scopeDigest
            anchor = grant.anchor?.encode().orEmpty()
            recordId = record
            revisionId = revision
            sequence = history.size.toLong()
            batchId = wire.batchId
            digest = wire.digest
            body = wire.bytes()
            state = DeliveryState.FROZEN.name
        }
        check(dao.bytes() + checkNotNull(frozen.body).size <= 32L * 1024 * 1024)
        dao.insert(frozen)
        frozen.identity()
    }

    fun cancel(key: ReceiptKey) = atomic {
        val batch = row(key)
        check(batch.state == DeliveryState.FROZEN.name)
        batch.move(DeliveryState.CANCELLED)
    }

    // Persist elapsed time and boot identity, never wall time. A new boot waits at least
    // the first full minute (any elapsed time before the restart only makes this stricter).
    private fun available() {
        val (boot, now) = clock()
        check(boot >= 0 && now >= 0 && !dao.cooling(grant.binding, boot, now))
    }

    fun claim(key: ReceiptKey): OutboxTask = atomic {
        available()
        val batch = row(key)
        check(!batch.paused && batch.state == DeliveryState.FROZEN.name && !dao.busy(grant.binding))
        check(db.weight().record(grant.space, batch.recordId)?.currentRevision == batch.revisionId)
        val token = newId()
        batch.move(DeliveryState.IN_FLIGHT, token)
        OutboxTask(key, token, this) {
            atomic {
                val active = row(key)
                check(!active.paused && active.state == DeliveryState.IN_FLIGHT.name && active.task == token)
                val bytes = checkNotNull(active.body)
                val wire = ManualBatch.parse(bytes)
                check(wire.batchId == key.batch && wire.digest == key.digest && wire.instance == grant.instance)
                bytes
            }
        }
    }

    fun recoverOriginal(key: ReceiptKey) = atomic {
        val batch = row(key)
        if (batch.state == DeliveryState.IN_FLIGHT.name || batch.task.isNotEmpty())
            batch.move(DeliveryState.UNKNOWN)
    }

    fun query(key: ReceiptKey): OutboxTask = atomic {
        available()
        val batch = row(key)
        val state = DeliveryState.valueOf(batch.state)
        check(!batch.paused && batch.task.isEmpty() && state in setOf(DeliveryState.UNKNOWN, DeliveryState.PENDING))
        val token = newId()
        batch.move(state, token)
        OutboxTask(key, token, this, null)
    }

    fun finish(task: OutboxTask, reply: R3Reply?) = when (reply) {
        is R3Reply.Receipt -> finish(task, reply.key, if (reply.state == ReceiptState.PENDING) 202 else 200,
            reply.state.name.lowercase())
        is R3Reply.Failure -> finish(task, null, reply.http, "")
        else -> finish(task, null, 0, "")
    }

    fun finish(task: OutboxTask, response: ReceiptKey?, http: Int, status: String): DeliveryState = atomic {
        val batch = row(task.key)
        val prior = DeliveryState.valueOf(batch.state)
        if (prior == DeliveryState.COMMITTED || prior == DeliveryState.REJECTED) return@atomic prior
        check(task.belongsTo(this) && task.token.isNotEmpty() && task.token == batch.task && !batch.paused)
        val outcome = if (response == null) ReceiptState.UNKNOWN else
            task.key.resolve(ReceiptState.UNKNOWN, batch.identity(), response, true, http, status)
        val next = DeliveryState.valueOf(outcome.name)
        if (next == DeliveryState.COMMITTED)
            dao.acknowledge(grant.space, batch.recordId, batch.revisionId)
        if (http == 429) {
            // R3/v1.5 accepts exactly 60 seconds (R3Codec rejects other wire values).
            val (boot, now) = clock()
            check(boot >= 0 && now >= 0 && dao.cooldown(batch.batchId, boot, Math.addExact(now, 60000L)) == 1)
        }
        batch.move(next, stop = http == 401 || http == 403 || (http == 409 && grant.anchor!=null))
        next
    }
}
