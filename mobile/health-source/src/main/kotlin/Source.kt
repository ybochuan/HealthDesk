package org.healthdesk.source

import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import org.healthdesk.contract.*

enum class Transport { SDK, BLE, FILE, API }
enum class Metric { WEIGHT, PULSE, SLEEP, DAILY_STEPS }
data class Source(val provider: String, val region: String, val instance: String, val transport: Transport) {
    init { require(listOf(provider, region, instance).all(::validId)) }
    override fun toString() = "Source($transport)"
}
data class Capability(val metric: Metric, val changes: Boolean = false, val deletes: Boolean = false,
    val idleCheckpoint: Boolean = false) {
    init { require(changes || (!deletes && !idleCheckpoint)) }
}

class Registry(entries: List<Pair<Source, Capability>>) {
    companion object {
        val reserved = ReservedDevice.entries
    }

    private val routes = entries.associate { (s, c) -> (s to c.metric) to c }
    init {
        require(routes.size == entries.size)
        entries.forEach { (source, cap) ->
            require(!cap.changes || source.transport in setOf(Transport.SDK, Transport.API))
        }
    }
    fun lookup(source: Source, metric: Metric) = routes[source to metric]
    fun lookup(source: Source) = routes.filterKeys { it.first == source }.values.singleOrNull()
    fun matrix() = fixtureRows() + reserved.map { it.matrixRow() } + PlannedProvider.entries.map { it.matrixRow() }
    internal fun fixtureRows() = routes.map { (key, c) ->
        val s = key.first
        "SYNTHETIC ${s.provider} ${s.region} ${s.transport} ${c.metric} changes=${c.changes} deletes=${c.deletes} idle=${c.idleCheckpoint}"
    }
}

/** Frozen native owner decision. The owner must return null on any loss of access. */
data class Permit(
    val source: Source, val scope: ReadScope, val account: String, val generation: Long,
    val rights: Capability, val from: Instant, val until: Instant, val observedAt: Instant? = null
) {
    init {
        require(scope.capture == Capture.SYSTEM && scope.lease.mode == Mode.SELF)
        require(scope.sourceInstance == source.instance && generation > 0 && validId(account) && from < until)
    }
    override fun toString() = "Permit"
}

sealed interface Body
data object Delete : Body
data class SleepInterval(val start: SleepMoment, val end: SleepMoment, val stages: List<SleepStage>?) : Body {
    override fun toString() = "SleepInterval"
}
data class DaySteps(val raw: StepSample) : Body {
    override fun toString() = "DaySteps"
}
data class Point(val value: String, val unit: String, val at: Instant, val zone: String, val offset: String) : Body {
    override fun toString() = "Point"
}

/** No record produces no event. Explicit missing counts remain facts. */
data class Change(val origin: String, val id: String, val client: String?, val version: Long?, val body: Body) {
    override fun toString() = "Change"
}
sealed interface Measurement
class Scalar(val amount: BigDecimal, val unit: String) : Measurement
class SleepSummary(val assessment: SleepAssessment.Valid) : Measurement
class DayTotal(val fact: DailyStepAssessment.Fact) : Measurement
data class Sample(val binding: Permit, val original: Change, val value: Measurement) {
    override fun toString() = "Sample"
}

sealed interface Result
class Page(val rows: List<Change>, val checkpoint: String? = null, val continuation: String? = null) : Result
enum class Fault : Result { RETRY, EXPIRED, UNAVAILABLE, DENIED }
enum class Status { COMPLETE, STAGED, UNCHANGED, INVALID, CONFLICT, RETRY, REBUILD, DENIED, UNAVAILABLE,
    COMMIT_UNKNOWN, REVIEW_REQUIRED }

fun interface Sdk { fun changes(token: String?): Result }
fun interface OfficialApi { fun read(checkpoint: String?, continuation: String?): Result }
fun interface Ble { fun measurement(): Change }
fun interface LocalFile { fun selectedRows(): List<Change> }
object Huawei : OfficialApi { override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE }
object Oppo : OfficialApi { override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE }
// Independently authorized HONOR routes. Neither opens an SDK, cloud API or device.
object HonorHealthSdk : Sdk { override fun changes(token: String?) = Fault.UNAVAILABLE }
object HonorHealthCloud : OfficialApi { override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE }

private val idPattern = Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
internal fun validId(id: String) = id.matches(idPattern)
private val decimal = Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val zones = ZoneId.getAvailableZoneIds()

private fun <T> List<T>.frozen() = java.util.Collections.unmodifiableList(toList())

internal fun Change.freeze(): Change? = when (val b = body) {
    is SleepInterval -> if ((b.stages?.size ?: 0) > 256) null else copy(body = b.copy(stages = b.stages?.frozen()))
    is DaySteps -> if (b.raw.sources.size > 32) null else copy(body = DaySteps(b.raw.copy(sources = b.raw.sources.frozen())))
    is Point, Delete -> this
}

internal fun Permit.normalize(row: Change): Sample? {
    val value = when (val b = row.body) {
        Delete -> return null
        is Point -> scalar(b) ?: return null
        is SleepInterval -> {
            if (rights.metric != Metric.SLEEP || b.start.zoneId == null || b.end.zoneId == null ||
                b.start.instant < from || b.end.instant > until) return null
            SleepSummary(SleepRules.evaluate(b.start, b.end, b.stages) as? SleepAssessment.Valid ?: return null)
        }
        is DaySteps -> {
            if (rights.metric != Metric.DAILY_STEPS || b.raw.start.instant < from || b.raw.end.instant > until)
                return null
            val result = DailyStepRules.evaluate(b.raw, observedAt ?: return null)
            DayTotal(result as? DailyStepAssessment.Fact ?: return null)
        }
    }
    return Sample(this, row, value)
}

private val r0First = Instant.parse("0001-01-01T00:00:00Z")
private val r0Last = Instant.parse("9999-12-31T23:59:59.999Z")

/** R0 wire times are exact milliseconds, minute offsets, and four-digit UTC/local years. */
internal fun Change.needsTimeReview(): Boolean {
    val p = body as? Point ?: return false
    if (p.offset.length > 9) return false
    val offset = runCatching { ZoneOffset.of(p.offset) }.getOrNull() ?: return false
    if (p.at < r0First || p.at > r0Last) return true
    return p.at.nano % 1_000_000 != 0 || offset.totalSeconds % 60 != 0 ||
        offset.totalSeconds !in -14 * 3600..14 * 3600 || p.at.atOffset(offset).year !in 1..9999
}

private fun Permit.scalar(p: Point): Scalar? {
    if (p.at < from || p.at >= until || p.zone !in zones || p.offset.length > 9) return null
    val offset = runCatching { ZoneOffset.of(p.offset) }.getOrNull() ?: return null
    if (p.at.atZone(ZoneId.of(p.zone)).offset != offset || !decimal.matches(p.value)) return null
    val value = p.value.toBigDecimal()
    return when (rights.metric) {
        Metric.WEIGHT -> Scalar(when (p.unit) {
            "kg" -> value
            "g" -> value.movePointLeft(3)
            else -> return null
        }, "kg")
        Metric.PULSE -> if (p.unit == "bpm" && value.scale() == 0) Scalar(value, "bpm") else null
        else -> null
    }
}
