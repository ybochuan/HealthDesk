package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun oralKind(kind:OralKind)=stringResource(when(kind) {
    OralKind.BRUSH -> R.string.c2_brush
    OralKind.FLOSS -> R.string.c2_floss
    OralKind.RINSE -> R.string.c2_rinse
    OralKind.OTHER_CARE -> R.string.c2_other
    OralKind.OPEN -> R.string.c2_open
    OralKind.REPLACE -> R.string.c2_replace
    OralKind.PROFILE -> R.string.c2_profile
    OralKind.SYMPTOM -> R.string.c2_symptom
    OralKind.CLEANING -> R.string.c2_cleaning
    OralKind.CHECKUP -> R.string.c2_checkup
    OralKind.TREATMENT -> R.string.c2_treatment
    OralKind.REVIEW -> R.string.c2_review
})

@Composable private fun oralAction(action:OralAction)=stringResource(when(action) {
    OralAction.CREATE -> R.string.c2_create
    OralAction.EDIT -> R.string.c2_edit
    OralAction.VOID -> R.string.c2_void
    OralAction.RESTORE -> R.string.c2_restore
})

@Composable private fun oralLabel(version:OralVersion):String {
    val r=version.row
    val value=when {
        r.kind.clinical -> r.detail
        r.kind.supply -> r.product
        r.seconds==null -> stringResource(R.string.c2_unknown)
        else -> r.seconds.toString()+" "+stringResource(R.string.c2_unit)
    }
    val prefix=if(version.voided) stringResource(R.string.weight_voided)+" · " else ""
    return prefix+listOf(r.date,r.time,oralKind(r.kind),value).joinToString(" · ")
}

@Composable private fun OralForm(s:OralState,f:OralDraft) {
    val ready=!s.busy
    Text(oralAction(f.action))
    if(f.editing) {
        OralKind.entries.forEach { kind ->
            FilterOption(oralKind(kind),f.kind==kind,ready) {
                f.selectKind(kind)
            }
        }
        LocalField(f.date,stringResource(R.string.c2_date),10,ready) { f.date=it }
        LocalField(f.time,stringResource(R.string.c2_time),5,ready) { f.time=it }
        if(f.kind.care) LocalField(f.seconds,stringResource(R.string.c2_seconds),10,ready) { f.seconds=it }
        LocalField(f.teeth,stringResource(R.string.c2_teeth),208,ready) { f.teeth=it }
        if(f.kind==OralKind.PROFILE) Text(stringResource(R.string.c2_profile_hint))
        if(f.kind==OralKind.REVIEW) Text(stringResource(R.string.c2_review_hint))
        if(!f.kind.clinical) LocalField(f.product,stringResource(if(f.kind.care) R.string.c2_product else R.string.c2_required),240,ready) { f.product=it }
        LocalField(f.detail,stringResource(if(f.kind.clinical) R.string.c2_clinical_detail else R.string.c2_detail),400,ready) { f.detail=it }
        LocalField(f.note,stringResource(R.string.c2_note),2000,ready) { f.note=it }
    }
    if(f.action!=OralAction.CREATE) LocalField(f.reason,stringResource(R.string.c2_reason),400,ready) { f.reason=it }
    HdButton(stringResource(R.string.c2_save),ready) { s.save() }
}

@Composable private fun OralSummary(book:OralBook) {
    val today=LocalDate.now()
    var days by remember { mutableIntStateOf(7) }
    listOf(7,30,90).forEach { n ->
        FilterOption(n.toString()+" "+stringResource(R.string.c2_days),days==n,true) { days=n }
    }
    val stats=remember(book,days,today) { book.stats(today,days) }
    Text(stringResource(R.string.c2_brush)+" · "+stats.brushes)
    Text(stringResource(R.string.c2_floss)+" · "+stats.floss)
    Text(stringResource(R.string.c2_total)+" · "+if(stats.timed==0) "—" else stats.seconds.toString())
    Text(stringResource(R.string.c2_missing))
    var limit by remember(days) { mutableIntStateOf(7) }
    stats.days.asReversed().take(limit).forEachIndexed { i,count ->
        Text(today.minusDays(i.toLong()).toString()+" · "+(count?.toString() ?: "—"))
    }
    if(days>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=7 }
}

@Composable internal fun OralPanel(s:OralState) {
    Text(stringResource(R.string.c2_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.c2_scope))
    ErrorText(s.failure)
    val book=s.book
    if(book==null) {
        if(!s.busy) HdButton(stringResource(R.string.c2_reload)) { s.show() }
        return
    }
    Text(stringResource(if(book.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    val history=s.selected?.let { book.history(it) }.orEmpty()
    val head=history.lastOrNull()
    val form=s.draft
    if(head!=null) Text(oralLabel(head))
    var limit by remember(book,s.selected) { mutableIntStateOf(8) }
    when {
        form!=null -> OralForm(s,form)
        head!=null -> {
            val actions=if(head.voided) listOf(OralAction.RESTORE) else listOf(OralAction.EDIT,OralAction.VOID)
            actions.forEach { a -> HdButton(oralAction(a),!s.busy) { s.begin(a) } }
            Text(stringResource(R.string.c2_history))
            history.asReversed().take(limit).forEach { v ->
                Text("#"+(v.edit.expected+1)+" · "+oralAction(v.edit.action)+" · "+oralLabel(v))
                Text(v.saved.toString())
                if(v.row.teeth.isNotEmpty()) Text("FDI · "+v.row.teeth.joinToString(", "))
                if(v.row.product.isNotEmpty()) Text(stringResource(R.string.c2_product)+" · "+v.row.product)
                if(v.row.detail.isNotEmpty()) Text(stringResource(R.string.c2_detail)+" · "+v.row.detail)
                if(v.row.note.isNotEmpty()) Text(stringResource(R.string.c2_note)+" · "+v.row.note)
                if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.c2_reason)+" · "+v.edit.reason)
            }
            if(history.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
        }
        else -> {
            HdButton(stringResource(R.string.c2_create),!s.busy) { s.begin(OralAction.CREATE) }
            if(book.size==0) Text(stringResource(R.string.c2_empty))
            val heads=remember(book) { book.heads }
            heads.take(limit).forEach { v -> HdButton(oralLabel(v),!s.busy) { s.select(v.edit.record) } }
            if(heads.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
            OralSummary(book)
        }
    }
}
