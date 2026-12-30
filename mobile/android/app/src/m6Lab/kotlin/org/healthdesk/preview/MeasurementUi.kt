@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
package org.healthdesk.preview

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import java.math.MathContext
import java.time.*
import org.healthdesk.preview.design.*
import org.healthdesk.contract.Failure

@Composable private fun title(kind:Metric)=cardTitle(CardId.valueOf(kind.name))

@Composable private fun sceneName(value:String)=stringResource(when(value) {
    "left" -> R.string.m6_left
    "right" -> R.string.m6_right
    "fasting" -> R.string.m6_fast
    "after" -> R.string.m6_after
    "axilla" -> R.string.m6_under
    "ear" -> R.string.m6_ear
    "oral" -> R.string.m6_oral
    "forehead" -> R.string.m6_forehead
    "rectal" -> R.string.m6_rectal
    else -> R.string.m6_unknown
})

@Composable private fun Scenes(kind:Metric,scene:String,enabled:Boolean,choose:(String)->Unit) {
    if(kind==Metric.pulse) return
    Text(stringResource(when(kind) {
        Metric.bp -> R.string.m6_arm
        Metric.temp -> R.string.m6_site
        else -> R.string.m6_scene
    }))
    FlowRow(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
        kind.scenes.forEach { option ->
            FilterOption(sceneName(option),scene==option,enabled) { choose(option) }
        }
    }
}

@Composable internal fun ErrorText(error:Failure?) {
    error?.let { HdError(it.text(LocalConfiguration.current.locales[0].language=="zh")) }
}

@Composable private fun Version(item:ManualVersion) {
    val f=item.input
    Text(f.label,style=MaterialTheme.typography.titleMedium)
    if(f.scene.isNotEmpty()) Text(sceneName(f.scene))
    Text(stringResource(R.string.weight_measured_at,f.day,f.time,f.zone,
        ZoneOffset.ofTotalSeconds(checkNotNull(f.offset)*60).id))
    if(f.note.isNotEmpty()) Text(f.note)
    if(item.voided) HdStatus(stringResource(R.string.weight_voided))
}

@Composable internal fun ManualEditor(state:ManualState,onDate:(LocalDate)->Unit) {
    if(state.medication.open) { MedicationPanel(state.medication);return }
    if(state.cycles.open) { CyclePanel(state.cycles);return }
    if(state.oral.open) { OralPanel(state.oral);return }
    if(state.life.open) { LifePanel(state.life);return }
    if(state.meals.open) { MealPanel(state.meals);return }
    if(state.episodes.open) { EpisodePanel(state.episodes);return }
    if(state.reports.open) { ReportPanel(state.reports);return }
    if(state.encounters.open) { EncounterPanel(state.encounters) { state.follow.show() };return }
    if(state.follow.open) { FollowPanel(state.follow);return }
    if(state.motion.open) { MotionEditor(state.motion,onDate);return }
    if(state.sleep.open) { SleepEditor(state.sleep,onDate);return }
    val enabled=!state.busy
    Text(stringResource(if(state.slot==Slot.A) R.string.weight_self else R.string.weight_care))
    ErrorText(state.failure)
    val history=state.history
    if(history!=null) {
        val latest=history.first()
        Text(title(latest.input.kind),style=MaterialTheme.typography.titleLarge)
        Version(latest)
        if(!latest.voided) HdButton(stringResource(R.string.m6_edit),enabled) { state.edit(ManualAction.EDIT,latest) }
        TextButton({ state.edit(if(latest.voided) ManualAction.RESTORE else ManualAction.VOID,latest) },enabled=enabled) {
            Text(stringResource(if(latest.voided) R.string.weight_restore else R.string.weight_void))
        }
        TextButton({ state.back() },enabled=enabled) { Text(stringResource(R.string.local_back)) }
        Text(stringResource(R.string.m6_history),style=MaterialTheme.typography.titleMedium)
        history.forEach { row ->
            HdCard {
                Text(stringResource(when(row.change.action) {
                    ManualAction.ADD -> R.string.weight_added
                    ManualAction.EDIT -> R.string.weight_corrected
                    ManualAction.VOID -> R.string.weight_voided
                    ManualAction.RESTORE -> R.string.weight_restored
                }))
                Version(row)
                Text(Instant.ofEpochMilli(row.saved).toString())
                if(row.change.reason.isNotEmpty()) Text(row.change.reason)
            }
        }
        return
    }
    val f=state.draft ?: return
    Text(title(f.kind)+" · "+f.kind.unit,style=MaterialTheme.typography.titleLarge)
    val editing=state.action==ManualAction.ADD || state.action==ManualAction.EDIT
    if(editing) {
        Scenes(f.kind,f.scene,enabled) { state.draft=f.copy(scene=it) }
        LocalField(f.value,stringResource(if(f.kind==Metric.bp) R.string.m6_sys else R.string.weight_value),16,enabled,KeyboardType.Decimal) {
            state.draft=f.copy(value=it)
        }
        if(f.kind==Metric.bp) LocalField(f.second,stringResource(R.string.m6_dia),16,enabled,KeyboardType.Decimal) {
            state.draft=f.copy(second=it)
        }
        LocalField(f.day,stringResource(R.string.weight_date),10,enabled) { state.draft=f.copy(day=it,offset=null) }
        LocalField(f.time,stringResource(R.string.weight_time),5,enabled) { state.draft=f.copy(time=it,offset=null) }
        Text(stringResource(R.string.weight_zone,f.zone))
        val offsets=remember(f.day,f.time,f.zone) {
            runCatching { ZoneId.of(f.zone).rules.getValidOffsets(LocalDateTime.parse(f.day+"T"+f.time)) }.getOrDefault(emptyList())
        }
        if(offsets.size>1) {
            Text(stringResource(R.string.weight_overlap))
            offsets.forEach { o ->
                FilterOption(o.id,f.offset==o.totalSeconds/60,enabled) { state.draft=f.copy(offset=o.totalSeconds/60) }
            }
        }
        LocalField(f.note,stringResource(R.string.m6_note),1000,enabled) { state.draft=f.copy(note=it) }
        Text(stringResource(R.string.m6_hint),style=MaterialTheme.typography.bodySmall)
    } else {
        Text(stringResource(if(state.action==ManualAction.VOID) R.string.weight_void else R.string.weight_restore))
        Text(f.day+" "+f.time+" · "+f.label)
        if(f.scene.isNotEmpty()) Text(sceneName(f.scene))
    }
    if(state.action!=ManualAction.ADD) LocalField(state.reason,stringResource(R.string.m6_reason),1000,enabled) { state.reason=it }
    HdButton(stringResource(if(editing) R.string.local_save else R.string.local_confirm),enabled) { state.save(false,onDate) }
    if(state.action==ManualAction.ADD) TextButton({ state.save(true,onDate) },enabled=enabled) { Text(stringResource(R.string.m6_again)) }
    TextButton({ state.back() },enabled=enabled) { Text(stringResource(R.string.local_cancel)) }
    ErrorText(state.failure)
}

@Composable private fun Readings(state:ManualState,kind:Metric,from:LocalDate,end:LocalDate,
    content:@Composable (List<ManualVersion>)->Unit) {
    key(state,kind,from,end,state.refresh) {
        var result by remember { mutableStateOf<Result<List<ManualVersion>>?>(null) }
        LaunchedEffect(Unit) { state.load(kind,from,end) { result=it } }
        val data=result
        if(data==null) Text(stringResource(R.string.local_loading))
        else if(data.isFailure) ErrorText(state.error(checkNotNull(data.exceptionOrNull())))
        else content(data.getOrThrow())
    }
}

@Composable private fun ReadingList(state:ManualState,rows:List<ManualVersion>) {
    if(rows.isEmpty()) HdEmpty(stringResource(R.string.no_record))
    rows.forEach { row ->
        HdCard {
            Version(row)
            TextButton({ state.inspect(row) },enabled=!state.busy) { Text(stringResource(R.string.m6_history)) }
        }
    }
}

@Composable private fun Trend(state:ManualState,kind:Metric,rows:List<ManualVersion>,end:LocalDate,days:Int,compact:Boolean) {
    val scene=state.scene(kind)
    val series=manualDays(rows,kind,scene,end,days)
    val latest=series.lastOrNull { it.isNotEmpty() }?.firstOrNull()
    if(latest==null) {
        HdEmpty(stringResource(R.string.no_measure))
        return
    }
    Text(latest.input.label,style=MaterialTheme.typography.titleLarge)
    Text(latest.input.day+" · "+latest.input.time)
    if(compact) return
    Text(stringResource(R.string.m6_count,series.sumOf { it.size },series.count { it.isNotEmpty() }))
    Text(stringResource(R.string.m6_key),style=MaterialTheme.typography.bodySmall)
    var picked by remember(kind,scene,end,days,rows) { mutableIntStateOf(series.indexOfLast { it.isNotEmpty() }) }
    for(i in 0..(if(kind==Metric.bp) 1 else 0)) {
        val values=series.map { group -> group.firstOrNull()?.input?.let { if(i==0) it.value else it.second } }
        val numbers=values.filterNotNull().map { it.toBigDecimal() }
        val min=numbers.min()
        val span=numbers.max()-min
        val points=values.mapIndexed { index,value ->
            value?.let {
                val y=if(span.signum()==0) 0.5f else (it.toBigDecimal()-min).divide(span,MathContext.DECIMAL32).toFloat()
                HdPoint(end.minusDays(days-1L-index).toString(),it,y)
            }
        }
        if(kind==Metric.bp) Text(stringResource(if(i==0) R.string.m6_sys else R.string.m6_dia))
        HdChart(points,kind.unit,stringResource(R.string.no_measure),listPoints=false) { picked=it }
    }
    PeriodActions(R.string.previous,R.string.next,picked>0,picked<days-1,{picked--},{picked++})
    Text(end.minusDays(days-1L-picked).toString())
    ReadingList(state,series[picked])
}

@Composable internal fun MeasurementCard(state:ManualState,card:CardItem,end:LocalDate) {
    if(card.id in motionCards) { MotionCard(state.motion,card,end);return }
    if(card.id==CardId.sleep) { SleepCard(state.sleep,card,end);return }
    val kind=Metric.valueOf(card.id.name)
    HdCard {
        Text(title(kind),style=MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.m6_local))
        Scenes(kind,state.scene(kind),!state.busy) { state.scenes[kind]=it }
        HdButton(stringResource(R.string.m6_add),!state.busy) { state.start(kind) }
        Readings(state,kind,end.minusDays(6),end) { Trend(state,kind,it,end,7,card.density==CardDensity.COMPACT) }
        ErrorText(state.failure)
    }
}

@Composable internal fun MeasurementPage(state:ManualState,date:LocalDate?,change:(LocalDate)->Unit,weight:@Composable ()->Unit) {
    if(date==null) HdButton(stringResource(R.string.m6_follow_title),state.ready) { state.follow.show() }
    if(date==null) HdButton(stringResource(R.string.b1_title),state.ready) { state.medication.show() }
    if(date==null) HdButton(stringResource(R.string.c1_title),state.ready) { state.cycles.show() }
    if(date==null) HdButton(stringResource(R.string.c2_title),state.ready) { state.oral.show() }
    if(date==null) HdButton(stringResource(R.string.c4_title),state.ready) { state.life.show() }
    if(date==null) HdButton(stringResource(R.string.c3_title),state.ready) { state.meals.show() }
    if(date==null) HdButton(stringResource(R.string.d1_title),state.ready) { state.episodes.show() }
    if(date==null) HdButton(stringResource(R.string.d0_title),state.ready) { state.reports.show() }
    if(date==null) HdButton(stringResource(R.string.vis_title),state.ready) { state.encounters.show() }
    FlowRow(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
        FilterOption(stringResource(R.string.weight_title),state.metric==null && state.selected==null,state.ready) { state.metric=null;state.selected=null }
        Metric.entries.forEach { kind ->
            FilterOption(title(kind),state.metric==kind && state.selected==null,state.ready) { state.metric=kind;state.selected=null }
        }
    }
    FlowRow(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
        (listOf(CardId.sleep)+motionCards).forEach { id ->
            FilterOption(cardTitle(id),state.selected==id,state.ready) { state.selected=id }
        }
    }
    state.selected?.let { id ->
        if(id==CardId.sleep) SleepPage(state.sleep,date,change)
        else MotionPage(state.motion,id,date,change)
        return
    }
    val kind=state.metric
    if(kind==null) { weight();return }
    Text(stringResource(R.string.m6_local))
    Text(stringResource(if(state.slot==Slot.A) R.string.weight_self else R.string.weight_care))
    HdButton(stringResource(R.string.m6_add),!state.busy) { state.start(kind,date) }
    ErrorText(state.failure)
    val scene=state.scene(kind)
    Scenes(kind,scene,!state.busy) { state.scenes[kind]=it }
    if(date!=null) {
        FlowRow {
            FilterOption(stringResource(R.string.local_week),!state.month) { state.month=false }
            FilterOption(stringResource(R.string.local_month),state.month) { state.month=true }
        }
        val range=calendarWindow(date,state.month)
        PeriodActions(R.string.local_prior_period,R.string.local_next_period,true,true,
            { change(if(state.month) date.minusMonths(1) else date.minusWeeks(1)) },
            { change(if(state.month) date.plusMonths(1) else date.plusWeeks(1)) })
        TextButton({ change(LocalDate.now()) }) { Text(stringResource(R.string.today)) }
        Readings(state,kind,range.start,range.endInclusive) { rows ->
            val span=(range.endInclusive.toEpochDay()-range.start.toEpochDay()+1).toInt()
            val days=manualDays(rows,kind,scene,range.endInclusive,span)
            MeasurementGrid(days.mapIndexed { i,list -> range.start.plusDays(i.toLong()) to list.size },date,change)
            Text(date.toString())
            ReadingList(state,days[(date.toEpochDay()-range.start.toEpochDay()).toInt()])
        }
    } else {
        FlowRow { listOf(7,30,90).forEach { d ->
            FilterOption(stringResource(R.string.weight_days,d),state.days==d) { state.days=d }
        } }
        PeriodActions(R.string.local_prior_period,R.string.local_next_period,true,true,
            { state.end=state.end.minusDays(state.days.toLong()) },{ state.end=state.end.plusDays(state.days.toLong()) })
        TextButton({ state.end=LocalDate.now() }) { Text(stringResource(R.string.today)) }
        val from=state.end.minusDays(state.days-1L)
        Text(stringResource(R.string.weight_range,from.toString(),state.end.toString()))
        Readings(state,kind,from,state.end) { rows ->
            Trend(state,kind,rows,state.end,state.days,false)
            HorizontalDivider()
            Text(stringResource(R.string.records),style=MaterialTheme.typography.titleLarge)
            ReadingList(state,rows.filter { it.input.scene==scene })
        }
    }
}

@Composable internal fun ManualQuick(state:DailyState) {
    HdButton(cardTitle(CardId.sleep),!state.busy && !state.manual.sleep.busy) {
        state.quickChooser=false;state.manual.sleep.start()
    }
    motionCards.forEach { id ->
        HdButton(cardTitle(id),!state.busy && state.manual.ready) {
            state.quickChooser=false;state.manual.motion.start(id)
        }
    }
    Metric.entries.forEach { kind ->
        HdButton(title(kind),!state.busy && !state.manual.busy) {
            state.quickChooser=false
            state.manual.start(kind)
        }
    }
}
