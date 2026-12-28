@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
package org.healthdesk.preview

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.healthdesk.contract.Failure
import org.healthdesk.preview.design.*
import java.time.*

@Composable private fun kindName(kind:SleepKind)=stringResource(if(kind==SleepKind.NIGHT) R.string.sl_night else R.string.sl_nap)
@Composable private fun SleepError(f:Failure?) { f?.let { HdError(it.text(LocalConfiguration.current.locales[0].language=="zh")) } }

@Composable internal fun ClockFields(clock:SleepClock,start:Boolean,enabled:Boolean,
    dateLabel:Int=if(start) R.string.sl_start_date else R.string.sl_end_date,
    timeLabel:Int=if(start) R.string.sl_start_time else R.string.sl_end_time,
    zoneLabel:Int=if(start) R.string.sl_start_zone else R.string.sl_end_zone,edit:(SleepClock)->Unit) {
    LocalField(clock.day,stringResource(dateLabel),10,enabled) {
        edit(clock.copy(day=it,offset=null))
    }
    LocalField(clock.time,stringResource(timeLabel),5,enabled) {
        edit(clock.copy(time=it,offset=null))
    }
    LocalField(clock.zone,stringResource(zoneLabel),96,enabled) {
        edit(clock.copy(zone=it,offset=null))
    }
    if(clock.zone.isBlank()) {
        var raw by remember(clock.day,clock.time) { mutableStateOf(clock.offset?.toString().orEmpty()) }
        LocalField(raw,stringResource(R.string.sl_offset),5,enabled) { raw=it;edit(clock.copy(offset=it.toIntOrNull())) }
    } else {
        val offsets=remember(clock.day,clock.time,clock.zone) {
            runCatching { ZoneId.of(clock.zone).rules.getValidOffsets(LocalDateTime.parse(clock.day+"T"+clock.time)) }.getOrDefault(emptyList())
        }
        if(offsets.size>1) {
            Text(stringResource(R.string.weight_overlap))
            FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                offsets.forEach { o -> FilterOption(o.id,clock.offset==o.totalSeconds/60,enabled) { edit(clock.copy(offset=o.totalSeconds/60)) } }
            }
        } else offsets.singleOrNull()?.let { Text("UTC"+it.id) }
    }
}

internal fun SleepClock.display()=day+" "+time+" · "+zone+" "+ZoneOffset.ofTotalSeconds(checkNotNull(offset)*60).id

@Composable private fun SleepReading(row:SleepVersion) {
    Text(kindName(row.input.kind),style=MaterialTheme.typography.titleMedium)
    Text(stringResource(if(row.source=="SELF_MANUAL") R.string.weight_self else R.string.weight_care))
    Text(stringResource(R.string.sl_starts,row.input.start.display()))
    Text(stringResource(R.string.sl_ends,row.input.end.display()))
    Text(stringResource(R.string.sl_span,row.spanMinutes))
    if(row.input.note.isNotEmpty()) Text(row.input.note)
    if(row.voided) HdStatus(stringResource(R.string.weight_voided))
}

@Composable internal fun SleepEditor(s:SleepState,onDate:(LocalDate)->Unit) {
    Text(stringResource(R.string.sl_local),style=MaterialTheme.typography.titleLarge)
    SleepError(s.failure)
    val enabled=!s.busy
    val history=s.history
    if(history!=null) {
        val head=history.first()
        SleepReading(head)
        if(!head.voided) HdButton(stringResource(R.string.sl_edit),enabled) { s.edit(ManualAction.EDIT,head) }
        TextButton({ s.edit(if(head.voided) ManualAction.RESTORE else ManualAction.VOID,head) },enabled=enabled) {
            Text(stringResource(if(head.voided) R.string.sl_restore else R.string.sl_void))
        }
        TextButton({ s.back() },enabled=enabled) { Text(stringResource(R.string.local_back)) }
        Text(stringResource(R.string.m6_history))
        history.forEach { v -> HdCard {
            Text(stringResource(when(v.change.action) {
                ManualAction.ADD -> R.string.weight_added
                ManualAction.EDIT -> R.string.weight_corrected
                ManualAction.VOID -> R.string.weight_voided
                ManualAction.RESTORE -> R.string.weight_restored
            }))
            SleepReading(v)
            if(v.change.reason.isNotEmpty()) Text(v.change.reason)
            Text(Instant.ofEpochMilli(v.saved).toString())
        } }
        return
    }
    val f=s.draft ?: return
    val edit=s.action==ManualAction.ADD || s.action==ManualAction.EDIT
    if(edit) {
        FlowRow(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
            SleepKind.entries.forEach { k -> FilterOption(kindName(k),k==f.kind,enabled) { s.draft=f.copy(kind=k) } }
        }
        Text(stringResource(R.string.sl_zone_hint))
        ClockFields(f.start,true,enabled) { s.draft=f.copy(start=it) }
        ClockFields(f.end,false,enabled) { s.draft=f.copy(end=it) }
        LocalField(f.note,stringResource(R.string.m6_note),1000,enabled) { s.draft=f.copy(note=it) }
    } else {
        Text(stringResource(if(s.action==ManualAction.VOID) R.string.sl_void else R.string.sl_restore))
        Text(kindName(f.kind)+" · "+f.start.display()+" → "+f.end.display())
    }
    Text(stringResource(R.string.sl_unknown),style=MaterialTheme.typography.bodySmall)
    if(s.action!=ManualAction.ADD) LocalField(s.reason,stringResource(R.string.m6_reason),400,enabled) { s.reason=it }
    HdButton(stringResource(if(edit) R.string.local_save else R.string.local_confirm),enabled) { s.save(onDate) }
    TextButton({ s.back() },enabled=enabled) { Text(stringResource(R.string.local_cancel)) }
    SleepError(s.failure)
}

@Composable private fun SleepRows(s:SleepState,from:LocalDate,to:LocalDate,content:@Composable (List<SleepVersion>)->Unit) {
    key(s,from,to,s.revision) {
        var rows by remember { mutableStateOf<Result<List<SleepVersion>>?>(null) }
        LaunchedEffect(Unit) { s.rows(from,to) { rows=it } }
        val result=rows
        when { result==null -> Text(stringResource(R.string.local_loading))
            result.isFailure -> SleepError(s.error(checkNotNull(result.exceptionOrNull())))
            else -> content(result.getOrThrow()) }
    }
}

@Composable private fun SleepList(s:SleepState,rows:List<SleepVersion>) {
    if(rows.isEmpty()) HdEmpty(stringResource(R.string.sl_missing))
    rows.forEach { v -> HdCard {
        SleepReading(v)
        TextButton({ s.inspect(v) },enabled=!s.busy) { Text(stringResource(R.string.m6_history)) }
    } }
}

@Composable private fun SleepTrend(days:List<List<SleepVersion>>,end:LocalDate) {
    val sums=days.map { list -> list.takeIf { it.isNotEmpty() }?.sumOf { it.spanMinutes } }
    val max=sums.filterNotNull().maxOrNull() ?: return
    Text(stringResource(R.string.sl_sum))
    val points=sums.mapIndexed { i,v -> v?.let {
        HdPoint(end.minusDays(days.lastIndex.toLong()-i).toString(),it.toString(),it.toFloat()/max.coerceAtLeast(1))
    } }
    var picked by remember(days,end) { mutableIntStateOf(sums.indexOfLast { it!=null }) }
    HdChart(points,stringResource(R.string.sl_minutes),stringResource(R.string.sl_missing),listPoints=false) { picked=it }
    PeriodActions(R.string.previous,R.string.next,picked>0,picked<days.lastIndex,{picked--},{picked++})
    if(picked in sums.indices) Text(end.minusDays((sums.lastIndex-picked).toLong()).toString()+" · "+
        (sums[picked]?.let { stringResource(R.string.sl_span,it) } ?: stringResource(R.string.no_record)))
}

@Composable internal fun SleepCard(s:SleepState,card:CardItem,end:LocalDate) {
    HdCard {
        Text(cardTitle(CardId.sleep),style=MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.sl_local))
        HdButton(stringResource(R.string.sl_add),!s.busy) { s.start() }
        SleepRows(s,end.minusDays(6),end) { rows ->
            val days=sleepDays(rows,end,7)
            val last=days.lastOrNull { it.isNotEmpty() }
            if(last==null) HdEmpty(stringResource(R.string.sl_missing))
            else {
                Text(stringResource(R.string.sl_latest,last.first().input.end.day))
                Text(stringResource(R.string.sl_span,last.sumOf { it.spanMinutes }))
                if(card.density==CardDensity.FULL) SleepTrend(days,end)
            }
        }
        Text(stringResource(R.string.sl_unknown),style=MaterialTheme.typography.bodySmall)
        SleepError(s.failure)
    }
}

@Composable internal fun SleepPage(s:SleepState,date:LocalDate?,change:(LocalDate)->Unit) {
    Text(stringResource(R.string.sl_local),style=MaterialTheme.typography.titleMedium)
    Text(stringResource(R.string.sl_day))
    HdButton(stringResource(R.string.sl_add),!s.busy) { s.start(date ?: LocalDate.now()) }
    FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
        FilterOption(stringResource(R.string.sl_all),s.filter==null,!s.busy) { s.filter=null }
        SleepKind.entries.forEach { k -> FilterOption(kindName(k),s.filter==k,!s.busy) { s.filter=k } }
    }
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
        SleepRows(s,range.start,range.endInclusive) { rows ->
            val days=sleepDays(rows.filter { s.filter==null || it.input.kind==s.filter },range.endInclusive,
                (range.endInclusive.toEpochDay()-range.start.toEpochDay()+1).toInt())
            MeasurementGrid(days.mapIndexed { i,l -> range.start.plusDays(i.toLong()) to l.size },date,change)
            Text(date.toString()); SleepList(s,days[(date.toEpochDay()-range.start.toEpochDay()).toInt()])
        }
    } else {
        FlowRow { listOf(7,30,90).forEach { n -> FilterOption(stringResource(R.string.weight_days,n),s.range==n) { s.range=n } } }
        PeriodActions(R.string.local_prior_period,R.string.local_next_period,true,true,
            { s.end=s.end.minusDays(s.range.toLong()) },{ s.end=s.end.plusDays(s.range.toLong()) })
        TextButton({ s.end=LocalDate.now() }) { Text(stringResource(R.string.today)) }
        val from=s.end.minusDays(s.range-1L)
        Text(stringResource(R.string.weight_range,from.toString(),s.end.toString()))
        SleepRows(s,from,s.end) { all ->
            val rows=all.filter { s.filter==null || it.input.kind==s.filter }
            val days=sleepDays(rows,s.end,s.range)
            Text(stringResource(R.string.sl_days,days.sumOf { it.size },days.count { it.isNotEmpty() }))
            SleepTrend(days,s.end); Text(stringResource(R.string.sl_unknown))
            SleepList(s,rows)
        }
    }
    SleepError(s.failure)
}
