package org.healthdesk.source

import java.time.Duration
import java.time.Instant
import java.time.ZoneId
import java.math.BigDecimal
import java.math.RoundingMode

internal enum class Sport { CYCLING, WALK, HIKE, RUN, INDOOR_BIKE, TREADMILL, ELLIPTICAL, ROWER, UNKNOWN }
internal enum class Statistic { INSTANT, AVERAGE, CUMULATIVE }
internal enum class Calculation { SOURCE, LOCAL }

// Conservative fixture limits, not clinical thresholds or wire profile widths.
internal enum class Field(val unit: String, val max: Int) {
    HEART_RATE("bpm", 300), SPEED("m/s", 150), CADENCE("rpm", 500), POWER("W", 10000),
    ALTITUDE("m", 12000), DISTANCE("m", 10000000), STEP_RATE("steps/min", 500), STROKE_RATE("strokes/min", 300)
}

private val number = Regex("-?(0|[1-9][0-9]{0,7})([.][0-9]{1,9})?")
internal data class Reading(val field: Field, val raw: String?, val unit: String,
    val statistic: Statistic = Statistic.INSTANT, val calculation: Calculation = Calculation.SOURCE) {
    private val divisor get() = when {
        unit == field.unit -> 1
        unit == "cm" && field == Field.DISTANCE -> 100
        unit == "0.01-km/h" && field == Field.SPEED -> 360
        unit == "half-rpm" && field == Field.CADENCE -> 2
        unit == "half-strokes/min" && field == Field.STROKE_RATE -> 2
        unit == "1/256-m/s" && field == Field.SPEED -> 256
        else -> null
    }
    // Source raw/unit are immutable. This ratio is exact even for recurring decimal m/s.
    val exactAmount: Pair<BigDecimal, Int>? get() = divisor?.let { scale ->
        val n = raw?.takeIf { number.matches(it) }?.toBigDecimal() ?: return@let null
        n to scale
    }
    // Decimal compatibility/display projection: exact where possible; otherwise 9 dp half-even.
    // Never use the rounded display projection as measurement authority or for range validation.
    val amount get() = exactAmount?.let { (n, scale) ->
        val d = scale.toBigDecimal()
        try { n.divide(d) } catch (_: ArithmeticException) { n.divide(d, 9, RoundingMode.HALF_EVEN) }
    }
    val amountRounded get() = exactAmount?.let { (n, scale) ->
        amount!!.multiply(scale.toBigDecimal()).compareTo(n) != 0
    } ?: false
    fun valid(): Boolean {
        if (divisor == null || (divisor != 1 && raw?.contains('.') == true) || (field == Field.DISTANCE) != (statistic == Statistic.CUMULATIVE)) return false
        if (raw == null) return true
        val (n, scale) = exactAmount ?: return false
        val min = if (field == Field.ALTITUDE) -12000 else 0
        return n >= min.toBigDecimal().multiply(scale.toBigDecimal()) &&
            n <= field.max.toBigDecimal().multiply(scale.toBigDecimal()) &&
            (field != Field.HEART_RATE || statistic != Statistic.INSTANT || n.scale() == 0)
    }
    override fun toString() = "Reading"
}

internal data class Observation(val at: Instant, val reading: Reading) {
    override fun toString() = "Observation"
}
internal data class Interval(val start: Instant, val end: Instant) {
    val duration get() = Duration.between(start,end)
    operator fun contains(t: Instant) = t >= start && t < end
    override fun toString() = "Interval"
}

// Original issuer/id/client/version stay on Change. Unknown pause coverage cannot imply full active time.
internal data class ExerciseSession(val sport: Sport, val window: Interval, val zone: String,
    val startOffset: String, val endOffset: String, val distance: Reading? = null,
    val pauses: List<Interval>? = null, val laps: List<Interval> = emptyList(),
    val segments: List<Interval> = emptyList(), val samples: List<Observation> = emptyList(),
    val unverified: UnverifiedFields? = null, val timer: Duration? = null,
    val lapTimers: List<Duration> = emptyList(), val lapMetres: List<String> = emptyList(),
    val cloud: CloudEvidence? = null) : Body {
    fun snapshot(): ExerciseSession? {
        if (lapMetres.size > 256 || lapTimers.size > 256 || (pauses?.size ?: 0) > 256 || laps.size > 256 || segments.size > 256 || samples.size > 4096) return null
        return copy(lapMetres=lapMetres.frozen(), lapTimers=lapTimers.frozen(), pauses=pauses?.frozen(), laps=laps.frozen(), segments=segments.frozen(), samples=samples.frozen())
    }
    override fun toString() = "ExerciseSession"
}

internal class ExerciseSummary(val session: ExerciseSession, val active: Duration?) : Measurement {
    val elapsed get() = session.window.duration
}

private val sportZones = ZoneId.getAvailableZoneIds()
internal fun Permit.exercise(s: ExerciseSession): ExerciseSummary? {
    val (start,end) = s.window
    val fixed = source.transport == Transport.FILE && s.zone == s.startOffset && s.zone == s.endOffset &&
        s.zone.matches(Regex("[+-][0-9]{2}:[0-9]{2}")) &&
        runCatching { kotlin.math.abs(java.time.ZoneOffset.of(s.zone).totalSeconds) <= 50400 }.getOrDefault(false)
    if (rights.metric != Metric.EXERCISE || start < from || end > until || start >= end ||
        s.window.duration > Duration.ofDays(7) || (!fixed && s.zone !in sportZones)) return null
    if (source.transport == Transport.BLE && SportDevice.entries.none { it.name == source.provider && it.accepts(s) }) return null
    if (s.unverified != null && (source.transport != Transport.API || !s.unverified.valid())) return null
    val rules = ZoneId.of(s.zone).rules
    fun matches(at: Instant, offset: String) = at.epochSecond in -62135596800L..253402300799L &&
        rules.getOffset(at).id == offset
    if (!matches(start,s.startOffset) || !matches(end,s.endOffset)) return null
    if (s.timer != null && (s.timer.isNegative || s.timer > s.window.duration || s.pauses != null)) return null
    if (s.distance != null && (s.distance.field != Field.DISTANCE || !s.distance.valid())) return null
    if (s.lapMetres.isNotEmpty() && (s.lapMetres.size != s.laps.size ||
        s.lapMetres.any { !number.matches(it) || it.startsWith("-") } ||
        s.lapMetres.sumOf { it.toBigDecimal() }.compareTo(s.distance?.amount ?: return null) != 0)) return null
    if (s.lapTimers.isNotEmpty() && (s.lapTimers.size != s.laps.size ||
        s.lapTimers.indices.any { s.lapTimers[it].isNegative || s.lapTimers[it] > s.laps[it].duration } ||
        s.lapTimers.fold(Duration.ZERO,Duration::plus) != s.timer)) return null
    for (parts in listOf(s.pauses.orEmpty(),s.laps,s.segments)) {
        var cursor = start
        for (part in parts) {
            if (part.start < cursor || part.start >= part.end || part.end > end) return null
            cursor = part.end
        }
    }
    val last = mutableMapOf<Triple<Field, Statistic, Calculation>,Instant>()
    val cumulative = mutableMapOf<Calculation,java.math.BigDecimal>()
    val pauses = s.pauses.orEmpty()
    var index = 0
    var previous = start
    for ((at,r) in s.samples) {
        while (index < pauses.size && at >= pauses[index].end) index++
        val key = Triple(r.field,r.statistic,r.calculation)
        // A file may carry a closing observation. It never extends the duration or the grant.
        val endpoint = source.transport == Transport.FILE && at == end && at < until
        if (at < previous || (!endpoint && at !in s.window) || !r.valid() || last.put(key,at) == at ||
            (index < pauses.size && at in pauses[index])) return null
        previous = at
        if (r.statistic == Statistic.CUMULATIVE) {
            val value = r.amount ?: continue
            if (cumulative.put(r.calculation,value)?.let { it > value } == true) return null
            if (s.distance?.calculation == r.calculation && s.distance.amount?.let { it < value } == true) return null
        }
    }
    return ExerciseSummary(s,s.pauses?.fold(s.window.duration) { active, pause -> active.minus(pause.duration) })
}
