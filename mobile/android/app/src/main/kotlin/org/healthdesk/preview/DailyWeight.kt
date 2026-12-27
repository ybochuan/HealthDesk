package org.healthdesk.preview

import java.math.BigDecimal
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZoneOffset
import java.util.UUID
import org.healthdesk.contract.Failure

internal class LocalFailure(val failure: Failure) : RuntimeException()
internal fun refuse(code: String): Nothing = throw LocalFailure(Failure.local(code))
internal fun newId() = UUID.randomUUID().toString()

internal enum class WeightUnit { kg, g }
internal enum class WeightAction { ADD, CORRECT, VOID, RESTORE }
internal enum class WeightSource { SELF_MANUAL, CAREGIVER_MANUAL }

internal data class WeightFields(
    val value: String, val unit: WeightUnit, val day: String, val time: String,
    val zone: String, val offsetMinutes: Int?, val reason: String = ""
) {
    fun reading(): WeightReading {
        if (!exactAmount(value, unit)) refuse("input.invalid")
        val (date,clock,offset)=measurementTime(day,time,zone,offsetMinutes)
        return WeightReading(value,unit,date,clock,zone,offset)
    }

    companion object {
        fun exactAmount(value: String, unit: WeightUnit) =
            (if (unit == WeightUnit.kg) measurementDecimal else gramInput).matches(value)

        private val gramInput = Regex("[0-9]{1,9}(\\.[0-9])?")
    }
}

internal val measurementDecimal = Regex("[0-9]{1,6}(\\.[0-9]{1,4})?")
private val dateInput = Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
private val timeInput = Regex("[0-9]{2}:[0-9]{2}")

internal fun measurementTime(day:String,time:String,zone:String,offsetMinutes:Int?):Triple<LocalDate,LocalTime,ZoneOffset> {
        if (!dateInput.matches(day) || !timeInput.matches(time))
            refuse("input.invalid")
        try {
            val date = LocalDate.parse(day)
            val clock = LocalTime.parse(time)
            val local = date.atTime(clock)
            val offsets = ZoneId.of(zone).rules.getValidOffsets(local).filter { it.totalSeconds % 60 == 0 }
            val offset = if (offsetMinutes == null) offsets.singleOrNull() else
                offsets.firstOrNull { it.totalSeconds / 60 == offsetMinutes }
            if (date.year !in 1..9999 || offset == null) refuse("input.invalid")
            return Triple(date, clock, offset)
        } catch (_: java.time.DateTimeException) {
            refuse("input.invalid")
        }
    }

internal data class WeightReading(
    val original: String, val unit: WeightUnit, val day: LocalDate, val time: LocalTime,
    val zone: String, val offset: ZoneOffset
) {
    val precision get() = original.substringAfter('.', "").length
    val kilograms: BigDecimal get() = BigDecimal(original).let { if (unit == WeightUnit.g) it.movePointLeft(3) else it }
    val instantMinute get() = day.atTime(time).toEpochSecond(offset) / 60
    fun fields(reason: String = "") = WeightFields(original, unit, day.toString(), time.toString(),
        zone, offset.totalSeconds / 60, reason)
}

internal data class WeightDraft(
    val id: String, val version: Long, val operation: String, val record: String,
    val parent: String?, val fields: WeightFields, val updatedAt: Long = 0
)

internal data class WeightVersion(
    val record: String, val revision: String, val parent: String?, val action: WeightAction,
    val reading: WeightReading, val source: WeightSource, val reason: String, val savedAt: Long
)

internal data class WeightChange(
    val operation: String, val record: String, val parent: String?, val action: WeightAction,
    val draft: WeightDraft? = null, val reason: String = ""
)
