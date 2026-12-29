package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.LocalDateTime
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

/** Only this member epoch owns the draft. Copying a template is not a save. */
internal class MealDraft(val action:MealAction,val record:String,initial:MealRow) {
    val operation=newId()
    val template=initial.name!=null
    val origin=initial.meal?.origin
    val editing=action==MealAction.CREATE || action==MealAction.EDIT
    var name by mutableStateOf(initial.name.orEmpty())
    var kind by mutableStateOf(initial.kind)
    var start by mutableStateOf(initial.meal?.start.orEmpty())
    var end by mutableStateOf(initial.meal?.end.orEmpty())
    var day by mutableStateOf(initial.meal?.day.orEmpty())
    var customDay by mutableStateOf(initial.meal?.let { it.start.take(10)!=it.day } ?: false)
    var foods by mutableStateOf(initial.foods)
    private val rawTags=initial.tags
    var tags by mutableStateOf(rawTags.joinToString(", "))
    var source by mutableStateOf(initial.source)
    var note by mutableStateOf(initial.note)
    var reason by mutableStateOf("")
    var confirmedDuplicate by mutableStateOf<MealRow?>(null)

    fun update(i:Int,item:MealFood) { foods=foods.mapIndexed { j,old -> if(i==j) item else old } }
    fun row():MealRow? {
        if(!editing) return null
        val labels=if(tags==rawTags.joinToString(", ")) rawTags else
            tags.split(',', '，').map { it.trim() }.filter { it.isNotEmpty() }.distinct()
        val timing=if(template) null else MealTiming(start,end.ifEmpty { null },if(customDay) day else start.take(10),origin)
        return MealRow(kind,foods,labels,source,note,if(template) name else null,timing)
    }
}

internal class MealState(private val controller:MealController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<MealBook?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<MealDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code!="input.invalid") {
            draft=null;book=null;selected=null
        }
    }
    fun show() {
        if(busy) return
        open=true;busy=true;failure=null
        controller.read { result ->
            busy=false
            result.onSuccess { book=it }.onFailure(::failed)
        }
    }
    fun select(record:String) { if(!busy) selected=record }
    fun begin(action:MealAction,template:Boolean=false) {
        val current=book ?: return
        if(busy || draft!=null) return
        val head=selected?.let { current.history(it).lastOrNull() }
        if(action!=MealAction.CREATE) {
            if(head!=null) draft=MealDraft(action,head.edit.record,head.row)
            return
        }
        val start=LocalDateTime.now().withSecond(0).withNano(0).toString()
        val row=when {
            head==null -> MealRow(MealKind.BREAKFAST,listOf(MealFood("",false,null,"")),emptyList(),"","",
                if(template) "" else null,if(template) null else MealTiming(start,null,start.take(10),null))
            head.voided -> return
            template -> head.row.copy(name="",meal=null)
            head.row.name!=null -> current.copyTemplate(head.edit.record,start)
            else -> return
        }
        draft=MealDraft(action,newId(),row)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val row=form.row()
        if(row!=null && form.confirmedDuplicate!=row && snapshot.similar(row,form.record)) return
        val request=snapshot.command(form.record,form.operation,form.action,row,form.reason.trim())
        busy=true;failure=null
        controller.change(request) { result ->
            busy=false
            result.onSuccess { book=it;selected=request.record;draft=null }.onFailure(::failed)
        }
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            selected!=null -> selected=null
            else -> { book=null;open=false }
        }
        return true
    }
}
