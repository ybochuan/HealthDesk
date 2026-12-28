package org.healthdesk.preview

import java.time.LocalDate

internal data class WeightDay(val day: LocalDate, val readings: List<WeightVersion>)

/** Recorded local day; latest measured instant wins. Every valid reading stays inspectable. */
internal fun weightDays(range: ClosedRange<LocalDate>, versions: List<WeightVersion>): List<WeightDay> {
    val byDay = versions.asSequence().filter { it.action != WeightAction.VOID }.groupBy { it.reading.day }
    return generateSequence(range.start) { day -> day.plusDays(1).takeIf { it <= range.endInclusive } }
        .map { day ->
            WeightDay(day, byDay[day].orEmpty().sortedWith(compareByDescending<WeightVersion> { it.reading.instantMinute }
                .thenBy { it.savedAt }.thenBy { it.record }))
        }.toList()
}
