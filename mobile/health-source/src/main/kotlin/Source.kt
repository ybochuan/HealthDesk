package org.healthdesk.source

import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import org.healthdesk.contract.*

enum class Transport { SDK, BLE, FILE, API }
enum class Metric { WEIGHT, PULSE, SLEEP, DAILY_STEPS, BODY_FAT_PERCENT, EXERCISE }
data class Source(val provider: String, val region: String, val instance: String, val transport: Transport) {
    init { require(listOf(provider, region, instance).all(::validId)) }
    override fun toString() = "Source($transport)"
}
data class Capability(val metric: Metric, val changes: Boolean = false, val deletes: Boolean = false,
    val idleCheckpoint: Boolean = false) {
    init { require(changes || (!deletes && !idleCheckpoint)) }
}

class Registry private constructor(entries: List<Pair<Source, Capability>>, internal val legacyFixture: Boolean) {
    constructor(entries: List<Pair<Source, Capability>>) : this(entries,false)
    companion object {
        val reserved = ReservedDevice.entries
        // Existing standalone fixture tests only. No open-ended vendor or body-fat bypass.
        internal fun legacyFixture(entries: List<Pair<Source, Capability>>): Registry {
            require(entries.all { (source,cap) -> source.provider in setOf("fixture","hc","scale","export") &&
                cap.metric !in setOf(Metric.BODY_FAT_PERCENT, Metric.EXERCISE) })
            return Registry(entries,true)
        }
    }

    private val routes = entries.associate { (s, c) -> (s to c.metric) to c }
    init {
        require(routes.size == entries.size)
        entries.forEach { (source, cap) ->
            require(cap.metric != Metric.EXERCISE || !cap.changes)
            require(!cap.changes || source.transport in setOf(Transport.SDK, Transport.API))
        }
    }
    fun lookup(source: Source, metric: Metric) = routes[source to metric]
    fun lookup(source: Source) = routes.filterKeys { it.first == source }.values.singleOrNull()
    fun matrix() = fixtureRows() + reserved.map { it.matrixRow() } + PlannedProvider.entries.map { it.matrixRow() } +
        SportDevice.entries.map { it.matrixRow() } + SportFormat.entries.map { "$it SELECTED_BYTES_ONLY/UNAVAILABLE" } + ExerciseRoute.row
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
sealed interface TimedPoint : Body {
    val value: String
    val unit: String
    val at: Instant
    val zone: String
    val offset: String
}
data class Point(override val value: String, override val unit: String, override val at: Instant,
    override val zone: String, override val offset: String, val measurementGroup: String? = null) : TimedPoint {
    override fun toString() = "Point"
}

/** Local-only body composition observation; never a R0 v1 record. */
data class BodyFatPoint(override val value: String, override val unit: String, override val at: Instant,
    override val zone: String, override val offset: String, val measurementGroup: String?) : TimedPoint {
    override fun toString() = "BodyFatPoint"
}

/** No record produces no event. Explicit missing counts remain facts. */
data class Change(val origin: String, val id: String, val client: String?, val version: Long?, val body: Body) {
    override fun toString() = "Change"
}
sealed interface Measurement
class Scalar(val amount: BigDecimal, val unit: String) : Measurement
class BodyFatPercent(val amount: BigDecimal, val measurementGroup: String?) : Measurement {
    val unit get() = "%"
}
class SleepSummary(val assessment: SleepAssessment.Valid) : Measurement
class DayTotal(val fact: DailyStepAssessment.Fact) : Measurement
data class Sample(val binding: Permit, val original: Change, val value: Measurement, val adapterVersion: String? = null) {
    override fun toString() = "Sample"
}

sealed interface Result
class Page(val rows: List<Change>, val checkpoint: String? = null, val continuation: String? = null) : Result
enum class Fault : Result { RETRY, EXPIRED, UNAVAILABLE, DENIED, INVALID_SOURCE }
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

internal fun <T> List<T>.frozen() = java.util.Collections.unmodifiableList(toList())

internal fun Change.freeze(): Change? = when (val b = body) {
    is SleepInterval -> if ((b.stages?.size ?: 0) > 256) null else copy(body = b.copy(stages = b.stages?.frozen()))
    is DaySteps -> if (b.raw.sources.size > 32) null else copy(body = DaySteps(b.raw.copy(sources = b.raw.sources.frozen())))
    is ExerciseSession -> b.snapshot()?.let { copy(body = it) }
    is TimedPoint, Delete -> this
}

internal fun Permit.normalize(row: Change): Sample? {
    val value = when (val b = row.body) {
        Delete -> return null
        is ExerciseSession -> exercise(b) ?: return null
        is Point -> scalar(b) ?: return null
        is BodyFatPoint -> bodyFat(b) ?: return null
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
    val p = body as? TimedPoint ?: return false
    if (p.offset.length > 9) return false
    val offset = runCatching { ZoneOffset.of(p.offset) }.getOrNull() ?: return false
    if (p.at < r0First || p.at > r0Last) return true
    return p.at.nano % 1_000_000 != 0 || offset.totalSeconds % 60 != 0 ||
        offset.totalSeconds !in -14 * 3600..14 * 3600 || p.at.atOffset(offset).year !in 1..9999
}

private fun Permit.decimalPoint(p: TimedPoint): BigDecimal? {
    if (p.at < from || p.at >= until || p.zone !in zones || p.offset.length > 9) return null
    val offset = runCatching { ZoneOffset.of(p.offset) }.getOrNull() ?: return null
    if (p.at.atZone(ZoneId.of(p.zone)).offset != offset || !decimal.matches(p.value)) return null
    return p.value.toBigDecimal()
}

private fun Permit.bodyFatAmount(p: BodyFatPoint): BigDecimal? {
    if (rights.metric != Metric.BODY_FAT_PERCENT || p.unit != "%" ||
        (p.measurementGroup != null && !validId(p.measurementGroup))) return null
    return decimalPoint(p)
}

/** A well-formed but structurally out-of-range reading needs review, not a corrected value. */
internal fun Permit.needsBodyFatReview(row: Change): Boolean {
    val p = row.body as? BodyFatPoint ?: return false
    return bodyFatAmount(p)?.let { it < BigDecimal.ZERO || it > BigDecimal("100") } ?: false
}

private fun Permit.bodyFat(p: BodyFatPoint): BodyFatPercent? {
    val amount = bodyFatAmount(p) ?: return null
    if (amount < BigDecimal.ZERO || amount > BigDecimal("100")) return null
    return BodyFatPercent(amount,p.measurementGroup)
}

// Candidate structural review bounds, not diagnostic thresholds. Units are validated
// separately; missing/invalid source readings must never be fabricated as zero.
private fun Permit.scalarAmount(p: Point): BigDecimal? {
    if (p.measurementGroup != null && !validId(p.measurementGroup)) return null
    val value = decimalPoint(p) ?: return null
    return when (rights.metric) {
        Metric.WEIGHT -> when (p.unit) {
            "kg" -> value
            "g" -> value.movePointLeft(3)
            else -> null
        }
        Metric.PULSE -> value.takeIf { p.unit == "bpm" && it.scale() == 0 }
        else -> null
    }
}
private fun Permit.scalarInBounds(value: BigDecimal) = value.signum() > 0 && when (rights.metric) {
    Metric.WEIGHT -> value <= BigDecimal("1000")
    Metric.PULSE -> value <= Field.HEART_RATE.max.toBigDecimal()
    else -> false
}
internal fun Permit.needsScalarReview(row: Change): Boolean {
    val p = row.body as? Point ?: return false
    return scalarAmount(p)?.let { !scalarInBounds(it) } ?: false
}
private fun Permit.scalar(p: Point): Scalar? {
    val value = scalarAmount(p)?.takeIf { scalarInBounds(it) } ?: return null
    return Scalar(value, if (rights.metric == Metric.WEIGHT) "kg" else "bpm")
}
