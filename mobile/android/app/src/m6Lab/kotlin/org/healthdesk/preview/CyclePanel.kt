package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun gapLabel(gap:CycleGap)=stringResource(when(gap) {
    CycleGap.COMPLETE -> R.string.c1_complete
    CycleGap.MISSING -> R.string.c1_missing
    CycleGap.UNCERTAIN -> R.string.c1_uncertain
})

@Composable private fun cycleAction(action:CycleAction)=stringResource(when(action) {
    CycleAction.CREATE -> R.string.c1_create
    CycleAction.EDIT -> R.string.c1_edit
    CycleAction.VOID -> R.string.c1_void
    CycleAction.RESTORE -> R.string.c1_restore
})

@Composable private fun label(row:CycleVersion,today:LocalDate):String {
    val p=row.period
    val range=p.start+" – "+(p.end ?: stringResource(R.string.c1_open))
    val status=stringResource(if(p.confirmed) R.string.c1_confirmed else R.string.c1_unconfirmed)
    if(row.voided) return stringResource(R.string.weight_voided)+" · "+range+" · "+status+" · "+gapLabel(p.gap)
    val duration=p.duration(today)
    val days=if(duration>0) duration.toString()+" "+stringResource(R.string.c1_days) else stringResource(R.string.c1_unknown)
    return listOf(range,days,status,gapLabel(p.gap)).joinToString(" · ")
}

@Composable private fun CycleForm(s:CycleState,f:CycleDraft) {
    val ready=!s.busy
    Text(cycleAction(f.action))
    if(f.editing) {
        LocalField(f.start,stringResource(R.string.c1_start),10,ready) { f.start=it }
        LocalField(f.end,stringResource(R.string.c1_end),10,ready) { f.end=it }
        FilterOption(stringResource(R.string.c1_confirmed),f.confirmed,ready) { f.confirmed=!f.confirmed }
        Text(stringResource(R.string.c1_gap))
        CycleGap.entries.forEach { g -> FilterOption(gapLabel(g),g==f.gap,ready) { f.gap=g } }
        LocalField(f.notes,stringResource(R.string.c1_notes),2000,ready) { f.notes=it }
        LocalField(f.summary,stringResource(R.string.c1_summary),2000,ready) { f.summary=it }
    }
    if(f.action!=CycleAction.CREATE) LocalField(f.reason,stringResource(R.string.c1_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.c1_save),ready) { s.save() }
}

@Composable private fun <T> CycleList(items:List<T>,row:@Composable (T)->Unit) {
    var limit by remember(items) { mutableIntStateOf(8) }
    items.take(limit).forEach { row(it) }
    if(items.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
}

@Composable internal fun CyclePanel(s:CycleState) {
    Text(stringResource(R.string.c1_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.c1_scope))
    ErrorText(s.failure)
    val book=s.book
    if(book==null) {
        if(!s.busy) HdButton(stringResource(R.string.c1_reload)) { s.show() }
        return
    }
    val today=LocalDate.now()
    val history=s.selected?.let { book.history(it) }.orEmpty()
    val head=history.lastOrNull()
    if(head!=null) Text(label(head,today))
    val form=s.draft
    when {
        form!=null -> CycleForm(s,form)
        head!=null -> {
            val actions=if(head.voided) listOf(CycleAction.RESTORE) else listOf(CycleAction.EDIT,CycleAction.VOID)
            actions.forEach { a -> HdButton(cycleAction(a),!s.busy) { s.begin(a) } }
            Text(stringResource(R.string.c1_history))
            CycleList(history.asReversed()) { v ->
                Text("#"+(v.edit.expected+1)+" · "+cycleAction(v.edit.action)+" · "+label(v,today))
                if(v.period.notes.isNotEmpty()) Text(stringResource(R.string.c1_notes)+" · "+v.period.notes)
                if(v.period.summary.isNotEmpty()) Text(stringResource(R.string.c1_summary)+" · "+v.period.summary)
                if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.c1_reason)+" · "+v.edit.reason)
            }
        }
        else -> {
            HdButton(stringResource(R.string.c1_create),!s.busy) { s.begin(CycleAction.CREATE) }
            if(book.size==0) Text(stringResource(R.string.c1_empty))
            val stats=remember(book) { book.stats() }
            Text(stringResource(R.string.c1_samples)+" · "+stats.count)
            Text(stringResource(R.string.c1_average)+" · "+(stats.average?.toString() ?: stringResource(R.string.c1_unknown)))
            CycleList(book.heads) { v -> HdButton(label(v,today),!s.busy) { s.select(v.edit.record) } }
            Text(stringResource(R.string.c1_intervals))
            CycleList(stats.intervals.asReversed()) { i ->
                val value=when(i.excluded) {
                    "cyUnknown" -> stringResource(R.string.c1_unconfirmed)
                    "cyMissing" -> stringResource(R.string.c1_missing)
                    "cyUncertain" -> stringResource(R.string.c1_uncertain)
                    else -> checkNotNull(i.days).toString()+" "+stringResource(R.string.c1_days)
                }
                Text(i.from+" – "+i.to+" · "+value)
            }
        }
    }
}
