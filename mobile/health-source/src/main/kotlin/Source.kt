package org.healthdesk.source

import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import org.healthdesk.contract.Capture
import org.healthdesk.contract.Mode
import org.healthdesk.contract.ReadScope

enum class Transport { SDK, BLE, FILE, API }
enum class Metric { WEIGHT, PULSE }
data class Source(val provider: String, val region: String, val instance: String, val transport: Transport) {
    init { require(listOf(provider, region, instance).all(::validId)) }
    override fun toString() = "Source($transport)"
}
data class Capability(val metric: Metric, val changes: Boolean = false, val deletes: Boolean = false) {
    init { require(!deletes || changes) }
}

class Registry(entries: List<Pair<Source, Capability>>) {
    private val routes = entries.associate { (s, c) -> (s to c.metric) to c }
    init {
        require(routes.size == entries.size)
        entries.forEach { (source, cap) ->
            require(!cap.changes || source.transport in setOf(Transport.SDK, Transport.API))
        }
    }
    fun lookup(source: Source, metric: Metric) = routes[source to metric]
    fun lookup(source: Source) = routes.filterKeys { it.first == source }.values.singleOrNull()
    fun matrix() = routes.map { (key, c) ->
        val s = key.first
        "${s.provider} ${s.region} ${s.transport} ${c.metric} changes=${c.changes} deletes=${c.deletes}"
    }
}

/** Frozen native owner decision. The owner must return null on any loss of access. */
data class Permit(
    val source: Source, val scope: ReadScope, val account: String, val generation: Long,
    val rights: Capability, val from: Instant, val until: Instant
) {
    init {
        require(scope.capture == Capture.SYSTEM && scope.lease.mode == Mode.SELF)
        require(scope.sourceInstance == source.instance && generation > 0 && validId(account) && from < until)
    }
    override fun toString() = "Permit"
}

data class Point(val value: String, val unit: String, val at: Instant, val zone: String, val offset: String) {
    override fun toString() = "Point"
}

/** A null point is an explicit deletion notice. Missing samples are never mapped to it. */
data class Change(val origin: String, val id: String, val client: String?, val version: Long?, val point: Point?) {
    override fun toString() = "Change"
}
data class Sample(val original: Change, val kgOrBpm: BigDecimal) {
    override fun toString() = "Sample"
}

sealed interface Result
class Page(val rows: List<Change>, val checkpoint: String? = null, val continuation: String? = null) : Result
enum class Fault : Result { RETRY, EXPIRED, UNAVAILABLE, DENIED }
enum class Status { COMPLETE, STAGED, UNCHANGED, INVALID, CONFLICT, RETRY, REBUILD, DENIED, UNAVAILABLE }

fun interface Sdk { fun changes(token: String?): Result }
fun interface OfficialApi { fun read(checkpoint: String?, continuation: String?): Result }
fun interface Ble { fun measurement(): Change }
fun interface LocalFile { fun selectedRows(): List<Change> }
object Huawei : OfficialApi { override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE }
object Oppo : OfficialApi { override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE }

private val idPattern = Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
internal fun validId(id: String) = id.matches(idPattern)
private val decimal = Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val zones = ZoneId.getAvailableZoneIds()

internal fun Permit.normalize(row: Change): Sample? {
    val p = row.point ?: return null
    if (p.at < from || p.at >= until || p.zone !in zones || p.offset.length > 9) return null
    val offset = runCatching { ZoneOffset.of(p.offset) }.getOrNull() ?: return null
    if (p.at.atZone(ZoneId.of(p.zone)).offset != offset || !decimal.matches(p.value)) return null
    val value = p.value.toBigDecimal()
    val normalized = when (rights.metric) {
        Metric.WEIGHT -> when (p.unit) {
            "kg" -> value
            "g" -> value.movePointLeft(3)
            else -> return null
        }
        Metric.PULSE -> if (p.unit == "bpm" && value.scale() == 0) value else return null
    }
    return Sample(row, normalized)
}
