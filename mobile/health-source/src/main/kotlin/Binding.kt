package org.healthdesk.source

import java.time.Instant
import java.util.UUID

/** Operations are separate from connectivity and from the metric capability. */
internal enum class ReadOperation { BASELINE, CHANGES, DEVICE, FILE, DELETE_NOTICE }

/** The native owner must derive this from the original authorized handle, not server-supplied labels. */
internal data class ReadContext(val permit: Permit, val version: String, val operation: ReadOperation,
    val checkpoint: String?, val continuation: String?, val selectedDigest: String? = null) {
    override fun toString() = "ReadContext"
}

/** A single in-process request identity; cannot be copied or reused for another fetch. */
internal class ReadTicket(val context: ReadContext) {
    val id: UUID = UUID.randomUUID()
    override fun toString() = "ReadTicket"
}
internal data class VerifiedRow(val observed: Permit, val issuer: String, val change: Change) {
    override fun toString() = "VerifiedRow"
}
internal sealed interface VerifiedResult
internal class VerifiedPage(val rows: List<VerifiedRow>, val checkpoint: String? = null,
    val continuation: String? = null) : VerifiedResult
internal class VerifiedFailure(val fault: Fault) : VerifiedResult
internal sealed interface ReadProof {
    val ticket: ReadTicket
    val page: VerifiedPage
}
internal sealed interface SelectedBytesProof : ReadProof {
    val digest: String
}
internal class VerifiedReply(val ticket: ReadTicket, val observed: ReadContext, val result: VerifiedResult,
    val proof: ReadProof? = null)
private val selectedSha = Regex("[0-9a-f]{64}")

/**
 * One owner-created adapter session, one Reader. The callback is a trusted *synthetic verifier*;
 * no factory for real SDK/API/USB/BLE/file IO exists. A future native verifier must prove the
 * context from the original authenticated request/peer/SDK handle, never echo raw response fields.
 */
internal class BoundPort private constructor(
    private val owner: Owner, private val permit: Permit, internal val version: String,
    issuers: Set<String>, operations: Set<ReadOperation>,
    private val issuedAt: Instant, private val expiresAt: Instant, private val clock: () -> Instant,
    private val fetchVerified: (ReadTicket) -> VerifiedReply
) {
    private val issuers = issuers.toSet()
    private val operations = operations.toSet()
    private var consumer: Reader? = null
    private var lastObserved: Instant? = null
    private var retired = false
    private var issued: ReadTicket? = null

    init {
        require(owner.storage != null && validId(version) && this.issuers.isNotEmpty() &&
            this.issuers.size <= 32 && this.issuers.all(::validId) && issuedAt < expiresAt &&
            permit.until <= issuedAt)
    }
    // Called only inside the corresponding owner fence.
    internal fun claim(candidate: Reader, expectedOwner: Owner, expected: Permit): Boolean {
        if (owner !== expectedOwner || permit != expected || (consumer != null && consumer !== candidate)) return false
        if (permit.source.transport == Transport.FILE && issuers.singleOrNull()?.matches(selectedSha) != true) return false
        consumer = candidate
        return true
    }

    internal fun live(): Boolean {
        if (retired) return false
        val now = try { clock() } catch (_: Exception) { retired = true; return false }
        if (now < issuedAt || now >= expiresAt || lastObserved?.let { now < it } == true) {
            retired = true
            return false
        }
        lastObserved = now
        return true
    }

    internal fun ticket(candidate: Reader, checkpoint: String?, continuation: String?): ReadTicket? {
        if (consumer !== candidate || issued != null || !live()) return null
        val op = when (permit.source.transport) {
            Transport.BLE -> ReadOperation.DEVICE
            Transport.FILE -> ReadOperation.FILE
            Transport.SDK, Transport.API -> if (checkpoint == null) ReadOperation.BASELINE else ReadOperation.CHANGES
        }
        if (op !in operations || (op == ReadOperation.CHANGES && (!permit.rights.changes ||
            (permit.rights.deletes && ReadOperation.DELETE_NOTICE !in operations)))) return null
        val digest = if (op == ReadOperation.FILE) issuers.singleOrNull() else null
        return ReadTicket(ReadContext(permit,version,op,checkpoint,continuation,digest)).also { issued = it }
    }

    internal fun cancel(candidate: Reader) {
        if (consumer === candidate) { retired = true; issued = null }
    }

    internal fun retrieve(ticket: ReadTicket): Result {
        // Exact one-time issuance; even the trusted callback cannot be called with an invented or spent ticket.
        val stop = owner.fence {
            if (issued !== ticket) Fault.INVALID_SOURCE
            else if (!live()) { issued = null; Fault.DENIED }
            else { issued = null; null }
        }
        if (stop != null) return stop
        val reply = fetchVerified(ticket)
        if (reply.ticket !== ticket || reply.observed != ticket.context) return Fault.INVALID_SOURCE
        return when (val outcome = reply.result) {
            is VerifiedFailure -> outcome.fault
            is VerifiedPage -> {
                if (permit.source.transport == Transport.FILE) {
                    val proof = reply.proof as? SelectedBytesProof ?: return Fault.INVALID_SOURCE
                    if (proof.ticket !== ticket || proof.page !== outcome ||
                        proof.digest != ticket.context.selectedDigest || issuers != setOf(proof.digest)) return Fault.INVALID_SOURCE
                    if (permit.rights.metric == Metric.EXERCISE) {
                        if (permit.source.provider != "FIT-fixture" && proof !is ParsedFile) return Fault.INVALID_SOURCE
                    } else if (proof !is ParsedRecordFile) return Fault.INVALID_SOURCE
                } else if (permit.rights.metric == Metric.EXERCISE && permit.source.transport == Transport.API) {
                    val proof = reply.proof ?: return Fault.INVALID_SOURCE
                    if (version in setOf("xingzhe-list-v1","xingzhe-detail-v1") && !proof.isJsonProof()) return Fault.INVALID_SOURCE
                    if (proof.ticket !== ticket || proof.page !== outcome) return Fault.INVALID_SOURCE
                }
                if (outcome.rows.size > 100) return Fault.INVALID_SOURCE
                val rows = ArrayList<Change>(outcome.rows.size)
                for (item in outcome.rows) {
                    if (item.observed != permit || item.issuer != item.change.origin || item.issuer !in issuers ||
                        (item.change.body == Delete && (!permit.rights.deletes || ReadOperation.DELETE_NOTICE !in operations)))
                        return Fault.INVALID_SOURCE
                    rows.add(item.change.freeze() ?: return Fault.INVALID_SOURCE)
                }
                Page(rows,outcome.checkpoint,outcome.continuation)
            }
        }
    }

    companion object {
        internal fun synthetic(owner: Owner, permit: Permit, version: String, issuers: Set<String>,
            operations: Set<ReadOperation>, issuedAt: Instant, expiresAt: Instant, clock: () -> Instant,
            fetchVerified: (ReadTicket) -> VerifiedReply) =
            BoundPort(owner,permit,version,issuers,operations,issuedAt,expiresAt,clock,fetchVerified)
    }
}
