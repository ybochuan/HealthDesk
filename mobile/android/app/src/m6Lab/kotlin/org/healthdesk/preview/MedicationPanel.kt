package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun status(a:Adherence?)=stringResource(when(a) {
    Adherence.YES -> R.string.b1_yes
    Adherence.NO -> R.string.b1_no
    else -> R.string.b1_unknown
})

@Composable private fun summary(row:CareVersion):String {
    val label=when(val v=row.value) {
        is DosePlan -> listOf(v.name,v.time,v.start,v.end,
            stringResource(if(v.enabled) R.string.b1_on else R.string.b1_off)).filterNotNull().joinToString(" · ")
        is MedicationFact -> listOfNotNull(v.name,v.moment.day,v.moment.clock,v.moment.zone,
            java.time.ZoneOffset.ofTotalSeconds(v.moment.offsetMinutes*60),v.dose,status(v.adherence)).joinToString(" · ")
        else -> error("Unexpected medication row")
    }
    return if(row.voided) stringResource(R.string.weight_voided)+" · "+label else label
}

@Composable private fun actionLabel(action:CareAction)=stringResource(when(action) {
    CareAction.ADD -> R.string.b1_create
    CareAction.EDIT -> R.string.b1_edit
    CareAction.VOID -> R.string.b1_void
    CareAction.RESTORE -> R.string.b1_restore
    else -> error("Unexpected medication action")
})

@Composable private fun Form(s:MedicationState,f:MedicationDraft) {
    val ready=!s.busy
    Text(actionLabel(f.action)+" · "+stringResource(if(f.plan) R.string.b1_plans else R.string.b1_facts))
    if(f.editing) {
        LocalField(f.name,stringResource(R.string.b1_name),if(f.plan) 200 else 320,ready) { f.name=it }
        LocalField(f.day,stringResource(if(f.plan) R.string.b1_start else R.string.b1_date),10,ready) { f.day=it }
        LocalField(f.time,stringResource(R.string.b1_time),5,ready) { f.time=it }
        if(f.plan) {
            LocalField(f.end,stringResource(R.string.b1_end),10,ready) { f.end=it }
            FilterOption(stringResource(R.string.b1_on),f.enabled,ready) { f.enabled=!f.enabled }
        } else {
            LocalField(f.zone,stringResource(R.string.b1_zone),96,ready) { f.zone=it }
            LocalField(f.offset,stringResource(R.string.b1_offset),6,ready) { f.offset=it }
            LocalField(f.dose,stringResource(R.string.b1_dose),320,ready) { f.dose=it }
            Adherence.entries.forEach { a -> FilterOption(status(a),a==f.adherence,ready) { f.adherence=a } }
        }
    }
    if(f.action!=CareAction.ADD) LocalField(f.reason,stringResource(R.string.b1_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.b1_save),ready) { s.save() }
}

@Composable private fun Rows(s:MedicationState,rows:List<CareVersion>,history:Boolean=false) {
    var limit by remember(rows) { mutableIntStateOf(8) }
    rows.take(limit).forEach { row ->
        if(history) {
            Text(actionLabel(row.edit.action)+" · "+row.saved)
            Text(summary(row))
            (row.value as? MedicationFact)?.let { v ->
                Text(listOfNotNull(v.frequency,v.start,v.end,v.stop,v.note).filter { it.toString().isNotEmpty() }.joinToString(" · "))
            }
            if(row.edit.reason.isNotEmpty()) Text(row.edit.reason)
        } else HdButton(summary(row),!s.busy) { s.select(row.edit.record) }
    }
    if(rows.size>limit) HdButton(stringResource(R.string.m6_follow_more),!s.busy) { limit+=8 }
}

@Composable internal fun MedicationPanel(s:MedicationState) {
    Text(stringResource(R.string.b1_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.b1_scope))
    ErrorText(s.failure)
    val view=s.view
    if(view==null) {
        if(!s.busy) HdButton(stringResource(R.string.m6_follow_reload)) { s.show() }
        return
    }
    val history=s.selected?.let { view.history(it) }.orEmpty()
    val head=history.firstOrNull()
    val form=s.draft
    if(head!=null) Text(summary(head))
    when {
        form!=null -> Form(s,form)
        head!=null -> {
            val plan=head.value is DosePlan
            val actions=if(head.voided) listOf(CareAction.RESTORE) else listOf(CareAction.EDIT,CareAction.VOID)
            actions.forEach { action ->
                HdButton(actionLabel(action),!s.busy) { s.begin(action,plan) }
            }
            Text(stringResource(R.string.b1_history))
            Rows(s,history,true)
        }
        else -> {
            Text(stringResource(R.string.b1_facts))
            HdButton(stringResource(R.string.b1_add_fact),!s.busy) { s.begin(CareAction.ADD,false) }
            Rows(s,view.records)
            Text(stringResource(R.string.b1_plans)+" · "+view.definitions+"/"+MAX_DOSE_PLANS)
            if(view.definitions>=MAX_DOSE_PLANS) Text(stringResource(R.string.b1_capacity))
            HdButton(stringResource(R.string.b1_add_plan),!s.busy && view.definitions<MAX_DOSE_PLANS) { s.begin(CareAction.ADD,true) }
            Rows(s,view.plans)
        }
    }
}
