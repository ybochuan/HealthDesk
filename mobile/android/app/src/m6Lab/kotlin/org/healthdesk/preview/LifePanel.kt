package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun kindLabel(k:LifeKind)=stringResource(when(k) {
    LifeKind.QUANTITY -> R.string.c4_quantity
    LifeKind.DURATION -> R.string.c4_duration
    LifeKind.STATE -> R.string.c4_state
    LifeKind.EVENT -> R.string.c4_event
})
@Composable private fun lifeAction(a:LifeAction)=stringResource(when(a) {
    LifeAction.DEFINE -> R.string.c4_define
    LifeAction.CONFIGURE -> R.string.c4_configure
    LifeAction.ADD -> R.string.c4_add
    LifeAction.EDIT -> R.string.c4_edit
    LifeAction.VOID -> R.string.c4_void
    LifeAction.RESTORE -> R.string.c4_restore
})
@Composable private fun templateLabel(t:LifeTemplate):String {
    val status=stringResource(if(t.enabled) R.string.c4_enabled else R.string.c4_disabled)
    return listOf(t.name,kindLabel(t.kind),t.unit,status).filter { it.isNotEmpty() }.joinToString(" · ")
}
@Composable private fun readingLabel(r:LifeReading,voided:Boolean):String {
    val prefix=if(voided) stringResource(R.string.weight_voided)+" · " else ""
    return prefix+r.date+" "+r.time+" · "+(r.value ?: stringResource(R.string.c4_unknown))
}

@Composable private fun LifeForm(s:LifeState,f:LifeDraft) {
    val ready=!s.busy
    Text(lifeAction(f.action))
    if(f.templateMode) {
        LocalField(f.name,stringResource(R.string.c4_name),96,ready) { f.name=it }
        val editable=ready && f.action==LifeAction.DEFINE && !f.water
        if(f.action==LifeAction.DEFINE && !f.water) LifeKind.entries.forEach { kind ->
            FilterOption(kindLabel(kind),kind==f.kind,editable) { f.kind=kind }
        } else Text(kindLabel(f.kind))
        if(f.kind==LifeKind.QUANTITY) LocalField(f.unit,stringResource(R.string.c4_unit),32,editable) { f.unit=it }
        if(f.action==LifeAction.CONFIGURE)
            FilterOption(stringResource(R.string.c4_enabled),f.enabled,ready) { f.enabled=!f.enabled }
    }
    if(f.readingMode) {
        LocalField(f.date,stringResource(R.string.c4_date),10,ready) { f.date=it }
        LocalField(f.time,stringResource(R.string.c4_time),5,ready) { f.time=it }
        FilterOption(stringResource(R.string.c4_unknown),f.unknown,ready) { f.unknown=!f.unknown }
        if(!f.unknown) LocalField(f.value,kindLabel(f.kind),200,ready) { f.value=it }
        LocalField(f.note,stringResource(R.string.c4_note),1000,ready) { f.note=it }
    }
    if(f.action!=LifeAction.ADD && f.action!=LifeAction.DEFINE)
        LocalField(f.reason,stringResource(R.string.c4_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.c4_save),ready) { s.save() }
}

@Composable private fun <T> LifeList(items:List<T>,render:@Composable (T)->Unit) {
    var limit by remember(items) { mutableIntStateOf(8) }
    items.take(limit).forEach { render(it) }
    if(items.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
}

@Composable private fun MetricDetails(s:LifeState,b:LifeBook,id:String,t:LifeTemplate) {
    if(t.enabled) HdButton(lifeAction(LifeAction.ADD),!s.busy) { s.begin(LifeAction.ADD) }
    HdButton(lifeAction(LifeAction.CONFIGURE),!s.busy) { s.begin(LifeAction.CONFIGURE) }
    val items=remember(b,id) { b.items(id) }
    if(items.isEmpty()) Text(stringResource(R.string.c4_empty))
    LifeList(items) { (key,e) ->
        HdButton(readingLabel(e.reading,e.voided),!s.busy) { s.selectEntry(key) }
    }
    Text(stringResource(if(t.kind==LifeKind.STATE || t.kind==LifeKind.EVENT) R.string.c4_counts else R.string.c4_totals))
    var days by remember(id) { mutableIntStateOf(7) }
    listOf(7,30,90).forEach { d ->
        FilterOption(d.toString()+" "+stringResource(R.string.c4_days),d==days,!s.busy) { days=d }
    }
    val today=LocalDate.now()
    val trend=remember(b,id,days,today) { b.trend(id,today,days).asReversed() }
    LifeList(trend) { day ->
        val value=day.value ?: if(day.unknown>0) stringResource(R.string.c4_unknown) else stringResource(R.string.c4_empty)
        val extra=if(day.unknown>0 && day.value!=null) " · "+stringResource(R.string.c4_unknown)+" × "+day.unknown else ""
        Text(day.date.toString()+" · "+value+extra)
    }
    Text(stringResource(R.string.c4_configs))
    LifeList(b.events.filter { it.change.template!=null && it.change.target.ifEmpty { it.change.operation }==id }.asReversed()) { v ->
        Text(templateLabel(checkNotNull(v.change.template))+" · "+v.saved)
        if(v.change.reason.isNotEmpty()) Text(v.change.reason)
    }
}

@Composable internal fun LifePanel(s:LifeState) {
    Text(stringResource(R.string.c4_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.c4_scope))
    ErrorText(s.failure)
    val b=s.book
    if(b==null) {
        if(!s.busy) HdButton(stringResource(R.string.c4_reload)) { s.show() }
        return
    }
    Text(stringResource(if(b.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    val id=s.metric
    val t=id?.let { b.templates[it] }
    val e=s.entry?.let { b.entries[it] }
    val f=s.draft
    if(t!=null) Text(templateLabel(t))
    if(e!=null) Text(readingLabel(e.reading,e.voided))
    when {
        f!=null -> LifeForm(s,f)
        id==null || t==null -> {
            val water=stringResource(R.string.c4_water)
            if(b.templates.values.none { it.water })
                HdButton(stringResource(R.string.c4_water_template),!s.busy) { s.begin(LifeAction.DEFINE,water) }
            HdButton(lifeAction(LifeAction.DEFINE),!s.busy) { s.begin(LifeAction.DEFINE) }
            LifeList(b.templates.toList()) { (key,item) ->
                HdButton(templateLabel(item),!s.busy) { s.selectMetric(key) }
            }
        }
        e==null -> MetricDetails(s,b,id,t)
        else -> {
            if(t.enabled && !e.voided) HdButton(lifeAction(LifeAction.EDIT),!s.busy) { s.begin(LifeAction.EDIT) }
            val action=if(e.voided) LifeAction.RESTORE else LifeAction.VOID
            HdButton(lifeAction(action),!s.busy) { s.begin(action) }
            Text(stringResource(R.string.c4_history))
            LifeList(e.revisions.asReversed()) { index ->
                val v=b.events[index]
                Text(lifeAction(v.change.action)+" · "+v.saved)
                v.change.reading?.let { r ->
                    Text(readingLabel(r,false))
                    if(r.note.isNotEmpty()) Text(r.note)
                }
                if(v.change.reason.isNotEmpty()) Text(v.change.reason)
            }
        }
    }
}
