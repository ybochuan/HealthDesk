package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun visitAction(action:EncounterAction)=stringResource(when(action) {
    EncounterAction.CREATE -> R.string.vis_create
    EncounterAction.EDIT -> R.string.vis_edit
    EncounterAction.VOID -> R.string.vis_void
    EncounterAction.RESTORE -> R.string.vis_restore
})

@Composable private fun VisitText(labelId:Int,text:String,enabled:Boolean,update:(String)->Unit) {
    OutlinedTextField(value=text,onValueChange={ if(it.length<=4000) update(it) },
        label={ Text(stringResource(labelId)) },enabled=enabled,minLines=2,maxLines=6)
}
@Composable private fun VisitForm(s:EncounterState,f:EncounterDraft) {
    val ready=!s.busy
    Text(visitAction(f.action))
    if(f.editing) {
        val r=f.fields
        LocalField(r.date,stringResource(R.string.vis_date),10,ready) { f.fields=f.fields.copy(date=it) }
        LocalField(r.hospital,stringResource(R.string.vis_hospital),240,ready) { f.fields=f.fields.copy(hospital=it) }
        LocalField(r.department,stringResource(R.string.vis_department),240,ready) { f.fields=f.fields.copy(department=it) }
        LocalField(r.doctor,stringResource(R.string.vis_doctor),240,ready) { f.fields=f.fields.copy(doctor=it) }
        VisitText(R.string.vis_reason,r.reason,ready) { f.fields=f.fields.copy(reason=it) }
        VisitText(R.string.vis_diagnosis,r.diagnosis,ready) { f.fields=f.fields.copy(diagnosis=it) }
        VisitText(R.string.vis_advice,r.advice,ready) { f.fields=f.fields.copy(advice=it) }
        VisitText(R.string.vis_revisit,r.revisit,ready) { f.fields=f.fields.copy(revisit=it) }
        VisitText(R.string.vis_note,r.note,ready) { f.fields=f.fields.copy(note=it) }
    }
    if(f.action!=EncounterAction.CREATE)
        LocalField(f.reason,stringResource(R.string.vis_change),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.vis_confirm)+" · "+visitAction(f.action),ready) { s.save() }
    HdButton(stringResource(R.string.vis_cancel),ready) { s.back() }
}

@Composable private fun VisitVersion(v:EncounterVersion) {
    val r=v.row
    Text("#"+(v.edit.expected+1)+" · "+visitAction(v.edit.action)+" · "+v.saved)
    for((label,value) in listOf(R.string.vis_date to r.date,R.string.vis_hospital to r.hospital,
        R.string.vis_department to r.department,R.string.vis_doctor to r.doctor,R.string.vis_reason to r.reason,
        R.string.vis_diagnosis to r.diagnosis,R.string.vis_advice to r.advice,R.string.vis_revisit to r.revisit,
        R.string.vis_note to r.note)) {
        Text(stringResource(label)+" · "+if(value.isEmpty()) stringResource(R.string.vis_missing) else value)
    }
    if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.vis_change)+" · "+v.edit.reason)
}

@Composable internal fun EncounterPanel(s:EncounterState,openPlans:()->Unit) {
    DisposableEffect(s) { onDispose { s.clear() } }
    Text(stringResource(R.string.vis_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.vis_scope))
    ErrorText(s.failure)
    val b=s.book
    val ready=!s.busy
    if(b==null) {
        if(ready) HdButton(stringResource(R.string.vis_reload)) { s.show() }
        return
    }
    Text(stringResource(if(b.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    val history=s.selected?.let { b.history(it) }.orEmpty()
    val head=history.lastOrNull()
    if(head!=null) Text(head.row.date+" · "+head.row.hospital)
    val draft=s.draft
    if(draft!=null) { VisitForm(s,draft);return }
    var limit by remember(b,s.selected) { mutableIntStateOf(8) }
    if(head==null) {
        HdButton(visitAction(EncounterAction.CREATE),ready) { s.begin(EncounterAction.CREATE) }
        HdButton(stringResource(R.string.vis_plans),ready) { s.clear();openPlans() }
        val rows=b.heads
        if(rows.isEmpty()) Text(stringResource(R.string.vis_empty))
        for(v in rows.take(limit)) {
            val flag=if(v.voided) stringResource(R.string.vis_voided)+" · " else ""
            HdButton(flag+v.row.date+" · "+v.row.hospital,ready) { s.select(v.edit.record) }
        }
        if(rows.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
    } else {
        if(!head.voided) HdButton(visitAction(EncounterAction.EDIT),ready) { s.begin(EncounterAction.EDIT) }
        val action=if(head.voided) EncounterAction.RESTORE else EncounterAction.VOID
        HdButton(visitAction(action),ready) { s.begin(action) }
        Text(stringResource(R.string.vis_history))
        history.asReversed().take(limit).forEach { VisitVersion(it) }
        if(history.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
    }
}
