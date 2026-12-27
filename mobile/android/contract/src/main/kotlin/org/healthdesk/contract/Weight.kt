package org.healthdesk.contract

import java.security.MessageDigest
import java.time.Instant
import java.time.format.DateTimeFormatterBuilder

private val token = Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val decimal = Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val utcMillis = DateTimeFormatterBuilder().appendInstant(3).toFormatter()

enum class ReceiptState { UNKNOWN, PENDING, COMMITTED, REJECTED }

data class ReceiptKey(val binding: String, val generation: Long, val batch: String, val digest: String) {
    init {
        require(binding.matches(Regex("[0-9a-f]{32}")) && generation in 1..4294967295L)
        require(batch.matches(token) && digest.matches(Regex("[0-9a-f]{64}")))
    }

    /** A late reply cannot cross a local space, session or authorization generation. */
    fun resolve(current: ReceiptState, active: ReceiptKey?, response: ReceiptKey,
                sameSession: Boolean, http: Int, status: String): ReceiptState {
        if (current == ReceiptState.COMMITTED || current == ReceiptState.REJECTED) return current
        if (!sameSession || active != this || response != this) return ReceiptState.UNKNOWN
        return when {
            http == 202 && status == "pending" -> ReceiptState.PENDING
            http == 200 && status == "committed" -> ReceiptState.COMMITTED
            http == 200 && status == "rejected" -> ReceiptState.REJECTED
            else -> ReceiptState.UNKNOWN
        }
    }
}

/** Narrow synthetic R0 vector only. No production namespace, member selection or transport. */
enum class FixtureChannel(val wire: String) { R0("fixture"), R3("device_bridge") }

class ScaleFixture(
    private val instance: String,
    private val batchId: String,
    private val externalId: String,
    private val revision: Long,
    private val value: String,
    private val unit: String,
    private val at: Instant,
    private val channel: FixtureChannel = FixtureChannel.R3
) {
    init {
        require(listOf(instance, batchId, externalId).all { it.matches(token) })
        require(revision in 1..9007199254740991L)
        require(value.matches(decimal) && unit in setOf("kg", "g"))
        require(at.nano % 1_000_000 == 0 && at >= Instant.parse("2026-01-01T00:00:00Z") &&
            at < Instant.parse("2027-01-01T00:00:00Z"))
    }

    // Only allow-listed ASCII tokens and decimals enter this fixed, key-sorted fixture.
    fun canonical(): String =
        """{"batch_id":"$batchId","events":[{"identity":{"external_id":"$externalId"},"op":"upsert","origin":{"app":"test.logger","device":null},"payload":{"at":{"offset_min":480,"utc":"${utcMillis.format(at)}","zone":"Asia/Shanghai"},"kind":"weight","unit":"$unit","value":"$value"},"revision":$revision}],"schema_version":1,"source":{"channel":"${channel.wire}","instance":"$instance","namespace":"fixture.scale"}}"""

    fun digest(): String = MessageDigest.getInstance("SHA-256")
        .digest(canonical().toByteArray(Charsets.UTF_8))
        .joinToString("") { "%02x".format(it) }
}
