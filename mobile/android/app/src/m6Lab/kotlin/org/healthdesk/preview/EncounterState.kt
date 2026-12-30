package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class EncounterDraft(val action:EncounterAction,val record:String,initial:EncounterRow) {
    val operation=newId()
    var fields by mutableStateOf(initial)
    var reason by mutableStateOf("")
    val editing=action==EncounterAction.CREATE || action==EncounterAction.EDIT
}

internal class EncounterState(private val controller:EncounterController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<EncounterBook?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<EncounterDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private var ticket=0L

    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code!="input.invalid") {
            draft=null;book=null;selected=null
        }
    }
    fun show() {
        if(busy || book!=null) return
        open=true;busy=true;failure=null
        val token=++ticket
        controller.read { result ->
            if(open && ticket==token) {
                busy=false
                result.onSuccess { book=it }.onFailure(::failed)
            }
        }
    }
    fun select(record:String) {
        if(!busy && draft==null && book?.history(record)?.isNotEmpty()==true) selected=record
    }
    fun begin(action:EncounterAction) {
        val current=book ?: return
        if(busy || draft!=null) return
        val head=selected?.let { current.history(it).lastOrNull() }
        if(action==EncounterAction.CREATE && head==null) {
            draft=EncounterDraft(action,newId(),EncounterRow(LocalDate.now().toString(),"","","","","","","",""))
        } else if(head!=null && action!=EncounterAction.CREATE && head.voided==(action==EncounterAction.RESTORE)) {
            draft=EncounterDraft(action,head.edit.record,head.row)
        }
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val row=if(form.editing) form.fields else null
        val request=snapshot.command(form.record,form.operation,form.action,row,form.reason.trim())
        busy=true;failure=null
        val token=++ticket
        controller.change(request) { result ->
            if(open && ticket==token) {
                busy=false
                result.onSuccess { book=it;selected=request.record;draft=null }.onFailure(::failed)
            }
        }
    }
    fun clear() {
        ticket++;draft=null;selected=null;failure=null;book=null;busy=false;open=false
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            selected!=null -> selected=null
            else -> clear()
        }
        return true
    }
}
