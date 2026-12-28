@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
package org.healthdesk.preview

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.time.LocalDate
import org.healthdesk.preview.design.*

@Composable private fun MotionRows(s:MotionState,id:CardId,from:LocalDate,to:LocalDate,
                                  content:@Composable (List<MotionVersion>,List<MotionDay>)->Unit) {
    key(s,id,from,to,s.revision) {
        var rows by remember { mutableStateOf<Result<List<MotionVersion>>?>(null) }
        LaunchedEffect(Unit) { s.rows(id,from,to) { rows=it } }
        val result=rows
        when {
            result==null -> Text(stringResource(R.string.local_loading))
            result.isFailure -> ErrorText(s.error(checkNotNull(result.exceptionOrNull())))
            else -> {
                val all=result.getOrThrow()
                val days=remember(all) { motionDays(all,to,(to.toEpochDay()-from.toEpochDay()+1).toInt()) }
                content(all,days)
            }
        }
    }
}

/** Read only the chosen calendar/trend day. Never copy weight into a body revision. */
@Composable private fun DailyWeightSummary(s:MotionState,date:LocalDate) {
    key(s,date) {
        var result by remember { mutableStateOf<Result<WeightVersion?>?>(null) }
        LaunchedEffect(Unit) { s.dailyWeight(date) { result=it } }
        val value=result
        when {
            value==null -> Text(stringResource(R.string.local_loading))
            value.isFailure -> ErrorText(s.error(checkNotNull(value.exceptionOrNull())))
            else -> {
                val last=value.getOrNull()
                Text(stringResource(R.string.mv_weight,last?.let { originalLabel(it)+" · "+it.reading.time } ?: "—"))
            }
        }
    }
}

@Composable private fun MotionList(s:MotionState,rows:List<MotionVersion>) {
    if(rows.isEmpty()) HdEmpty(stringResource(R.string.mv_empty))
    rows.forEach { row -> HdCard {
        MotionReading(row)
        TextButton({ s.inspect(row) },enabled=!s.busy) { Text(stringResource(R.string.m6_history)) }
    } }
}

@Composable private fun Total(days:List<MotionDay>,week:Boolean=false) {
    val totals=days.filter { it.rows.isNotEmpty() }.map { it.total() }
    if(totals.isEmpty()) { Text(stringResource(R.string.no_record));return }
    Text(stringResource(if(week) R.string.mv_week else R.string.mv_summary,totals.sumOf { it.starts },totals.sumOf { it.minutes }))
    val distance=totals.mapNotNull { it.metres }
    val steps=totals.mapNotNull { it.steps }
    Text(stringResource(R.string.mv_distance,if(distance.isEmpty()) "—" else distance.sum().toString(),
        if(steps.isEmpty()) "—" else steps.sum().toString()))
}

@Composable private fun MotionTrend(s:MotionState,id:CardId,days:List<MotionDay>,compact:Boolean=false) {
    val activity=id==CardId.activity
    var field by remember(days) {
        val recent=days.asReversed().firstNotNullOfOrNull { day ->
            SizeField.entries.firstOrNull { day.latest(it)!=null }
        }
        mutableStateOf(recent ?: SizeField.height)
    }
    if(!activity) {
        Text(stringResource(R.string.mv_daily))
        FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
            SizeField.entries.forEach { choice ->
                FilterOption(stringResource(choice.label()),field==choice) { field=choice }
            }
        }
    } else {
        val week=days.takeLast(days.last().date.dayOfWeek.value)
        Total(week,true)
    }
    val values=remember(days,field) {
        days.map { day -> if(activity) day.takeIf { it.rows.isNotEmpty() }?.total()?.minutes?.toString() else day.latest(field) }
    }
    val max=values.filterNotNull().maxOfOrNull { it.toFloat() }
    if(max==null) { HdEmpty(stringResource(R.string.mv_empty));return }
    var picked by remember(values,field) { mutableIntStateOf(values.indexOfLast { it!=null }) }
    val unit=if(activity) stringResource(R.string.sl_minutes) else "cm"
    if(!compact) {
        val points=values.mapIndexed { index,v -> v?.let { HdPoint(days[index].date.toString(),it,it.toFloat()/max) } }
        HdChart(points,unit,stringResource(R.string.mv_empty),listPoints=false) { picked=it }
        PeriodActions(R.string.previous,R.string.next,picked>0,picked<days.lastIndex,{picked--},{picked++})
    }
    val day=days[picked]
    Text(day.date.toString()+" · "+(values[picked]?.let { "$it $unit" } ?: stringResource(R.string.no_record)))
    if(!activity) DailyWeightSummary(s,day.date)
    if(activity && day.rows.isNotEmpty()) Total(listOf(day))
    if(day.rows.isNotEmpty()) {
        var expand by remember(picked) { mutableStateOf(false) }
        TextButton({ expand=!expand }) { Text(stringResource(R.string.records)+" ("+day.rows.size+")") }
        if(expand) MotionList(s,day.rows)
    }
}

@Composable private fun Add(s:MotionState,id:CardId,date:LocalDate?) {
    HdButton(stringResource(if(id==CardId.activity) R.string.mv_add_work else R.string.mv_add_size),!s.busy) { s.start(id,date) }
}

@Composable internal fun MotionCard(s:MotionState,card:CardItem,end:LocalDate) {
    HdCard {
        Text(cardTitle(card.id),style=MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.m6_local))
        Add(s,card.id,null)
        Text(stringResource(R.string.weight_range,end.minusDays(6).toString(),end.toString()))
        MotionRows(s,card.id,end.minusDays(6),end) { _,days ->
            MotionTrend(s,card.id,days,card.density==CardDensity.COMPACT)
        }
        ErrorText(s.failure)
    }
}

@Composable internal fun MotionPage(s:MotionState,id:CardId,date:LocalDate?,change:(LocalDate)->Unit) {
    Text(stringResource(R.string.m6_local))
    Text(stringResource(if(id==CardId.activity) R.string.mv_separate else R.string.mv_cm_hint))
    Add(s,id,date)
    ErrorText(s.failure)
    if(date!=null) {
        FlowRow {
            FilterOption(stringResource(R.string.local_week),!s.month) { s.month=false }
            FilterOption(stringResource(R.string.local_month),s.month) { s.month=true }
        }
        val range=calendarWindow(date,s.month)
        PeriodActions(R.string.local_prior_period,R.string.local_next_period,true,true,
            { change(if(s.month) date.minusMonths(1) else date.minusWeeks(1)) },
            { change(if(s.month) date.plusMonths(1) else date.plusWeeks(1)) })
        TextButton({ change(LocalDate.now()) }) { Text(stringResource(R.string.today)) }
        MotionRows(s,id,range.start,range.endInclusive) { _,days ->
            MeasurementGrid(days.map { it.date to it.rows.size },date,change)
            Text(date.toString())
            if(id==CardId.bodySize) DailyWeightSummary(s,date)
            val chosen=days.single { it.date==date }
            if(id==CardId.activity && chosen.rows.isNotEmpty()) Total(listOf(chosen))
            MotionList(s,chosen.rows)
        }
    } else {
        FlowRow { listOf(7,30,90).forEach { n -> FilterOption(stringResource(R.string.weight_days,n),s.range==n) { s.range=n } } }
        PeriodActions(R.string.local_prior_period,R.string.local_next_period,true,true,
            { s.end=s.end.minusDays(s.range.toLong()) },{ s.end=s.end.plusDays(s.range.toLong()) })
        TextButton({ s.end=LocalDate.now() }) { Text(stringResource(R.string.today)) }
        val from=s.end.minusDays(s.range-1L)
        Text(stringResource(R.string.weight_range,from.toString(),s.end.toString()))
        MotionRows(s,id,from,s.end) { rows,days ->
            MotionTrend(s,id,days)
            HorizontalDivider()
            Text(stringResource(R.string.records),style=MaterialTheme.typography.titleLarge)
            MotionList(s,rows)
        }
    }
}
