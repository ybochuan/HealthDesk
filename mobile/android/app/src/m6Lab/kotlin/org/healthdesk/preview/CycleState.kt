package org.healthdesk.preview

import androidx.compose.runtime.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class CycleDraft(val action:CycleAction,head:CycleVersion?) {
    val record=head?.edit?.record ?: newId()
    val operation=newId()
    var start by mutableStateOf(head?.period?.start.orEmpty())
    var end by mutableStateOf(head?.period?.end.orEmpty())
    var confirmed by mutableStateOf(head?.period?.confirmed ?: false)
    var gap by mutableStateOf(head?.period?.gap ?: CycleGap.UNCERTAIN)
    var notes by mutableStateOf(head?.period?.notes.orEmpty())
    var summary by mutableStateOf(head?.period?.summary.orEmpty())
    var reason by mutableStateOf("")
    val editing get()=action==CycleAction.CREATE || action==CycleAction.EDIT
    fun period()=if(editing) CyclePeriod(start,end.ifEmpty { null },confirmed,gap,notes,summary) else null
}

/** Scoped to ManualState's member epoch. No saved state, background reads or automatic retry. */
internal class CycleState(private val controller:CycleController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<CycleBook?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<CycleDraft?>(null); private set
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
    fun begin(action:CycleAction) {
        if(busy || draft!=null) return
        val head=selected?.let { book?.history(it)?.lastOrNull() }
        if((head==null)!=(action==CycleAction.CREATE)) return
        draft=CycleDraft(action,head)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val request=snapshot.command(form.record,form.operation,form.action,form.period(),form.reason)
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
