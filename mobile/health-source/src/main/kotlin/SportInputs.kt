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
        this == FTMS_INDOOR_BIKE && field == CADENCE && unit == "half-rpm" ||
        this == FTMS_ROWER && field == STROKE_RATE && unit == "half-strokes/min" ||
        this == RSC && field == SPEED && unit == "1/256-m/s")

    fun decode(field: Field, value: Int?, unit: String): Reading? {
        if (!supports(field,unit)) return null
        val statistic = if (field == DISTANCE) Statistic.CUMULATIVE else Statistic.INSTANT
        return Reading(field,value?.toString(),unit,statistic).takeIf { it.valid() }
    }

    fun accepts(s: ExerciseSession) = fields.isNotEmpty() && (sport == null || s.sport == sport) &&
        (s.distance == null || DISTANCE in fields) && s.samples.isNotEmpty() &&
        s.samples.all { supports(it.reading.field,it.reading.unit) }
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

// Synthetic verifier evidence only. No parser, paths, URIs or actual CRC implementation.
internal class DecodedFixtureData private constructor(override val ticket: ReadTicket,
    override val page: VerifiedPage) : SportProof {
    companion object {
        fun verify(ticket: ReadTicket, selected: String?, bytes: ByteArray, decoded: DecodedFixture): DecodedFixtureData? {
            val p = ticket.context.permit
            if (ticket.context.operation != ReadOperation.FILE || p.source.provider != SportFormat.FIT.name ||
                selected == null || bytes.size !in 1..4_194_304 || decoded.consumed != bytes.size ||
                decoded.rows.size !in 1..100 || !decoded.crcValid || selected != decoded.digest ||
                fileDigest(bytes) != selected) return null
            val rows = decoded.rows.map {
                if (it.origin != selected || it.body !is ExerciseSession) return null
                VerifiedRow(p,selected,it)
            }
            return DecodedFixtureData(ticket,VerifiedPage(rows.frozen()))
        }
    }
}

internal data class DecodedFixture(val digest: String, val consumed: Int, val crcValid: Boolean,
    val rows: List<Change>) {
    override fun toString() = "DecodedFixture"
}

internal fun fileFixture(ticket: ReadTicket, selected: String?, bytes: ByteArray, decoded: DecodedFixture): VerifiedReply {
    val verified = DecodedFixtureData.verify(ticket,selected,bytes,decoded)
    return VerifiedReply(ticket,ticket.context,verified?.page ?: VerifiedFailure(Fault.INVALID_SOURCE),verified)
}
