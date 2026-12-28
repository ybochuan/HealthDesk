package org.healthdesk.source

import java.security.MessageDigest
import org.healthdesk.source.Field.*

/** Post-decode fixture subset. Units are explicit at the boundary, no inferred sensor fields. */
internal enum class SportDevice(val sport: Sport?, vararg supported: Field) : DevicePort {
    FTMS_TREADMILL(Sport.TREADMILL, SPEED, DISTANCE),
    FTMS_INDOOR_BIKE(Sport.INDOOR_BIKE, SPEED, CADENCE, POWER, DISTANCE),
    FTMS_ELLIPTICAL(Sport.ELLIPTICAL, STEP_RATE, DISTANCE, POWER),
    FTMS_ROWER(Sport.ROWER, STROKE_RATE, DISTANCE, POWER),
    HRS(null, HEART_RATE), CSC(null, SPEED, CADENCE), RSC(null, SPEED, STEP_RATE, DISTANCE),
    CYCLING_POWER(null, POWER), ANT_PLUS(null);

    val fields = supported.toList().frozen()
    override fun read() = Fault.UNAVAILABLE
    fun matrixRow() = "$name " + (if (fields.isEmpty()) "RESERVED" else
        fields.joinToString { "${it.name}(${it.unit})" }) + "/UNAVAILABLE"

    private fun supports(field: Field, unit: String) = field in fields && (unit == field.unit ||
        this == FTMS_INDOOR_BIKE && field == SPEED && unit == "0.01-km/h" ||
        this == FTMS_INDOOR_BIKE && field == CADENCE && unit == "half-rpm" ||
        this == FTMS_ROWER && field == STROKE_RATE && unit == "half-strokes/min" ||
        this == RSC && field == SPEED && unit == "1/256-m/s")

    // For the direct HRS subset a literal zero is not a valid pulse. Match the
    // frozen M7 HRS decoder; preserve explicit absence and legitimate zero power.
    // This is not a clinical range or a change to imported historical readings.
    private fun acceptsReading(r: Reading) = supports(r.field,r.unit) &&
        (this != HRS || r.raw == null || r.amount?.signum() == 1)

    fun decode(field: Field, value: Int?, unit: String): Reading? {
        if (!supports(field,unit)) return null
        val statistic = if (field == DISTANCE) Statistic.CUMULATIVE else Statistic.INSTANT
        return Reading(field,value?.toString(),unit,statistic).takeIf { it.valid() && acceptsReading(it) }
    }

    fun accepts(s: ExerciseSession) = fields.isNotEmpty() && (sport == null || s.sport == sport) &&
        (s.distance == null || DISTANCE in fields) && s.samples.isNotEmpty() &&
        s.samples.all { acceptsReading(it.reading) }
}

/** One already identified crank peer, monotonic owner connection generation.
 * A wrap cannot be distinguished from reset here. Drop the interval, never estimate it.
 */
internal class RevolutionCounter {
    private var current = 0L
    private var closed = true
    private var previous: Int? = null

    fun disconnect() {
        closed = true
        previous = null
    }

    fun observe(generation: Long, count: Int): Int? {
        if (generation < current || generation == current && closed) return null
        if (generation > current) {
            current = generation
            closed = false
            previous = null
        }
        val before = previous
        previous = count.takeIf { it in 0..65535 }
        if (previous == null || before == null || count <= before) return null
        return count - before
    }
}

internal enum class SportFormat : DevicePort {
    FIT, TCX, GPX;
    override fun read() = Fault.UNAVAILABLE
}

internal fun fileDigest(bytes: ByteArray) = MessageDigest.getInstance("SHA-256").digest(bytes)
    .joinToString("") { "%02x".format(it) }
