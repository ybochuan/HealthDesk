package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun reviewLabel(action:ReviewAction)=stringResource(when(action) {
    ReviewAction.CONFIRM -> R.string.d0_confirm
    ReviewAction.SKIP -> R.string.d0_skip
    ReviewAction.CORRECT -> R.string.d0_correct
    ReviewAction.VOID -> R.string.d0_void
    ReviewAction.RESTORE -> R.string.d0_restore
})
@Composable private fun reportText(value:String)=when(reportField(value)) {
    ReportField.MISSING -> stringResource(R.string.d0_missing)
    ReportField.NOT_PROVIDED -> stringResource(R.string.d0_unavailable)
    ReportField.RECORDED -> value
}
@Composable private fun ReportFields(row:ReportRow) {
    Text(row.metric+" · "+reportText(row.date)+" · "+row.value+" "+row.unit)
    Text(stringResource(R.string.d0_context)+" · "+reportText(row.context))
    Text(stringResource(R.string.d0_range)+" · "+reportText(row.range))
    Text(stringResource(R.string.d0_flag)+" · "+reportText(row.flag))
}
@Composable private fun ReportForm(s:ReportState,f:ReportDraft) {
    val ready=!s.busy
    val row=f.fields
    Text(reviewLabel(f.action))
    if(f.action==ReviewAction.CONFIRM || f.action==ReviewAction.CORRECT) {
        LocalField(row.metric,stringResource(R.string.d0_metric),192,ready) { f.fields=f.fields.copy(metric=it) }
        LocalField(row.date,stringResource(R.string.d0_date),10,ready) { f.fields=f.fields.copy(date=it) }
        LocalField(row.value,stringResource(R.string.d0_value),11,ready) { f.fields=f.fields.copy(value=it) }
        LocalField(row.unit,stringResource(R.string.d0_unit),192,ready) { f.fields=f.fields.copy(unit=it) }
        LocalField(row.context,stringResource(R.string.d0_context),192,ready) { f.fields=f.fields.copy(context=it) }
        LocalField(row.range,stringResource(R.string.d0_range),192,ready) { f.fields=f.fields.copy(range=it) }
        HdButton(stringResource(R.string.d0_no_range),ready) { f.fields=f.fields.copy(range=REPORT_NOT_PROVIDED) }
        LocalField(row.flag,stringResource(R.string.d0_flag),192,ready) { f.fields=f.fields.copy(flag=it) }
        HdButton(stringResource(R.string.d0_no_flag),ready) { f.fields=f.fields.copy(flag=REPORT_NOT_PROVIDED) }
        if(s.book?.active()?.any { it.edit.index!=f.index && it.row.metric==row.metric && it.row.date==row.date }==true)
            Text(stringResource(R.string.d0_duplicate))
    }
    if(!f.decision) LocalField(f.reason,stringResource(R.string.d0_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.d0_apply)+" · "+reviewLabel(f.action),ready) { s.save() }
    HdButton(stringResource(R.string.d0_cancel),ready) { s.back() }
}

@Composable internal fun ReportPanel(s:ReportState) {
    Text(stringResource(R.string.d0_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.d0_scope))
    ErrorText(s.failure)
    val b=s.book
    if(b==null) {
        if(!s.busy) HdButton(stringResource(R.string.d0_reload)) { s.show() }
        return
    }
    val ready=!s.busy
    Text(stringResource(if(b.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    Text(b.name+" · "+b.byteCount+" B · "+stringResource(R.string.d0_pages)+" "+b.pages)
    Text("SHA-256 · "+b.digest)
    val i=s.selected
    val candidates=b.candidates
    if(i==null) {
        Text(stringResource(R.string.d0_pending)+" "+b.pending+" · "+stringResource(R.string.d0_active)+" "+b.active().size)
        for((page,issue) in b.issues) if(issue=="failed") Text(stringResource(R.string.d0_failed)+" "+page)
        for(index in 0..candidates.size) {
            val head=b.head(index)
            val row=head?.row ?: candidates.getOrNull(index) ?: b.manual
            val state=stringResource(when {
                head==null && index==candidates.size -> R.string.d0_manual
                head==null -> R.string.d0_pending
                head.version==null -> R.string.d0_skipped
                head.voided -> R.string.d0_voided
                else -> R.string.d0_active
            })
            HdButton(state+" · "+row.metric+" · "+reportText(row.date)+" · #"+index,ready) { s.select(index) }
        }
        return
    }
    val raw=candidates.getOrNull(i) ?: b.manual
    Text(stringResource(R.string.d0_original)+" #"+i)
    Text(b.originalText().lines()[i])
    Text(stringResource(R.string.d0_anchor)+" "+raw.page+" · "+raw.rect)
    Text(stringResource(R.string.d0_confidence)+" · "+(raw.confidence?.toString() ?: stringResource(R.string.d0_missing)))
    ReportFields(raw)
    val head=b.head(i)
    if(head!=null) {
        Text(stringResource(R.string.d0_latest)+" · "+reviewLabel(head.edit.action))
        ReportFields(head.row)
    }
    val form=s.draft
    if(form!=null) { ReportForm(s,form);return }
    val actions=when {
        head==null && i==candidates.size -> listOf(ReviewAction.CONFIRM)
        head==null -> listOf(ReviewAction.CONFIRM,ReviewAction.SKIP)
        head.version==null -> emptyList()
        head.voided -> listOf(ReviewAction.RESTORE)
        else -> listOf(ReviewAction.CORRECT,ReviewAction.VOID)
    }
    for(action in actions) HdButton(reviewLabel(action),ready) { s.begin(action) }
    val history=b.history(i)
    var limit by remember(b,i) { mutableIntStateOf(8) }
    if(history.isNotEmpty()) Text(stringResource(R.string.d0_history))
    for(v in history.asReversed().take(limit)) {
        Text(reviewLabel(v.edit.action)+(v.version?.let { " #"+it } ?: "")+" · "+v.at)
        ReportFields(v.row)
        if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.d0_reason)+" · "+v.edit.reason)
    }
    if(history.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
}
