@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.healthdesk.preview

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import java.math.BigDecimal
import java.math.MathContext
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.YearMonth
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.time.temporal.TemporalAdjusters
import org.healthdesk.preview.design.HdChart
import org.healthdesk.preview.design.HdEmpty
import org.healthdesk.preview.design.HdPoint

internal data class WeightWindow(val range: ClosedRange<LocalDate>, val includeVoids: Boolean = false)

@Composable
internal fun WeightOverview(state: DailyState, readings: List<WeightVersion>?, end: LocalDate,
                           compact: Boolean = false) {
    Text(stringResource(R.string.weight_title), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleLarge)
    if (!compact) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf(7, 30, 90).forEach { count ->
                FilterOption(stringResource(R.string.weight_days, count), state.trendDays == count) { state.selectRange(count) }
            }
        }
    }
    if (readings == null) {
        if (state.failure == null) Text(stringResource(R.string.local_loading))
        return
    }
    val days = remember(readings, end, state.trendDays) {
        weightDays(end.minusDays(state.trendDays - 1L)..end, readings)
    }
    val total = days.sumOf { it.readings.size }
    Text(pluralStringResource(R.plurals.weight_samples, total, total))
    val latest = days.lastOrNull { it.readings.isNotEmpty() }?.readings?.first()
    if (latest == null) {
        HdEmpty(stringResource(R.string.no_measure))
        return
    }
    TextButton({ state.showHistory(latest.record) }, Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(R.string.weight_latest, originalLabel(latest), latest.reading.day.toString()))
    }
    if (compact) return
    Text(stringResource(R.string.weight_range, days.first().day.toString(), days.last().day.toString()))
    Text(stringResource(R.string.weight_graph_key))
    val points = remember(days) {
        val kg = days.map { it.readings.firstOrNull()?.reading?.kilograms }
        val min = kg.filterNotNull().min()
        val span = kg.filterNotNull().max().subtract(min)
        days.mapIndexed { index, day ->
            kg[index]?.let {
                val position = if (span.signum() == 0) 0.5f
                    else it.subtract(min).divide(span, MathContext.DECIMAL32).toFloat()
                HdPoint(day.day.toString(), it.toPlainString(), position)
            }
        }
    }
    HdChart(points, "kg", stringResource(R.string.no_measure), listPoints = false) { index ->
        state.trendDay = days[index].day
    }
    val picked = days.firstOrNull { it.day == state.trendDay } ?: days.lastOrNull { it.readings.isNotEmpty() } ?: days.last()
    val previous = days.indexOf(picked) - 1
    PeriodActions(R.string.previous, R.string.next, previous >= 0, picked != days.last(), {
        state.trendDay = days[previous].day
    }, {
        state.trendDay = picked.day.plusDays(1)
    })
    Text(picked.day.toString(), style = MaterialTheme.typography.titleMedium)
    if (picked.readings.isEmpty()) HdEmpty(stringResource(R.string.no_day))
    picked.readings.forEach {
        TextButton({ state.showHistory(it.record) }, Modifier.heightIn(min = 48.dp)) {
            Text(it.reading.time.toString() + " · " + originalLabel(it))
        }
    }
}

@Composable
internal fun RecordMonth(state: DailyState, month: YearMonth, rows: List<WeightVersion>?) {
    Text(monthLabel(month), Modifier.semantics { heading() }, style = MaterialTheme.typography.titleMedium)
    PeriodActions(R.string.local_prior_month, R.string.local_next_month, month.year > 1, month.year < 9999,
        { state.recordMonth = month.minusMonths(1) }, { state.recordMonth = month.plusMonths(1) })
    WeightTimeline(rows, state)
}

internal fun calendarWindow(selected: LocalDate, month: Boolean): ClosedRange<LocalDate> =
    if (month) selected.withDayOfMonth(1)..YearMonth.from(selected).atEndOfMonth()
    else selected.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY)).let { it..it.plusDays(6) }

@Composable
internal fun WeightCalendar(state: DailyState, selected: LocalDate, pick: (LocalDate) -> Unit,
                            rows: List<WeightVersion>?) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        FilterOption(stringResource(R.string.local_week), !state.calendarMonth) { state.calendarMonth = false }
        FilterOption(stringResource(R.string.local_month), state.calendarMonth) { state.calendarMonth = true }
    }
    val dates = calendarWindow(selected, state.calendarMonth)
    val projected = remember(dates, rows) { weightDays(dates, rows.orEmpty()) }
    Text(monthLabel(YearMonth.from(selected)), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleMedium)
    val period = if (state.calendarMonth) 1L else 7L
    PeriodActions(R.string.local_prior_period, R.string.local_next_period, true, true, {
        pick(if (state.calendarMonth) selected.minusMonths(period) else selected.minusDays(period))
    }, {
        pick(if (state.calendarMonth) selected.plusMonths(period) else selected.plusDays(period))
    })
    TextButton({ pick(LocalDate.now()) }, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.today)) }
    if (rows == null) {
        if (state.failure == null) Text(stringResource(R.string.local_loading))
        return
    }
    MeasurementGrid(projected.map { it.day to it.readings.size },selected,pick)
    Text(selected.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG)), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleMedium)
    val items = projected.firstOrNull { it.day == selected }?.readings.orEmpty()
    if (items.isEmpty()) HdEmpty(stringResource(R.string.no_day))
    items.forEach { item ->
        TextButton({ state.showHistory(item.record) }, Modifier.heightIn(min = 48.dp)) {
            Text(item.reading.time.toString() + " · " + originalLabel(item))
        }
    }
    WeightQuick(state, selected)
}

@Composable
internal fun MeasurementGrid(projected:List<Pair<LocalDate,Int>>,selected:LocalDate,pick:(LocalDate)->Unit) {
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        if (maxWidth >= 336.dp) {
            val width = maxWidth / 7
            val padding = projected.first().first.dayOfWeek.value - 1
            val cells = List<Pair<LocalDate,Int>?>(padding) { null } + projected
            Column {
                cells.chunked(7).forEach { week ->
                    Row {
                        week.forEach { cell ->
                            if (cell == null) androidx.compose.foundation.layout.Spacer(Modifier.widthIn(min = width))
                            else CalendarCell(cell, cell.first == selected, Modifier.widthIn(min = width, max = width), true, pick)
                        }
                    }
                }
            }
        } else {
            // Full date labels and 48dp hit areas when seven columns cannot fit the actual pane.
            FlowRow(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                projected.forEach { CalendarCell(it, it.first == selected, Modifier, false, pick) }
            }
        }
    }
}

@Composable
private fun CalendarCell(cell: Pair<LocalDate,Int>, active: Boolean, modifier: Modifier, grid: Boolean, pick: (LocalDate) -> Unit) {
    val spokenDate = cell.first.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.FULL))
    val count = cell.second
    val countLabel = pluralStringResource(R.plurals.weight_samples, count, count)
    TextButton(onClick = { pick(cell.first) },
        modifier = modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp).semantics {
            contentDescription = "$spokenDate · $countLabel"
            selected = active
            role = Role.Button
        },
        contentPadding = androidx.compose.foundation.layout.PaddingValues(2.dp)) {
        Column {
            Text(if (grid) cell.first.dayOfMonth.toString() else
                cell.first.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM)),
                color = if (active) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface)
            if (count > 0) Text(count.toString(), style = MaterialTheme.typography.labelSmall)
        }
    }
}

@Composable
internal fun PeriodActions(previous: Int, next: Int, canGoBack: Boolean, canGoForward: Boolean,
                           goBack: () -> Unit, goForward: () -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        TextButton(goBack, Modifier.heightIn(min = 48.dp), enabled = canGoBack) { Text(stringResource(previous)) }
        TextButton(goForward, Modifier.heightIn(min = 48.dp), enabled = canGoForward) { Text(stringResource(next)) }
    }
}

@Composable
private fun monthLabel(month: YearMonth): String {
    val locale = androidx.compose.ui.platform.LocalConfiguration.current.locales[0]
    return month.format(DateTimeFormatter.ofPattern(if (locale.language == "zh") "yyyy年M月" else "LLLL yyyy", locale))
}
