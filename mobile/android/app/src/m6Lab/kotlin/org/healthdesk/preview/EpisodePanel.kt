package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import java.time.ZoneOffset
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun label(action:EpisodeAction)=stringResource(when(action) {
    EpisodeAction.CREATE -> R.string.d1_create
    EpisodeAction.EDIT -> R.string.d1_edit
    EpisodeAction.VOID -> R.string.d1_void
    EpisodeAction.RESTORE -> R.string.d1_restore
})
@Composable private fun episodeValue(key:String)=stringResource(when(key) {
    "self" -> R.string.d1_self
    "visit" -> R.string.d1_visit
    "mild" -> R.string.d1_mild
    "moderate" -> R.string.d1_moderate
    "severe" -> R.string.d1_severe
    "gone" -> R.string.d1_gone
    else -> R.string.d1_unknown
})
private fun offsetLabel(minutes:Int)="UTC"+ZoneOffset.ofTotalSeconds(minutes*60).id.removePrefix("Z")
@Composable private fun description(v:EpisodeVersion):String {
    val r=v.row
    val mark=if(v.voided) stringResource(R.string.d1_archived)+" · " else ""
    return mark+r.name+" · "+when(r) {
        is Course -> episodeValue(r.source)+" · "+r.start+" – "+(r.end ?: stringResource(R.string.d1_open))
        is Symptom -> episodeValue(r.level)+" · "+r.date+" "+r.time+" · "+r.zone+" "+offsetLabel(r.offset)
    }
}
@Composable private fun EpisodeForm(s:EpisodeState,f:EpisodeDraft) {
    val ready=!s.busy
    Text(label(f.action)+" · "+stringResource(if(f.point==null) R.string.d1_course else R.string.d1_point))
    if(f.editing) {
        LocalField(f.name,stringResource(R.string.d1_name),160,ready) { f.name=it }
        if(f.point==null) {
            Text(stringResource(R.string.d1_source))
            for(key in listOf("self","visit")) FilterOption(episodeValue(key),f.source==key,ready) { f.source=key }
            LocalField(f.start,stringResource(R.string.d1_start),10,ready) { f.clock(day=it) }
            LocalField(f.end,stringResource(R.string.d1_end),10,ready) { f.end=it }
        } else {
            LocalField(f.start,stringResource(R.string.d1_day),10,ready) { f.clock(day=it) }
            LocalField(f.time,stringResource(R.string.d1_time),5,ready) { f.clock(minute=it) }
            LocalField(f.zone,stringResource(R.string.d1_zone),96,ready) { f.clock(region=it) }
            val choices=f.choices()
            if(choices.isEmpty()) Text(stringResource(R.string.d1_invalid))
            if(choices.size>1) Text(stringResource(R.string.d1_fold))
            for(m in choices) FilterOption(offsetLabel(m),choices.size==1 || f.offset==m,ready) { f.choose(m) }
            Text(stringResource(R.string.d1_level))
            for(key in listOf("unknown","mild","moderate","severe","gone"))
                FilterOption(episodeValue(key),f.level==key,ready) { f.level=key }
        }
        LocalField(f.note,stringResource(R.string.d1_note),1000,ready) { f.note=it }
    }
    if(f.action!=EpisodeAction.CREATE) LocalField(f.reason,stringResource(R.string.d1_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.d1_save),ready && (!f.editing || f.row()!=null)) { s.save() }
}

@Composable internal fun EpisodePanel(s:EpisodeState) {
    Text(stringResource(R.string.d1_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.d1_scope))
    ErrorText(s.failure)
    val b=s.book
    if(b==null) {
        if(!s.busy) HdButton(stringResource(R.string.d1_reload)) { s.show() }
        return
    }
    val ready=!s.busy
    Text(stringResource(if(b.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    val history=s.selected?.let { b.history(it) }.orEmpty()
    val head=history.lastOrNull()
    var limit by remember(b,s.selected) { mutableIntStateOf(8) }
    val form=s.draft
    if(head!=null) Text(description(head))
    if(form!=null) { EpisodeForm(s,form);return }
    if(head==null) {
        val counts=b.summary(LocalDate.now())
        Text(stringResource(R.string.d1_counts)+" · "+counts.joinToString(" / "))
        HdButton(stringResource(R.string.d1_add),ready) { s.begin(EpisodeAction.CREATE) }
    } else {
        val parent=(head.row as? Symptom)?.parent
        val allowed=parent==null || b.history(parent).lastOrNull()?.voided==false
        if(allowed) {
            if(!head.voided) {
                if(parent==null) HdButton(stringResource(R.string.d1_add_point),ready) { s.begin(EpisodeAction.CREATE) }
                HdButton(label(EpisodeAction.EDIT),ready) { s.begin(EpisodeAction.EDIT) }
            }
            val action=if(head.voided) EpisodeAction.RESTORE else EpisodeAction.VOID
            HdButton(label(action),ready) { s.begin(action) }
        }
    }
    val rows=when {
        head==null -> b.courses()
        head.row is Course && !head.voided -> b.points(head.edit.record,true)
        else -> emptyList()
    }
    if(head==null || head.row is Course && !head.voided) {
        if(rows.isEmpty()) Text(stringResource(R.string.d1_empty))
        for(v in rows.take(limit)) HdButton(description(v),ready) { s.select(v.edit.record) }
    }
    if(history.isNotEmpty()) Text(stringResource(R.string.d1_history))
    for(v in history.asReversed().take(limit)) {
        Text("#"+(v.edit.expected+1)+" · "+label(v.edit.action)+" · "+v.saved)
        Text(description(v))
        (v.row as? Symptom)?.let { Text(it.utc) }
        if(v.row.note.isNotEmpty()) Text(v.row.note)
        if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.d1_reason)+" · "+v.edit.reason)
    }
    if(maxOf(rows.size,history.size)>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
}
