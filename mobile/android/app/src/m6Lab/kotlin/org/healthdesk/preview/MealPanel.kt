package org.healthdesk.preview

import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.preview.design.*

@Composable private fun mealKind(k:MealKind)=stringResource(when(k) {
    MealKind.BREAKFAST -> R.string.c3_breakfast
    MealKind.LUNCH -> R.string.c3_lunch
    MealKind.DINNER -> R.string.c3_dinner
    MealKind.SNACK -> R.string.c3_snack
    MealKind.DRINK -> R.string.c3_drink
    MealKind.OTHER -> R.string.c3_other
})
@Composable private fun mealAction(a:MealAction)=stringResource(when(a) {
    MealAction.CREATE -> R.string.c3_create
    MealAction.EDIT -> R.string.c3_edit
    MealAction.VOID -> R.string.c3_void
    MealAction.RESTORE -> R.string.c3_restore
})
@Composable private fun mealTitle(v:MealVersion):String {
    val row=v.row
    val whenOrName=row.name ?: row.meal?.let { it.day+" · "+it.start.takeLast(5) }.orEmpty()
    val flag=if(v.voided) stringResource(R.string.weight_voided)+" · " else ""
    return flag+whenOrName+" · "+mealKind(row.kind)+" · "+row.foods.first().name
}
@Composable private fun MealOriginText(b:MealBook,origin:MealOrigin?) {
    if(origin==null) return
    val source=b.history(origin.id)[origin.revision-1]
    Text(stringResource(R.string.c3_origin)+" · "+source.row.name+" #"+origin.revision)
}

@Composable private fun MealForm(s:MealState,b:MealBook,f:MealDraft) {
    val ready=!s.busy
    Text(mealAction(f.action)+" · "+stringResource(if(f.template) R.string.c3_template else R.string.c3_title))
    if(f.editing) {
        if(f.template) LocalField(f.name,stringResource(R.string.c3_name),120,ready) { f.name=it }
        else {
            MealOriginText(b,f.origin)
            LocalField(f.start,stringResource(R.string.c3_start),16,ready) { f.start=it }
            LocalField(f.end,stringResource(R.string.c3_end),16,ready) { f.end=it }
            FilterOption(stringResource(R.string.c3_adjust),f.customDay,ready) {
                if(!f.customDay) f.day=f.start.take(10)
                f.customDay=!f.customDay
            }
            LocalField(if(f.customDay) f.day else f.start.take(10),stringResource(R.string.c3_day),10,ready && f.customDay) { f.day=it }
        }
        MealKind.entries.forEach { k -> FilterOption(mealKind(k),f.kind==k,ready) { f.kind=k } }
        f.foods.forEachIndexed { i,item ->
            LocalField(item.name,stringResource(R.string.c3_food)+" #"+(i+1),200,ready) { f.update(i,item.copy(name=it)) }
            FilterOption(stringResource(R.string.c3_beverage),item.drink,ready) { f.update(i,item.copy(drink=!item.drink)) }
            LocalField(item.amount.orEmpty(),stringResource(R.string.c3_amount),19,ready) {
                f.update(i,item.copy(amount=it.ifEmpty { null }))
            }
            LocalField(item.unit,stringResource(R.string.c3_unit),40,ready) { f.update(i,item.copy(unit=it)) }
            if(f.foods.size>1) HdButton(stringResource(R.string.c3_remove),ready) {
                f.foods=f.foods.filterIndexed { j,_ -> i!=j }
            }
        }
        HdButton(stringResource(R.string.c3_more),ready && f.foods.size<40) {
            f.foods=f.foods+MealFood("",false,null,"")
        }
        LocalField(f.tags,stringResource(R.string.c3_tags),1320,ready) { f.tags=it }
        LocalField(f.source,stringResource(R.string.c3_source),200,ready) { f.source=it }
        LocalField(f.note,stringResource(R.string.c3_note),2000,ready) { f.note=it }
    }
    if(f.action!=MealAction.CREATE) LocalField(f.reason,stringResource(R.string.c3_reason),400,ready) { f.reason=it }
    val row=f.row()
    val duplicate=row!=null && b.similar(row,f.record)
    if(duplicate) FilterOption(stringResource(R.string.c3_duplicate),f.confirmedDuplicate==row,ready) {
        f.confirmedDuplicate=if(f.confirmedDuplicate==row) null else row
    }
    HdButton(stringResource(R.string.c3_save),ready && (!duplicate || f.confirmedDuplicate==row)) { s.save() }
}

@Composable private fun MealSummary(b:MealBook) {
    var days by remember { mutableIntStateOf(7) }
    listOf(7,30,90).forEach { n ->
        FilterOption(n.toString()+" "+stringResource(R.string.c3_days),days==n,true) { days=n }
    }
    val today=LocalDate.now()
    val stats=remember(b,today,days) { b.stats(today,days) }
    Text(stringResource(R.string.c3_count)+" · "+stats.count)
    Text(stringResource(R.string.c3_logged)+" · "+stats.days.count { it.isNotEmpty() })
    Text(stringResource(R.string.c3_drinks)+" · "+stats.drinks)
    for((k,times) in stats.byKind) if(times.isNotEmpty())
        Text(mealKind(k)+" · "+times.size+" · "+times.first()+" – "+times.last())
}

@Composable internal fun MealPanel(s:MealState) {
    Text(stringResource(R.string.c3_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.c3_scope))
    ErrorText(s.failure)
    val b=s.book
    if(b==null) {
        if(!s.busy) HdButton(stringResource(R.string.c3_reload)) { s.show() }
        return
    }
    Text(stringResource(if(b.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    val history=s.selected?.let { b.history(it) }.orEmpty()
    val head=history.lastOrNull()
    val form=s.draft
    if(head!=null) Text(mealTitle(head))
    var limit by remember(b,s.selected) { mutableIntStateOf(8) }
    when {
        form!=null -> MealForm(s,b,form)
        head!=null -> {
            if(!head.voided) {
                if(head.row.name!=null) HdButton(stringResource(R.string.c3_use),!s.busy) { s.begin(MealAction.CREATE) }
                else HdButton(stringResource(R.string.c3_as_template),!s.busy) { s.begin(MealAction.CREATE,true) }
                HdButton(mealAction(MealAction.EDIT),!s.busy) { s.begin(MealAction.EDIT) }
            }
            val action=if(head.voided) MealAction.RESTORE else MealAction.VOID
            HdButton(mealAction(action),!s.busy) { s.begin(action) }
            Text(stringResource(R.string.c3_history))
            history.asReversed().take(limit).forEach { v ->
                Text("#"+(v.edit.expected+1)+" · "+mealAction(v.edit.action)+" · "+v.saved)
                Text(mealTitle(v))
                v.row.meal?.let { m ->
                    Text(m.start+(m.end?.let { " – "+it } ?: ""))
                    Text(stringResource(R.string.c3_day)+" · "+m.day)
                    MealOriginText(b,m.origin)
                }
                v.row.foods.forEach { item ->
                    val mark=if(item.drink) stringResource(R.string.c3_beverage)+" · " else ""
                    Text(mark+item.name+" · "+(item.amount ?: stringResource(R.string.c3_unknown))+" "+item.unit)
                }
                if(v.row.tags.isNotEmpty()) Text(v.row.tags.joinToString(" · "))
                if(v.row.source.isNotEmpty()) Text(stringResource(R.string.c3_source)+" · "+v.row.source)
                if(v.row.note.isNotEmpty()) Text(stringResource(R.string.c3_note)+" · "+v.row.note)
                if(v.edit.reason.isNotEmpty()) Text(stringResource(R.string.c3_reason)+" · "+v.edit.reason)
            }
            if(history.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
        }
        else -> {
            HdButton(stringResource(R.string.c3_add),!s.busy) { s.begin(MealAction.CREATE) }
            HdButton(stringResource(R.string.c3_new_template),!s.busy) { s.begin(MealAction.CREATE,true) }
            val heads=remember(b) { b.heads }
            for(template in listOf(true,false)) {
                val rows=heads.filter { (it.row.name!=null)==template }
                Text(stringResource(if(template) R.string.c3_template else R.string.c3_title))
                if(rows.isEmpty()) Text(stringResource(R.string.c3_empty))
                rows.take(limit).forEach { v -> HdButton(mealTitle(v),!s.busy) { s.select(v.edit.record) } }
                if(rows.size>limit) HdButton(stringResource(R.string.m6_follow_more)) { limit+=8 }
            }
            MealSummary(b)
        }
    }
}
